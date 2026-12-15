//! Two devices in one process, with a radio that carries their packets.

use localsend_nearby::ble::{Command, Hub};
use localsend_nearby::hotspot::{Credentials, Hosted, Hotspot};
use localsend_nearby::{Error, ErrorKind, Host, Identity, Nearby, NearbyInfo, Phase, Proof};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;

const PASSWORD: &str = "very-secret-password";

/// Which hotspot every device is on.
#[derive(Default)]
struct Air {
    networks: Mutex<HashMap<String, String>>,
    packets: Mutex<Vec<u8>>,
    silent: AtomicBool,
}

struct Device {
    name: &'static str,
    device_type: &'static str,
    air: Arc<Air>,
    can_host: bool,
    concurrent_host: AtomicBool,
    fail_host: AtomicBool,
    accept: AtomicBool,
    active: AtomicBool,
    asked: AtomicUsize,
    start_delay: AtomicUsize,
    log: Mutex<Vec<&'static str>>,
}

impl Device {
    fn new(
        air: &Arc<Air>,
        name: &'static str,
        device_type: &'static str,
        can_host: bool,
    ) -> Arc<Self> {
        Arc::new(Self {
            name,
            device_type,
            air: air.clone(),
            can_host,
            concurrent_host: AtomicBool::new(false),
            fail_host: AtomicBool::new(false),
            accept: AtomicBool::new(true),
            active: AtomicBool::new(false),
            asked: AtomicUsize::new(0),
            start_delay: AtomicUsize::new(0),
            log: Mutex::default(),
        })
    }

    fn log(&self) -> Vec<&'static str> {
        self.log.lock().unwrap().clone()
    }

    fn network(&self) -> Option<String> {
        self.air.networks.lock().unwrap().get(self.name).cloned()
    }
}

#[async_trait::async_trait]
impl Host for Device {
    async fn info(&self) -> NearbyInfo {
        NearbyInfo {
            fingerprint: self.name.to_owned(),
            alias: self.name.to_owned(),
            device_type: self.device_type.to_owned(),
            port: 53317,
            https: true,
            can_host: self.can_host,
            concurrent_host: self.concurrent_host.load(Ordering::SeqCst),
            ips: self.local_ips().await,
            ..NearbyInfo::default()
        }
    }

    async fn local_ips(&self) -> Vec<String> {
        self.network()
            .map(|n| format!("{n}-{}", self.name))
            .into_iter()
            .collect()
    }

    async fn probe(&self, peer: &NearbyInfo, ips: &[String]) -> Option<String> {
        let networks = self.air.networks.lock().unwrap();
        let shared = networks.get(self.name)? == networks.get(&peer.fingerprint)?;
        ips.first().filter(|_| shared).cloned()
    }

    async fn confirm(&self, _peer: &NearbyInfo) -> bool {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.accept.load(Ordering::SeqCst)
    }

    async fn transfer_active(&self, _fingerprint: &str) -> bool {
        self.active.load(Ordering::SeqCst)
    }

    async fn network_changed(&self) {}
}

#[async_trait::async_trait]
impl Hotspot for Device {
    fn can_host(&self) -> bool {
        self.can_host
    }

    fn can_host_concurrently(&self) -> bool {
        self.concurrent_host.load(Ordering::SeqCst)
    }

    async fn start(&self, _port: u16) -> Result<Hosted, Error> {
        self.log.lock().unwrap().push("start");
        let delay = self.start_delay.load(Ordering::SeqCst);
        if delay > 0 {
            tokio::time::sleep(Duration::from_millis(delay as u64)).await;
        }
        if self.fail_host.load(Ordering::SeqCst) {
            return Err(Error::with(ErrorKind::Hotspot, "broken"));
        }
        let ssid = format!("net-{}", self.name);
        self.air
            .networks
            .lock()
            .unwrap()
            .insert(self.name.to_owned(), ssid.clone());
        Ok(Hosted {
            credentials: Credentials {
                ssid,
                password: PASSWORD.to_owned(),
            },
            firewall_command: None,
        })
    }

    async fn stop(&self) {
        self.log.lock().unwrap().push("stop");
        self.air.networks.lock().unwrap().remove(self.name);
    }

    async fn join(&self, credentials: &Credentials) -> Result<(), Error> {
        assert_eq!(credentials.password, PASSWORD);
        self.log.lock().unwrap().push("join");
        self.air
            .networks
            .lock()
            .unwrap()
            .insert(self.name.to_owned(), credentials.ssid.clone());
        Ok(())
    }

    async fn leave(&self) {
        self.log.lock().unwrap().push("leave");
        self.air.networks.lock().unwrap().remove(self.name);
    }
}

