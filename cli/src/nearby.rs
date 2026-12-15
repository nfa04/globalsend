//! Devices in Bluetooth range: they are found without a shared network, and are
//! connected through a hotspot when there is none, see `localsend::nearby`.

use crate::app::AppEvent;
use crate::storage::Identity;
use localsend::discovery::{DeviceChannel, DiscoveryHandle, HttpChannel, StatefulDevice};
use localsend::model::discovery::ProtocolType;
use localsend::nearby::ble::{self, Hub, Status};
use localsend::nearby::hotspot::{self, Hosted, Hotspot};
use localsend::nearby::{CertIdentity, Host, Nearby, NearbyInfo, State};
use localsend::util::interface::{InterfaceFilter, local_interface_addresses};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;

/// Something about the devices in Bluetooth range.
pub enum NearbyEvent {
    State(State),

    /// What of Bluetooth works.
    Status(Status),

    /// Another device wants to connect. Dropping the answer declines.
    Confirm {
        alias: String,
        answer: oneshot::Sender<bool>,
    },

    /// [CliNearby::connect] is done: an address of the device, or why not.
    Connected {
        fingerprint: String,
        result: Result<String, String>,
    },

    /// [CliNearby::host] is done.
    Hotspot(Result<Hosted, String>),
}

struct CliHost {
    identity: Arc<Identity>,
    discovery: Arc<DiscoveryHandle>,
    hotspot: Arc<dyn Hotspot>,
    events_tx: mpsc::Sender<AppEvent>,
    /// The devices a transfer is running with.
    active: Arc<Mutex<HashSet<String>>>,
}

#[async_trait::async_trait]
impl Host for CliHost {
    async fn info(&self) -> NearbyInfo {
        NearbyInfo {
            fingerprint: self.identity.fingerprint.clone(),
            alias: self.identity.alias.clone(),
            device_model: Some("CLI".to_string()),
            device_type: "headless".to_string(),
            port: self.identity.port,
            https: true,
            can_host: self.hotspot.can_host(),
            concurrent_host: self.hotspot.can_host_concurrently(),
            ips: self.local_ips().await,
        }
    }

    async fn local_ips(&self) -> Vec<String> {
        local_interface_addresses(&InterfaceFilter::default())
            .unwrap_or_default()
            .into_iter()
            .map(|ip| ip.to_string())
            .collect()
    }

    async fn probe(&self, peer: &NearbyInfo, ips: &[String]) -> Option<String> {
        let protocol = match peer.https {
            true => ProtocolType::Https,
            false => ProtocolType::Http,
        };
        let channels = ips
            .iter()
            .map(|ip| HttpChannel {
                host: ip.clone(),
                port: peer.port,
                protocol,
            })
            .collect();
        let found = self
            .discovery
            .discover_known_http_channels(channels)
            .await
            .ok()?;
        found
            .into_iter()
            .filter(|stored| stored.device.fingerprint == peer.fingerprint)
            .find_map(|stored| {
                stored
                    .get_ranked_channels()
                    .into_iter()
                    .filter_map(DeviceChannel::http)
                    .find(|channel| ips.contains(&channel.host))
                    .map(|channel| channel.host.clone())
            })
    }

    async fn confirm(&self, peer: &NearbyInfo) -> bool {
        let (answer, answered) = oneshot::channel();
        let event = NearbyEvent::Confirm {
            alias: peer.alias.clone(),
            answer,
        };
        if self.events_tx.send(AppEvent::Nearby(event)).await.is_err() {
            return false;
        }
        answered.await.unwrap_or(false)
    }

    async fn transfer_active(&self, fingerprint: &str) -> bool {
        self.active.lock().unwrap().contains(fingerprint)
    }

    async fn network_changed(&self) {}
}

pub struct CliNearby {
    nearby: Nearby,
    events_tx: mpsc::Sender<AppEvent>,
    active: Arc<Mutex<HashSet<String>>>,
    tasks: Vec<JoinHandle<()>>,
}

