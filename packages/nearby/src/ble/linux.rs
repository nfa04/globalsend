//! BlueZ over D-Bus.

use super::{Command, FROM_PERIPHERAL_UUID, Hub, SERVICE_UUID, Status, TO_PERIPHERAL_UUID};
use futures_util::StreamExt;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, interface, proxy};

const ROOT: &str = "/org/globalsend/nearby";
const SERVICE: &str = "/org/globalsend/nearby/service0";
const WRITE_CHAR: &str = "/org/globalsend/nearby/service0/char0";
const NOTIFY_CHAR: &str = "/org/globalsend/nearby/service0/char1";
const ADVERTISEMENT: &str = "/org/globalsend/nearby/advertisement0";
const SCAN_INTERVAL: Duration = Duration::from_secs(3);
const RETRY_AFTER: Duration = Duration::from_secs(15);
const TIMEOUT: Duration = Duration::from_secs(20);

#[proxy(interface = "org.bluez.Adapter1", default_service = "org.bluez")]
trait Adapter {
    fn set_discovery_filter(&self, filter: HashMap<&str, Value<'_>>) -> zbus::Result<()>;
    fn start_discovery(&self) -> zbus::Result<()>;
}

#[proxy(interface = "org.bluez.Device1", default_service = "org.bluez")]
trait Device {
    fn connect(&self) -> zbus::Result<()>;
    fn disconnect(&self) -> zbus::Result<()>;
    #[zbus(property)]
    fn connected(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn services_resolved(&self) -> zbus::Result<bool>;
}

#[proxy(
    interface = "org.bluez.GattCharacteristic1",
    default_service = "org.bluez"
)]
trait Characteristic {
    fn start_notify(&self) -> zbus::Result<()>;
    fn write_value(&self, value: &[u8], options: HashMap<&str, Value<'_>>) -> zbus::Result<()>;
    #[zbus(property)]
    fn value(&self) -> zbus::Result<Vec<u8>>;
    #[zbus(property, name = "MTU")]
    fn mtu(&self) -> zbus::Result<u16>;
}

#[proxy(interface = "org.bluez.GattManager1", default_service = "org.bluez")]
trait GattManager {
    fn register_application(
        &self,
        path: &ObjectPath<'_>,
        options: HashMap<&str, Value<'_>>,
    ) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.bluez.LEAdvertisingManager1",
    default_service = "org.bluez"
)]
trait AdvertisingManager {
    fn register_advertisement(
        &self,
        path: &ObjectPath<'_>,
        options: HashMap<&str, Value<'_>>,
    ) -> zbus::Result<()>;
}

struct Service;

#[interface(name = "org.bluez.GattService1")]
impl Service {
    #[zbus(property, name = "UUID")]
    fn uuid(&self) -> String {
        SERVICE_UUID.to_string()
    }

    #[zbus(property)]
    fn primary(&self) -> bool {
        true
    }
}

struct WriteCharacteristic {
    hub: Hub,
}

#[interface(name = "org.bluez.GattCharacteristic1")]
impl WriteCharacteristic {
    #[zbus(property, name = "UUID")]
    fn uuid(&self) -> String {
        TO_PERIPHERAL_UUID.to_string()
    }

    #[zbus(property)]
    fn service(&self) -> ObjectPath<'static> {
        ObjectPath::from_static_str_unchecked(SERVICE)
    }

    #[zbus(property)]
    fn flags(&self) -> Vec<String> {
        vec!["write".to_owned()]
    }

    fn write_value(&self, value: Vec<u8>, options: HashMap<String, OwnedValue>) {
        let client = options
            .get("device")
            .and_then(|v| v.downcast_ref::<ObjectPath>().ok())
            .map(|path| path.to_string())
            .unwrap_or_default();
        self.hub.peripheral_received(&client, value);
    }
}

#[derive(Default)]
struct NotifyCharacteristic {
    value: Vec<u8>,
    notifying: bool,
}