/// The "certificate" is the name of the device.
struct Named(&'static str);

impl Identity for Named {
    fn prove(&self, message: &[u8]) -> Option<Proof> {
        Some(Proof {
            certificate: self.0.to_owned(),
            signature: sign(self.0, message),
        })
    }

    fn verify(&self, proof: &Proof, message: &[u8]) -> Option<String> {
        (proof.signature == sign(&proof.certificate, message)).then(|| proof.certificate.clone())
    }
}

fn sign(name: &str, message: &[u8]) -> String {
    format!("{:x?}", Sha256::digest([name.as_bytes(), message].concat()))
}

fn nearby(device: &Arc<Device>) -> (Nearby, Hub, mpsc::Receiver<Command>) {
    let (hub, links, commands) = Hub::new();
    let nearby = Nearby::new(
        device.clone(),
        Arc::new(Named(device.name)),
        device.clone(),
        links,
    );
    (nearby, hub, commands)
}

/// `from` is the central, `to` the peripheral.
fn radio(
    air: Arc<Air>,
    from: (&'static str, Hub, mpsc::Receiver<Command>),
    to: (&'static str, Hub, mpsc::Receiver<Command>),
    max_packet: usize,
) {
    let (central, central_hub, mut writes) = from;
    let (peripheral, peripheral_hub, mut notifications) = to;
    central_hub.central_opened(peripheral, max_packet);
    let recorded = air.clone();
    tokio::spawn(async move {
        while let Some(command) = writes.recv().await {
            let Command::Write { data, done, .. } = command else {
                panic!("expected a write")
            };
            assert!(data.len() <= max_packet);
            recorded.packets.lock().unwrap().extend_from_slice(&data);
            if !recorded.silent.load(Ordering::SeqCst) {
                peripheral_hub.peripheral_received(central, data);
            }
            let _ = done.send(true);
        }
    });
    tokio::spawn(async move {
        while let Some(command) = notifications.recv().await {
            let Command::Notify { data, done } = command else {
                panic!("expected a notification")
            };
            assert!(data.len() <= max_packet);
            air.packets.lock().unwrap().extend_from_slice(&data);
            if !air.silent.load(Ordering::SeqCst) {
                central_hub.central_received(peripheral, data);
            }
            let _ = done.send(true);
        }
    });
}

struct Pair {
    air: Arc<Air>,
    a: Arc<Device>,
    b: Arc<Device>,
    sender: Nearby,
    receiver: Nearby,
}

async fn pair(a: (&'static str, bool), b: (&'static str, bool), max_packet: usize) -> Pair {
    let air = Arc::new(Air::default());
    let a_device = Device::new(&air, "a", a.0, a.1);
    let b_device = Device::new(&air, "b", b.0, b.1);
    let (sender, a_hub, a_commands) = nearby(&a_device);
    let (receiver, b_hub, b_commands) = nearby(&b_device);
    radio(
        air.clone(),
        ("a", a_hub, a_commands),
        ("b", b_hub, b_commands),
        max_packet,
    );
    let mut state = sender.state();
    state.wait_for(|s| s.peers.contains_key("b")).await.unwrap();
    receiver
        .state()
        .wait_for(|s| s.peers.contains_key("a"))
        .await
        .unwrap();
    Pair {
        air,
        a: a_device,
        b: b_device,
        sender,
        receiver,
    }
}

#[tokio::test(start_paused = true)]
async fn the_computer_hosts_and_the_password_cannot_be_read_from_the_air() {
    let pair = pair(("mobile", true), ("desktop", true), 512).await;

    let ip = pair.sender.connect("b").await.unwrap();

    assert_eq!(ip, "net-b-b");
    assert_eq!(pair.b.log(), ["start"]);
    assert_eq!(pair.a.log(), ["join"]);
    assert_eq!(pair.b.asked.load(Ordering::SeqCst), 1);
    let packets = pair.air.packets.lock().unwrap().clone();
    for secret in [PASSWORD, "net-b"] {
        assert!(
            !packets
                .windows(secret.len())
                .any(|w| w == secret.as_bytes()),
            "{secret} was readable"
        );
    }

    pair.sender.disconnect().await;
    let mut state = pair.receiver.state();
    state.wait_for(|s| s.connection.is_none()).await.unwrap();
    assert_eq!(pair.a.log(), ["join", "leave"]);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(pair.b.log(), ["start", "stop"]);
}

#[tokio::test(start_paused = true)]
async fn works_with_the_smallest_packets() {
    let pair = pair(("desktop", true), ("mobile", false), 20).await;

    assert_eq!(pair.sender.connect("b").await.unwrap(), "net-a-b");
    assert_eq!(pair.a.log(), ["start"]);
    assert_eq!(pair.b.log(), ["join"]);
}

#[tokio::test(start_paused = true)]
async fn the_other_side_hosts_when_the_first_one_fails() {
    let pair = pair(("desktop", true), ("mobile", true), 185).await;
    pair.a.fail_host.store(true, Ordering::SeqCst);

    assert_eq!(pair.sender.connect("b").await.unwrap(), "net-b-b");
    assert_eq!(pair.a.log(), ["start", "join"]);
    assert_eq!(pair.b.log(), ["start"]);
}

#[tokio::test(start_paused = true)]
async fn nothing_changes_when_declined() {
    let pair = pair(("desktop", true), ("desktop", true), 185).await;
    pair.b.accept.store(false, Ordering::SeqCst);

    let error = pair.sender.connect("b").await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Declined);
    assert!(pair.a.log().is_empty() && pair.b.log().is_empty());
    assert!(pair.sender.state().borrow().connection.is_none());
}

#[tokio::test(start_paused = true)]
async fn a_hotspot_turned_on_by_hand_stays_until_it_is_stopped() {
    let pair = pair(("desktop", true), ("mobile", true), 512).await;

    let hosted = pair.sender.host().await.unwrap();
    assert_eq!(hosted.credentials.password, PASSWORD);
    assert_eq!(pair.sender.host().await.unwrap_err().kind, ErrorKind::Busy);
    pair.sender.disconnect().await;
    assert_eq!(pair.a.log(), ["start"]);

    pair.sender.stop_hosting().await;
    pair.sender.stop_hosting().await;
    assert_eq!(pair.a.log(), ["start", "stop"]);
}

#[tokio::test(start_paused = true)]
async fn needs_one_device_which_can_host() {
    let pair = pair(("mobile", false), ("mobile", false), 185).await;

    assert_eq!(
        pair.sender.connect("b").await.unwrap_err().kind,
        ErrorKind::NoHost
    );
    assert_eq!(pair.b.asked.load(Ordering::SeqCst), 0);
}

#[tokio::test(start_paused = true)]
async fn the_hotspot_goes_away_after_the_transfer() {
    let pair = pair(("desktop", true), ("desktop", true), 185).await;
    pair.sender.connect("b").await.unwrap();
    pair.a.active.store(true, Ordering::SeqCst);
    pair.b.active.store(true, Ordering::SeqCst);

    tokio::time::sleep(Duration::from_secs(600)).await;
    assert_eq!(
        pair.sender
            .state()
            .borrow()
            .connection
            .as_ref()
            .unwrap()
            .phase,
        Phase::Connected
    );

    pair.a.active.store(false, Ordering::SeqCst);
    pair.b.active.store(false, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_secs(20)).await;
    assert!(pair.sender.state().borrow().connection.is_none());
    assert!(pair.receiver.state().borrow().connection.is_none());
    assert_eq!(pair.a.network(), None);
    assert_eq!(pair.b.network(), None);
}

#[tokio::test(start_paused = true)]
async fn prefers_device_that_can_host_without_dropping_wifi() {
    let pair = pair(("desktop", true), ("mobile", true), 185).await;
    // Even though `a` is a desktop, `b` can host concurrently without dropping Wi-Fi.
    pair.b.concurrent_host.store(true, Ordering::SeqCst);

    let ip = pair.sender.connect("b").await.unwrap();
    assert_eq!(ip, "net-b-b");
    assert_eq!(pair.a.log(), vec!["join"]);
    assert_eq!(pair.b.log(), vec!["start"]);
}

#[tokio::test(start_paused = true)]
async fn removes_peer_when_it_stops_responding() {
    let pair = pair(("mobile", true), ("mobile", true), 185).await;
    assert!(pair.sender.state().borrow().peers.contains_key("b"));

    // Drop packets in the air without closing the link, simulating a peer vanishing silently.
    pair.air.silent.store(true, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_secs(35)).await;

    assert!(!pair.sender.state().borrow().peers.contains_key("b"));
    assert!(!pair.receiver.state().borrow().peers.contains_key("a"));
}

#[tokio::test(start_paused = true)]
async fn disconnect_while_starting_hotspot_does_not_leak_hotspot() {
    let pair = pair(("desktop", true), ("mobile", false), 185).await;
    pair.a.start_delay.store(500, Ordering::SeqCst);

    let sender = pair.sender.clone();
    let connecting = tokio::spawn(async move { sender.connect("b").await });
    tokio::time::sleep(Duration::from_millis(100)).await;

    pair.sender.disconnect().await;
    let result = connecting.await.unwrap();
    assert!(result.is_err());

    tokio::time::sleep(Duration::from_millis(600)).await;
    assert!(pair.sender.state().borrow().connection.is_none());
    assert_eq!(pair.a.network(), None);
    assert!(pair.a.log().contains(&"stop"));
}