impl CliNearby {
    pub fn start(
        identity: Arc<Identity>,
        discovery: Arc<DiscoveryHandle>,
        events_tx: mpsc::Sender<AppEvent>,
        bluetooth: bool,
    ) -> anyhow::Result<Self> {
        let proof = Arc::new(CertIdentity::new(&identity.cert_pem, &identity.key_pem)?);
        let hotspot = hotspot::system();
        let (hub, links, commands) = Hub::new();
        let (status_tx, mut status) = watch::channel(Status::default());
        let active = Arc::<Mutex<HashSet<String>>>::default();
        let nearby = Nearby::new(
            Arc::new(CliHost {
                identity,
                discovery,
                hotspot: hotspot.clone(),
                events_tx: events_tx.clone(),
                active: active.clone(),
            }),
            proof,
            hotspot,
            links,
        );

        let bluetooth = tokio::spawn(async move {
            if bluetooth {
                ble::run(hub, commands, status_tx).await;
            }
        });
        let report_status = tokio::spawn({
            let events_tx = events_tx.clone();
            async move {
                while status.changed().await.is_ok() {
                    let event = NearbyEvent::Status(status.borrow_and_update().clone());
                    if events_tx.send(AppEvent::Nearby(event)).await.is_err() {
                        break;
                    }
                }
            }
        });
        let mut state = nearby.state();
        let report_state = tokio::spawn({
            let events_tx = events_tx.clone();
            async move {
                while state.changed().await.is_ok() {
                    let event = NearbyEvent::State(state.borrow_and_update().clone());
                    if events_tx.send(AppEvent::Nearby(event)).await.is_err() {
                        break;
                    }
                }
            }
        });

        Ok(Self {
            nearby,
            events_tx,
            active,
            tasks: vec![bluetooth, report_status, report_state],
        })
    }

    /// Connects in the background, reporting with [NearbyEvent::Connected].
    pub fn connect(&self, fingerprint: String) {
        let nearby = self.nearby.clone();
        let events_tx = self.events_tx.clone();
        tokio::spawn(async move {
            let result = nearby
                .connect(&fingerprint)
                .await
                .map_err(|e| e.to_string());
            let event = NearbyEvent::Connected {
                fingerprint,
                result,
            };
            let _ = events_tx.send(AppEvent::Nearby(event)).await;
        });
    }

    /// Creates a hotspot in the background, reporting with [NearbyEvent::Hotspot].
    pub fn host(&self) {
        let nearby = self.nearby.clone();
        let events_tx = self.events_tx.clone();
        tokio::spawn(async move {
            let result = nearby.host().await.map_err(|e| e.to_string());
            let event = NearbyEvent::Hotspot(result);
            let _ = events_tx.send(AppEvent::Nearby(event)).await;
        });
    }

    pub fn stop_hosting(&self) {
        let nearby = self.nearby.clone();
        tokio::spawn(async move { nearby.stop_hosting().await });
    }

    /// Which devices a transfer is running with, their connection must stay.
    pub fn set_active(&self, fingerprints: HashSet<String>) {
        *self.active.lock().unwrap() = fingerprints;
    }

    /// Ends the connection, without waiting for it.
    pub fn cancel(&self) {
        let nearby = self.nearby.clone();
        tokio::spawn(async move { nearby.disconnect().await });
    }

    /// Removes the hotspot and stops Bluetooth.
    pub async fn shutdown(self) {
        // A hanging system command must not keep the program open.
        let cleanup = async {
            self.nearby.stop_hosting().await;
            self.nearby.disconnect().await;
        };
        let _ = tokio::time::timeout(Duration::from_secs(15), cleanup).await;
        for task in self.tasks {
            task.abort();
        }
    }
}

/// The device as it has to be dialed: only at the address the connection was made to.
pub fn at_address(
    discovery: &DiscoveryHandle,
    fingerprint: &str,
    host: &str,
) -> Option<StatefulDevice> {
    let mut device = discovery.device_by_fingerprint(fingerprint)?;
    device
        .channels
        .retain(|channel, _| channel.http().is_some_and(|http| http.host == host));
    (!device.channels.is_empty()).then_some(device)
}
