//! Windows, macOS and iOS.

use super::{Command, FROM_PERIPHERAL_UUID, Hub, SERVICE_UUID, Status, TO_PERIPHERAL_UUID};
use ble_peripheral_rust::gatt::characteristic::Characteristic as LocalCharacteristic;
use ble_peripheral_rust::gatt::peripheral_event::{
    PeripheralEvent, RequestResponse, WriteRequestResponse,
};
use ble_peripheral_rust::gatt::properties::{AttributePermission, CharacteristicProperty};
use ble_peripheral_rust::gatt::service::Service;
use ble_peripheral_rust::{Peripheral as LocalPeripheral, PeripheralImpl};
use btleplug::api::{Central, CentralEvent, Manager as _, Peripheral as _, ScanFilter, WriteType};
use btleplug::platform::{Adapter, Manager, Peripheral, PeripheralId};
use futures_util::StreamExt;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};

const TIMEOUT: Duration = Duration::from_secs(20);
const RETRY_AFTER: Duration = Duration::from_secs(15);
/// The system drops notifications which follow each other too quickly.
const NOTIFY_PAUSE: Duration = Duration::from_millis(15);

type Writers = Arc<Mutex<HashMap<String, (Peripheral, btleplug::api::Characteristic)>>>;

pub(super) async fn run(
    hub: Hub,
    commands: mpsc::Receiver<Command>,
    status: watch::Sender<Status>,
) {
    let writers = Writers::default();
    let (notify, notifications) = mpsc::channel(16);
    tokio::join!(
        write(commands, writers.clone(), notify),
        central(hub.clone(), writers, &status),
        peripheral(hub, notifications, &status),
    );
}

type Notification = (Vec<u8>, oneshot::Sender<bool>);

async fn write(
    mut commands: mpsc::Receiver<Command>,
    writers: Writers,
    notify: mpsc::Sender<Notification>,
) {
    while let Some(command) = commands.recv().await {
        match command {
            Command::Write { id, data, done } => {
                let writer = writers.lock().unwrap().get(&id).cloned();
                let Some((device, characteristic)) = writer else {
                    let _ = done.send(false);
                    continue;
                };
                // Devices must not wait for each other.
                tokio::spawn(async move {
                    let write = device.write(&characteristic, &data, WriteType::WithResponse);
                    let sent = matches!(tokio::time::timeout(TIMEOUT, write).await, Ok(Ok(())));
                    let _ = done.send(sent);
                });
            }
            Command::Notify { data, done } => {
                let _ = notify.send((data, done)).await;
            }
        }
    }
}

async fn central(hub: Hub, writers: Writers, status: &watch::Sender<Status>) {
    if let Err(e) = scan(hub, writers, status).await {
        tracing::warn!("Cannot look for devices over Bluetooth: {e}");
        status.send_modify(|status| status.problem = Some(e.to_string()));
    }
}

async fn scan(hub: Hub, writers: Writers, status: &watch::Sender<Status>) -> btleplug::Result<()> {
    let manager = Manager::new().await?;
    let adapter = manager
        .adapters()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| btleplug::Error::RuntimeError("No Bluetooth adapter".to_owned()))?;
    let mut events = adapter.events().await?;
    adapter
        .start_scan(ScanFilter {
            services: vec![SERVICE_UUID],
        })
        .await?;
    status.send_modify(|status| status.scanning = true);

    // Devices which are connected or being connected, mapped to a connection generation.
    let busy = Arc::new(Mutex::new(HashMap::<String, u64>::new()));
    let mut next_gen: u64 = 0;
    while let Some(event) = events.next().await {
        let id = match event {
            CentralEvent::DeviceDiscovered(id) | CentralEvent::DeviceUpdated(id) => id,
            CentralEvent::ServicesAdvertisement { id, .. } => id,
            CentralEvent::DeviceDisconnected(id) => {
                let id_str = id.to_string();
                writers.lock().unwrap().remove(&id_str);
                hub.central_closed(&id_str);
                busy.lock().unwrap().remove(&id_str);
                continue;
            }
            _ => continue,
        };
        let id_str = id.to_string();
        if busy.lock().unwrap().contains_key(&id_str) || !is_ours(&adapter, &id).await {
            continue;
        }
        next_gen += 1;
        let generation = next_gen;
        {
            let mut guard = busy.lock().unwrap();
            if guard.contains_key(&id_str) {
                continue;
            }
            guard.insert(id_str.clone(), generation);
        }
        let (adapter, hub, writers, busy) =
            (adapter.clone(), hub.clone(), writers.clone(), busy.clone());
        tokio::spawn(async move {
            if let Err(e) = connect(&adapter, &id, generation, &hub, &writers, &busy).await {
                tracing::debug!("Could not connect to a nearby device: {e}");
                if let Ok(device) = adapter.peripheral(&id).await {
                    let _ = device.disconnect().await;
                }
                // Not again right away.
                tokio::time::sleep(RETRY_AFTER).await;
                let mut guard = busy.lock().unwrap();
                if guard.get(&id_str) == Some(&generation) {
                    guard.remove(&id_str);
                }
            }
        });
    }
    Ok(())
}