#[interface(name = "org.bluez.GattCharacteristic1")]
impl NotifyCharacteristic {
    #[zbus(property, name = "UUID")]
    fn uuid(&self) -> String {
        FROM_PERIPHERAL_UUID.to_string()
    }

    #[zbus(property)]
    fn service(&self) -> ObjectPath<'static> {
        ObjectPath::from_static_str_unchecked(SERVICE)
    }

    #[zbus(property)]
    fn flags(&self) -> Vec<String> {
        vec!["notify".to_owned()]
    }

    #[zbus(property)]
    fn value(&self) -> Vec<u8> {
        self.value.clone()
    }

    #[zbus(property)]
    fn notifying(&self) -> bool {
        self.notifying
    }

    async fn start_notify(
        &mut self,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> zbus::fdo::Result<()> {
        self.notifying = true;
        self.notifying_changed(&emitter).await?;
        Ok(())
    }

    async fn stop_notify(
        &mut self,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> zbus::fdo::Result<()> {
        self.notifying = false;
        self.notifying_changed(&emitter).await?;
        Ok(())
    }
}

struct Advertisement;

#[interface(name = "org.bluez.LEAdvertisement1")]
impl Advertisement {
    #[zbus(property, name = "Type")]
    fn kind(&self) -> String {
        "peripheral".to_owned()
    }

    #[zbus(property, name = "ServiceUUIDs")]
    fn service_uuids(&self) -> Vec<String> {
        vec![SERVICE_UUID.to_string()]
    }

    fn release(&self) {}
}

type Objects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

async fn objects(connection: &Connection) -> zbus::Result<Objects> {
    let manager = zbus::fdo::ObjectManagerProxy::builder(connection)
        .destination("org.bluez")?
        .path("/")?
        .build()
        .await?;
    let objects = manager.get_managed_objects().await?;
    Ok(objects
        .into_iter()
        .map(|(path, interfaces)| {
            let interfaces = interfaces
                .into_iter()
                .map(|(name, properties)| (name.to_string(), properties))
                .collect();
            (path, interfaces)
        })
        .collect())
}

fn strings(value: Option<&OwnedValue>) -> Vec<String> {
    value
        .and_then(|v| v.try_clone().ok())
        .and_then(|v| Vec::<String>::try_from(v).ok())
        .unwrap_or_default()
}

/// The characteristics of the central links, by device path.
type Writers = Arc<Mutex<HashMap<String, CharacteristicProxy<'static>>>>;

pub(super) async fn run(
    hub: Hub,
    commands: mpsc::Receiver<Command>,
    status: watch::Sender<Status>,
) {
    if let Err(e) = start(hub, commands, &status).await {
        tracing::warn!("Bluetooth does not work: {e}");
        status.send_replace(Status {
            problem: Some(e.to_string()),
            ..Status::default()
        });
    }
}

async fn start(
    hub: Hub,
    mut commands: mpsc::Receiver<Command>,
    status: &watch::Sender<Status>,
) -> zbus::Result<()> {
    let connection = Connection::system().await?;
    let adapter = objects(&connection)
        .await?
        .into_iter()
        .find(|(_, interfaces)| interfaces.contains_key("org.bluez.Adapter1"))
        .map(|(path, _)| path)
        .ok_or_else(|| zbus::Error::Failure("No Bluetooth adapter".to_owned()))?;

    let mut current = Status::default();

    // Peripheral
    match serve(&connection, &adapter, hub.clone()).await {
        Ok(()) => current.visible = true,
        Err(e) => {
            tracing::warn!("Cannot be visible over Bluetooth: {e}");
            current.problem = Some(e.to_string());
        }
    }

    // Central
    let adapter_proxy = AdapterProxy::builder(&connection)
        .path(adapter.clone())?
        .build()
        .await?;
    let filter = HashMap::from([
        ("Transport", Value::from("le")),
        ("UUIDs", Value::from(vec![SERVICE_UUID.to_string()])),
    ]);
    let scanning = async {
        adapter_proxy.set_discovery_filter(filter).await?;
        adapter_proxy.start_discovery().await
    };
    match scanning.await {
        Ok(()) => current.scanning = true,
        Err(e) if e.to_string().contains("org.bluez.Error.InProgress") => {
            current.scanning = true;
        }
        Err(e) => {
            tracing::warn!("Cannot look for devices over Bluetooth: {e}");
            current.problem = Some(e.to_string());
        }
    }
    status.send_replace(current);

    let writers = Writers::default();
    let writing = {
        let connection = connection.clone();
        let writers = writers.clone();
        async move {
            while let Some(command) = commands.recv().await {
                match command {
                    Command::Write { id, data, done } => {
                        let writer = writers.lock().unwrap().get(&id).cloned();
                        let writer = match writer {
                            Some(writer) => writer,
                            None => {
                                let _ = done.send(false);
                                continue;
                            }
                        };
                        // Devices must not wait for each other.
                        tokio::spawn(async move {
                            let options = HashMap::from([("type", Value::from("request"))]);
                            let write = writer.write_value(&data, options);
                            let sent =
                                matches!(tokio::time::timeout(TIMEOUT, write).await, Ok(Ok(())));
                            let _ = done.send(sent);
                        });
                    }
                    Command::Notify { data, done } => {
                        let _ = done.send(notify(&connection, data).await.is_ok());
                    }
                }
            }
        }
    };

    let scanning = async {
        // Devices which are connected or being connected.
        let busy = Arc::new(Mutex::new(HashSet::<String>::new()));
        let mut connect_tasks = tokio::task::JoinSet::new();
        let mut interval = tokio::time::interval(SCAN_INTERVAL);
        loop {
            interval.tick().await;
            while connect_tasks.try_join_next().is_some() {}
            let Ok(found) = objects(&connection).await else {
                continue;
            };
            for client in hub.clients() {
                let connected = found
                    .iter()
                    .find(|(path, _)| path.as_str() == client)
                    .and_then(|(_, interfaces)| interfaces.get("org.bluez.Device1"))
                    .and_then(|device| device.get("Connected"))
                    .and_then(|v| bool::try_from(v).ok());
                if connected != Some(true) {
                    hub.peripheral_closed(&client);
                }
            }
            for (path, interfaces) in &found {
                let Some(device) = interfaces.get("org.bluez.Device1") else {
                    continue;
                };
                // Only devices in range have a signal strength.
                if !path.as_str().starts_with(adapter.as_str())
                    || !device.contains_key("RSSI")
                    || !strings(device.get("UUIDs")).contains(&SERVICE_UUID.to_string())
                    || !busy.lock().unwrap().insert(path.to_string())
                {
                    continue;
                }
                let (connection, hub, writers, busy, path) = (
                    connection.clone(),
                    hub.clone(),
                    writers.clone(),
                    busy.clone(),
                    path.clone(),
                );
                connect_tasks.spawn(async move {
                    let id = path.to_string();
                    if let Err(e) = connect(&connection, &hub, &writers, path.clone()).await {
                        tracing::debug!("Could not connect to a nearby device: {e}");
                        if let Ok(builder) = DeviceProxy::builder(&connection).path(path)
                            && let Ok(device) = builder.build().await
                        {
                            let _ = device.disconnect().await;
                        }
                        // Not again right away.
                        tokio::time::sleep(RETRY_AFTER).await;
                    }
                    writers.lock().unwrap().remove(&id);
                    hub.central_closed(&id);
                    busy.lock().unwrap().remove(&id);
                });
            }
        }
    };

    tokio::join!(writing, scanning);
    Ok(())
}

async fn serve(connection: &Connection, adapter: &OwnedObjectPath, hub: Hub) -> zbus::Result<()> {
    let server = connection.object_server();
    server.at(ROOT, zbus::fdo::ObjectManager).await?;
    server.at(SERVICE, Service).await?;
    server.at(WRITE_CHAR, WriteCharacteristic { hub }).await?;
    server
        .at(NOTIFY_CHAR, NotifyCharacteristic::default())
        .await?;
    server.at(ADVERTISEMENT, Advertisement).await?;

    let gatt = GattManagerProxy::builder(connection)
        .path(adapter.clone())?
        .build()
        .await?;
    gatt.register_application(&ObjectPath::from_static_str_unchecked(ROOT), HashMap::new())
        .await?;
    let advertising = AdvertisingManagerProxy::builder(connection)
        .path(adapter.clone())?
        .build()
        .await?;
    advertising
        .register_advertisement(
            &ObjectPath::from_static_str_unchecked(ADVERTISEMENT),
            HashMap::new(),
        )
        .await
}

async fn notify(connection: &Connection, data: Vec<u8>) -> zbus::Result<()> {
    let characteristic = connection
        .object_server()
        .interface::<_, NotifyCharacteristic>(NOTIFY_CHAR)
        .await?;
    let mut guard = characteristic.get_mut().await;
    guard.value = data;
    guard.value_changed(characteristic.signal_emitter()).await
}

/// Returns once the device is disconnected.
async fn connect(
    connection: &Connection,
    hub: &Hub,
    writers: &Writers,
    path: OwnedObjectPath,
) -> zbus::Result<()> {
    let id = path.to_string();
    let failure = |message: &str| zbus::Error::Failure(message.to_owned());
    let device = DeviceProxy::builder(connection)
        .path(path.clone())?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await?;
    tokio::time::timeout(TIMEOUT, device.connect())
        .await
        .map_err(|_| failure("Connecting took too long"))??;
    for _ in 0..40 {
        if device.services_resolved().await? {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }

    let found = objects(connection).await?;
    let characteristic = |uuid: String| {
        found.iter().find_map(|(candidate, interfaces)| {
            let properties = interfaces.get("org.bluez.GattCharacteristic1")?;
            let own = properties
                .get("UUID")
                .and_then(|v| v.downcast_ref::<String>().ok())?;
            (candidate.as_str().starts_with(&format!("{id}/")) && own == uuid)
                .then(|| candidate.clone())
        })
    };
    let write =
        characteristic(TO_PERIPHERAL_UUID.to_string()).ok_or_else(|| failure("Not one of ours"))?;
    let notify = characteristic(FROM_PERIPHERAL_UUID.to_string())
        .ok_or_else(|| failure("Not one of ours"))?;
    let write = CharacteristicProxy::builder(connection)
        .path(write)?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await?;

    // Every notification has to arrive, so the signals are read directly instead of a cached property.
    let properties = zbus::fdo::PropertiesProxy::builder(connection)
        .destination("org.bluez")?
        .path(notify.clone())?
        .build()
        .await?;
    let mut changes = properties.receive_properties_changed().await?;
    let notify = CharacteristicProxy::builder(connection)
        .path(notify)?
        .build()
        .await?;
    notify.start_notify().await?;

    // Three bytes of a packet are taken by the protocol.
    let max_packet = usize::from(write.mtu().await.unwrap_or(23).max(23)) - 3;
    writers.lock().unwrap().insert(id.clone(), write);
    hub.central_opened(&id, max_packet);

    let mut check = tokio::time::interval(Duration::from_secs(2));
    loop {
        tokio::select! {
            change = changes.next() => {
                match change {
                    Some(change) => {
                        let Ok(arguments) = change.args() else { continue };
                        if let Some(Value::Array(array)) = arguments.changed_properties.get("Value")
                            && let Ok(owned) = array.try_clone()
                            && let Ok(data) = Vec::<u8>::try_from(owned)
                        {
                            hub.central_received(&id, data);
                        }
                    }
                    None => return Ok(()),
                }
            }
            _ = check.tick() => {
                if !device.connected().await.unwrap_or(false) {
                    return Ok(());
                }
            }
        }
    }
}