async fn is_ours(adapter: &Adapter, id: &PeripheralId) -> bool {
    let Ok(device) = adapter.peripheral(id).await else {
        return false;
    };
    matches!(device.properties().await, Ok(Some(properties)) if properties.services.contains(&SERVICE_UUID))
}

async fn connect(
    adapter: &Adapter,
    id: &PeripheralId,
    generation: u64,
    hub: &Hub,
    writers: &Writers,
    busy: &Arc<Mutex<HashMap<String, u64>>>,
) -> btleplug::Result<()> {
    let timeout = |_| btleplug::Error::TimedOut(TIMEOUT);
    let device = adapter.peripheral(id).await?;
    tokio::time::timeout(TIMEOUT, device.connect())
        .await
        .map_err(timeout)??;
    tokio::time::timeout(TIMEOUT, device.discover_services())
        .await
        .map_err(timeout)??;
    let characteristics = device.characteristics();
    let find = |uuid| {
        characteristics
            .iter()
            .find(|c| c.uuid == uuid)
            .cloned()
            .ok_or(btleplug::Error::NoSuchCharacteristic)
    };
    let write = find(TO_PERIPHERAL_UUID)?;
    let notify = find(FROM_PERIPHERAL_UUID)?;

    // Before subscribing, so that nothing gets lost.
    let mut notifications = device.notifications().await?;
    tokio::time::timeout(TIMEOUT, device.subscribe(&notify))
        .await
        .map_err(timeout)??;

    let id = id.to_string();
    if busy.lock().unwrap().get(&id) != Some(&generation) {
        return Err(btleplug::Error::NotConnected);
    }
    // Three bytes of a packet are taken by the protocol.
    let max_packet = usize::from(device.mtu().max(23)) - 3;
    writers.lock().unwrap().insert(id.clone(), (device, write));
    hub.central_opened(&id, max_packet);
    let hub = hub.clone();
    let writers = writers.clone();
    let busy = busy.clone();
    tokio::spawn(async move {
        while let Some(notification) = notifications.next().await {
            if notification.uuid == FROM_PERIPHERAL_UUID {
                hub.central_received(&id, notification.value);
            }
        }
        let mut guard = busy.lock().unwrap();
        if guard.get(&id) == Some(&generation) {
            guard.remove(&id);
            writers.lock().unwrap().remove(&id);
            hub.central_closed(&id);
        }
    });
    Ok(())
}

async fn peripheral(
    hub: Hub,
    mut notifications: mpsc::Receiver<Notification>,
    status: &watch::Sender<Status>,
) {
    let (events_tx, mut events) = mpsc::channel(64);
    let mut peripheral = match advertise(events_tx).await {
        Ok(peripheral) => peripheral,
        Err(e) => {
            tracing::warn!("Cannot be visible over Bluetooth: {e}");
            status.send_modify(|status| status.problem = Some(e));
            // Still answers, so that nothing waits forever.
            while let Some((_, done)) = notifications.recv().await {
                let _ = done.send(false);
            }
            return;
        }
    };
    status.send_modify(|status| status.visible = true);

    let events = async {
        while let Some(event) = events.recv().await {
            match event {
                PeripheralEvent::WriteRequest {
                    request,
                    value,
                    responder,
                    ..
                } => {
                    hub.peripheral_received(&request.client, value);
                    let _ = responder.send(WriteRequestResponse {
                        response: RequestResponse::Success,
                    });
                }
                PeripheralEvent::CharacteristicSubscriptionUpdate {
                    request,
                    subscribed: false,
                } => {
                    hub.peripheral_closed(&request.client);
                }
                _ => {}
            }
        }
    };
    let notifying = async {
        while let Some((data, done)) = notifications.recv().await {
            let sent = peripheral
                .update_characteristic(FROM_PERIPHERAL_UUID, data)
                .await
                .is_ok();
            tokio::time::sleep(NOTIFY_PAUSE).await;
            let _ = done.send(sent);
        }
    };
    tokio::join!(events, notifying);
}

async fn advertise(events: mpsc::Sender<PeripheralEvent>) -> Result<LocalPeripheral, String> {
    let mut peripheral = LocalPeripheral::new(events)
        .await
        .map_err(|e| e.to_string())?;
    let mut waited = 0;
    while !peripheral.is_powered().await.map_err(|e| e.to_string())? {
        // The user may still be asked for permission.
        waited += 1;
        if waited > 120 {
            return Err("Bluetooth is off".to_owned());
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    let characteristic = |uuid, property, permission| LocalCharacteristic {
        uuid,
        properties: vec![property],
        permissions: vec![permission],
        value: None,
        descriptors: Vec::new(),
    };
    peripheral
        .add_service(&Service {
            uuid: SERVICE_UUID,
            primary: true,
            characteristics: vec![
                characteristic(
                    TO_PERIPHERAL_UUID,
                    CharacteristicProperty::Write,
                    AttributePermission::Writeable,
                ),
                characteristic(
                    FROM_PERIPHERAL_UUID,
                    CharacteristicProperty::Notify,
                    AttributePermission::Readable,
                ),
            ],
        })
        .await
        .map_err(|e| e.to_string())?;
    peripheral
        .start_advertising("GlobalSend", &[SERVICE_UUID])
        .await
        .map_err(|e| e.to_string())?;
    Ok(peripheral)
}
