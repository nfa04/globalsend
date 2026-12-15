//! Devices in Bluetooth range and direct connections to them, see `localsend::nearby`.
//!
//! The logic runs in Rust. The app answers its questions, and on Android and iOS also
//! drives what only the native code of the app can do: the hotspot, and on Android Bluetooth.

use crate::frb_generated::StreamSink;
use flutter_rust_bridge::frb;
use localsend::nearby::ble::{self, Command, Hub};
use localsend::nearby::hotspot::{self, Credentials, Hosted, Hotspot};
use localsend::nearby::{CertIdentity, Error, ErrorKind, Host, Nearby, NearbyInfo, Phase, State};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

/// How long the app has to answer a question which does not involve the user.
const APP_TIMEOUT: Duration = Duration::from_secs(30);
const HOTSPOT_TIMEOUT: Duration = Duration::from_secs(90);
const CONFIRM_TIMEOUT: Duration = Duration::from_secs(120);

pub struct RsNearbyInfo {
    pub fingerprint: String,
    pub alias: String,
    pub device_model: Option<String>,
    /// The name of a `DeviceType`.
    pub device_type: String,
    pub port: u16,
    pub https: bool,
    pub can_host: bool,
    pub ips: Vec<String>,
}

impl From<NearbyInfo> for RsNearbyInfo {
    fn from(info: NearbyInfo) -> Self {
        Self {
            fingerprint: info.fingerprint,
            alias: info.alias,
            device_model: info.device_model,
            device_type: info.device_type,
            port: info.port,
            https: info.https,
            can_host: info.can_host,
            ips: info.ips,
        }
    }
}

pub enum RsNearbyPhase {
    Requesting,
    Connecting,
    Connected,
}

pub struct RsNearbyConnection {
    pub fingerprint: String,
    pub alias: String,
    pub phase: RsNearbyPhase,
    pub incoming: bool,
}

pub enum RsNearbyError {
    Declined,
    Busy,
    Lost,
    NoHost,
    PermissionDenied,
    Hotspot,
    Unreachable,
}

pub struct RsNearbyFailure {
    pub error: RsNearbyError,
    pub detail: Option<String>,
}

impl From<Error> for RsNearbyFailure {
    fn from(error: Error) -> Self {
        Self {
            error: match error.kind {
                ErrorKind::Declined => RsNearbyError::Declined,
                ErrorKind::Busy => RsNearbyError::Busy,
                ErrorKind::Lost => RsNearbyError::Lost,
                ErrorKind::NoHost => RsNearbyError::NoHost,
                ErrorKind::PermissionDenied => RsNearbyError::PermissionDenied,
                ErrorKind::Hotspot => RsNearbyError::Hotspot,
                ErrorKind::Unreachable => RsNearbyError::Unreachable,
            },
            detail: error.detail,
        }
    }
}

/// A hotspot the user turned on.
pub struct RsNearbyHotspot {
    pub ssid: String,
    pub password: String,
    /// Command the user has to run so that the other device can reach this one.
    pub firewall_command: Option<String>,
}

pub enum RsNearbyHostResult {
    Hosting { hotspot: RsNearbyHotspot },
    Failed { failure: RsNearbyFailure },
}

pub enum RsNearbyResult {
    Connected { ip: String },
    Failed { failure: RsNearbyFailure },
}

pub enum RsNearbyEvent {
    State {
        peers: Vec<RsNearbyInfo>,
        connection: Option<RsNearbyConnection>,
    },
    Status {
        scanning: bool,
        visible: bool,
        problem: Option<String>,
    },

    /// Answer with [RsNearby::respond_info].
    Info {
        request: u64,
    },
    /// Answer with [RsNearby::respond_ips].
    LocalIps {
        request: u64,
    },
    /// Answer with [RsNearby::respond_probe].
    Probe {
        request: u64,
        peer: RsNearbyInfo,
        ips: Vec<String>,
    },
    /// Answer with [RsNearby::respond_bool].
    Confirm {
        request: u64,
        peer: RsNearbyInfo,
    },
    /// Answer with [RsNearby::respond_bool].
    TransferActive {
        request: u64,
        fingerprint: String,
    },
    NetworkChanged,

    // Android and iOS only.
    /// Answer with [RsNearby::respond_hotspot].
    HotspotStart {
        request: u64,
        port: u16,
        ssid: String,
        password: String,
    },
    /// Answer with [RsNearby::respond_done].
    HotspotStop {
        request: u64,
    },
    /// Answer with [RsNearby::respond_done].
    HotspotJoin {
        request: u64,
        ssid: String,
        password: String,
    },
    /// Answer with [RsNearby::respond_done].
    HotspotLeave {
        request: u64,
    },

    // Android only.
    /// Answer with [RsNearby::respond_bool].
    BluetoothWrite {
        request: u64,
        link: String,
        data: Vec<u8>,
    },
    /// Answer with [RsNearby::respond_bool].
    BluetoothNotify {
        request: u64,
        data: Vec<u8>,
    },
}

enum Reply {
    Info(NearbyInfo),
    Ips(Vec<String>),
    Probe(Option<String>),
    Bool(bool),
    Hosted(Result<Hosted, Error>),
    Done(Result<(), Error>),
}

/// Questions of the Rust side which the app has not answered yet.
#[derive(Clone)]
struct App {
    events: mpsc::UnboundedSender<RsNearbyEvent>,
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Reply>>>>,
    next: Arc<AtomicU64>,
}

impl App {
    async fn ask(
        &self,
        timeout: Duration,
        event: impl FnOnce(u64) -> RsNearbyEvent,
    ) -> Option<Reply> {
        struct PendingGuard<'a> {
            pending: &'a Arc<Mutex<HashMap<u64, oneshot::Sender<Reply>>>>,
            request: u64,
        }
        impl Drop for PendingGuard<'_> {
            fn drop(&mut self) {
                self.pending
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&self.request);
            }
        }

        let request = self.next.fetch_add(1, Ordering::Relaxed);
        let (reply, replied) = oneshot::channel();
        self.pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(request, reply);
        let _guard = PendingGuard {
            pending: &self.pending,
            request,
        };
        match self.events.send(event(request)) {
            Ok(()) => tokio::time::timeout(timeout, replied).await.ok()?.ok(),
            Err(_) => None,
        }
    }

    fn reply(&self, request: u64, reply: Reply) {
        if let Some(pending) = self
            .pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&request)
        {
            let _ = pending.send(reply);
        }
    }
}

struct AppHost {
    app: App,
    hotspot: Arc<dyn Hotspot>,
}

#[async_trait::async_trait]
impl Host for AppHost {
    async fn info(&self) -> NearbyInfo {
        match self
            .app
            .ask(APP_TIMEOUT, |request| RsNearbyEvent::Info { request })
            .await
        {
            Some(Reply::Info(info)) => NearbyInfo {
                can_host: self.hotspot.can_host(),
                concurrent_host: self.hotspot.can_host_concurrently(),
                ..info
            },
            _ => NearbyInfo::default(),
        }
    }

    async fn local_ips(&self) -> Vec<String> {
        match self
            .app
            .ask(APP_TIMEOUT, |request| RsNearbyEvent::LocalIps { request })
            .await
        {
            Some(Reply::Ips(ips)) => ips,
            _ => Vec::new(),
        }
    }

    async fn probe(&self, peer: &NearbyInfo, ips: &[String]) -> Option<String> {
        let event = |request| RsNearbyEvent::Probe {
            request,
            peer: peer.clone().into(),
            ips: ips.to_vec(),
        };
        match self.app.ask(APP_TIMEOUT, event).await {
            Some(Reply::Probe(ip)) => ip,
            _ => None,
        }
    }

    async fn confirm(&self, peer: &NearbyInfo) -> bool {
        let event = |request| RsNearbyEvent::Confirm {
            request,
            peer: peer.clone().into(),
        };
        matches!(
            self.app.ask(CONFIRM_TIMEOUT, event).await,
            Some(Reply::Bool(true))
        )
    }

    async fn transfer_active(&self, fingerprint: &str) -> bool {
        let event = |request| RsNearbyEvent::TransferActive {
            request,
            fingerprint: fingerprint.to_owned(),
        };
        matches!(
            self.app.ask(APP_TIMEOUT, event).await,
            Some(Reply::Bool(true))
        )
    }

    async fn network_changed(&self) {
        let _ = self.app.events.send(RsNearbyEvent::NetworkChanged);
    }
}

/// The hotspot of Android and iOS.
struct AppHotspot(App);

impl AppHotspot {
    async fn done(&self, event: impl FnOnce(u64) -> RsNearbyEvent) -> Result<(), Error> {
        match self.0.ask(HOTSPOT_TIMEOUT, event).await {
            Some(Reply::Done(result)) => result,
            _ => Err(ErrorKind::Hotspot.into()),
        }
    }
}

#[async_trait::async_trait]
impl Hotspot for AppHotspot {
    fn can_host(&self) -> bool {
        // Apple does not let apps create a hotspot.
        cfg!(target_os = "android")
    }

    async fn start(&self, port: u16) -> Result<Hosted, Error> {
        // Android replaces these with its own where it has to.
        let suggested = Credentials::generate()?;
        let event = |request| RsNearbyEvent::HotspotStart {
            request,
            port,
            ssid: suggested.ssid,
            password: suggested.password,
        };
        match self.0.ask(HOTSPOT_TIMEOUT, event).await {
            Some(Reply::Hosted(result)) => result,
            _ => Err(ErrorKind::Hotspot.into()),
        }
    }

    async fn stop(&self) {
        let _ = self
            .done(|request| RsNearbyEvent::HotspotStop { request })
            .await;
    }

    async fn join(&self, credentials: &Credentials) -> Result<(), Error> {
        let credentials = credentials.clone();
        self.done(|request| RsNearbyEvent::HotspotJoin {
            request,
            ssid: credentials.ssid,
            password: credentials.password,
        })
        .await
    }

    async fn leave(&self) {
        let _ = self
            .done(|request| RsNearbyEvent::HotspotLeave { request })
            .await;
    }
}

fn error(kind: RsNearbyError, detail: Option<String>) -> Error {
    Error {
        kind: match kind {
            RsNearbyError::Declined => ErrorKind::Declined,
            RsNearbyError::Busy => ErrorKind::Busy,
            RsNearbyError::Lost => ErrorKind::Lost,
            RsNearbyError::NoHost => ErrorKind::NoHost,
            RsNearbyError::PermissionDenied => ErrorKind::PermissionDenied,
            RsNearbyError::Hotspot => ErrorKind::Hotspot,
            RsNearbyError::Unreachable => ErrorKind::Unreachable,
        },
        detail,
    }
}

pub struct RsNearby {
    nearby: Nearby,
    app: App,
    hub: Hub,
    can_host: bool,
    events: Mutex<Option<mpsc::UnboundedReceiver<RsNearbyEvent>>>,
    tasks: Vec<JoinHandle<()>>,
    shutdown: CancellationToken,
}

/// Starts looking for devices and being visible to them.
///
/// `certificate` and `private_key` are those of the server, in PEM.
pub async fn start_nearby(certificate: String, private_key: String) -> anyhow::Result<RsNearby> {
    let identity = Arc::new(CertIdentity::new(&certificate, &private_key)?);
    let (events_tx, events) = mpsc::unbounded_channel();
    let app = App {
        events: events_tx.clone(),
        pending: Arc::default(),
        next: Arc::default(),
    };
    let hotspot: Arc<dyn Hotspot> = if cfg!(any(target_os = "android", target_os = "ios")) {
        Arc::new(AppHotspot(app.clone()))
    } else {
        hotspot::system()
    };
    let (hub, links, mut commands) = Hub::new();
    let host = Arc::new(AppHost {
        app: app.clone(),
        hotspot: hotspot.clone(),
    });
    let can_host = hotspot.can_host();
    let nearby = Nearby::new(host, identity, hotspot, links);

    let (status_tx, mut status) = watch::channel(ble::Status::default());
    let bluetooth = if ble::BUILT_IN {
        tokio::spawn(ble::run(hub.clone(), commands, status_tx))
    } else {
        let app = app.clone();
        tokio::spawn(async move {
            // Nothing to report, the app does it.
            let _status = status_tx;
            while let Some(command) = commands.recv().await {
                let app = app.clone();
                // Devices must not wait for each other.
                tokio::spawn(async move {
                    match command {
                        Command::Write { id, data, done } => {
                            let event = |request| RsNearbyEvent::BluetoothWrite {
                                request,
                                link: id,
                                data,
                            };
                            let sent = matches!(
                                app.ask(APP_TIMEOUT, event).await,
                                Some(Reply::Bool(true))
                            );
                            let _ = done.send(sent);
                        }
                        Command::Notify { data, done } => {
                            let event = |request| RsNearbyEvent::BluetoothNotify { request, data };
                            let sent = matches!(
                                app.ask(APP_TIMEOUT, event).await,
                                Some(Reply::Bool(true))
                            );
                            let _ = done.send(sent);
                        }
                    }
                });
            }
        })
    };

    let report_status = tokio::spawn({
        let events = events_tx.clone();
        async move {
            while status.changed().await.is_ok() {
                let status = status.borrow_and_update().clone();
                let event = RsNearbyEvent::Status {
                    scanning: status.scanning,
                    visible: status.visible,
                    problem: status.problem,
                };
                if events.send(event).is_err() {
                    break;
                }
            }
        }
    });
    let mut state = nearby.state();
    let report_state = tokio::spawn(async move {
        while state.changed().await.is_ok() {
            let event = convert(state.borrow_and_update().clone());
            if events_tx.send(event).is_err() {
                break;
            }
        }
    });

    Ok(RsNearby {
        nearby,
        app,
        hub,
        can_host,
        events: Mutex::new(Some(events)),
        tasks: vec![bluetooth, report_status, report_state],
        shutdown: CancellationToken::new(),
    })
}

fn convert(state: State) -> RsNearbyEvent {
    RsNearbyEvent::State {
        peers: state.peers.into_values().map(Into::into).collect(),
        connection: state.connection.map(|connection| RsNearbyConnection {
            fingerprint: connection.fingerprint,
            alias: connection.alias,
            phase: match connection.phase {
                Phase::Requesting => RsNearbyPhase::Requesting,
                Phase::Connecting => RsNearbyPhase::Connecting,
                Phase::Connected => RsNearbyPhase::Connected,
            },
            incoming: connection.incoming,
        }),
    }
}

impl RsNearby {
    /// Runs until [RsNearby::shutdown]. Can only be called once.
    pub async fn listen(&self, sink: StreamSink<RsNearbyEvent>) {
        let Some(mut events) = self
            .events
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        else {
            return;
        };
        loop {
            tokio::select! {
                _ = self.shutdown.cancelled() => break,
                event = events.recv() => match event {
                    Some(event) => {
                        if sink.add(event).is_err() {
                            break;
                        }
                    }
                    None => break,
                }
            }
        }
    }

    /// Returns an address of the device, connecting to it first if needed.
    pub async fn connect(&self, fingerprint: String) -> RsNearbyResult {
        match self.nearby.connect(&fingerprint).await {
            Ok(ip) => RsNearbyResult::Connected { ip },
            Err(e) => RsNearbyResult::Failed { failure: e.into() },
        }
    }

    pub async fn disconnect(&self) {
        self.nearby.disconnect().await;
    }

    /// Whether this device can create a hotspot.
    #[frb(sync)]
    pub fn can_host(&self) -> bool {
        self.can_host
    }

    /// Creates a hotspot other devices can join by hand.
    pub async fn host(&self) -> RsNearbyHostResult {
        match self.nearby.host().await {
            Ok(hosted) => RsNearbyHostResult::Hosting {
                hotspot: RsNearbyHotspot {
                    ssid: hosted.credentials.ssid,
                    password: hosted.credentials.password,
                    firewall_command: hosted.firewall_command,
                },
            },
            Err(e) => RsNearbyHostResult::Failed { failure: e.into() },
        }
    }

    pub async fn stop_hosting(&self) {
        self.nearby.stop_hosting().await;
    }

    pub async fn shutdown(&self) {
        let cleanup = async {
            self.nearby.stop_hosting().await;
            self.nearby.disconnect().await;
        };
        let _ = tokio::time::timeout(Duration::from_secs(15), cleanup).await;
        self.shutdown.cancel();
        for task in &self.tasks {
            task.abort();
        }
    }

    #[frb(sync)]
    pub fn respond_info(&self, request: u64, info: RsNearbyInfo) {
        let info = NearbyInfo {
            fingerprint: info.fingerprint,
            alias: info.alias,
            device_model: info.device_model,
            device_type: info.device_type,
            port: info.port,
            https: info.https,
            can_host: info.can_host,
            concurrent_host: false,
            ips: info.ips,
        };
        self.app.reply(request, Reply::Info(info));
    }

    #[frb(sync)]
    pub fn respond_ips(&self, request: u64, ips: Vec<String>) {
        self.app.reply(request, Reply::Ips(ips));
    }

    #[frb(sync)]
    pub fn respond_probe(&self, request: u64, ip: Option<String>) {
        self.app.reply(request, Reply::Probe(ip));
    }

    #[frb(sync)]
    pub fn respond_bool(&self, request: u64, value: bool) {
        self.app.reply(request, Reply::Bool(value));
    }

    #[frb(sync)]
    pub fn respond_hotspot(
        &self,
        request: u64,
        ssid: String,
        password: String,
        failure: Option<RsNearbyFailure>,
    ) {
        let result = match failure {
            Some(failure) => Err(error(failure.error, failure.detail)),
            None => Ok(Hosted {
                credentials: Credentials { ssid, password },
                firewall_command: None,
            }),
        };
        self.app.reply(request, Reply::Hosted(result));
    }

    #[frb(sync)]
    pub fn respond_done(&self, request: u64, failure: Option<RsNearbyFailure>) {
        let result = match failure {
            Some(failure) => Err(error(failure.error, failure.detail)),
            None => Ok(()),
        };
        self.app.reply(request, Reply::Done(result));
    }

    // What the Android code reports about Bluetooth.

    #[frb(sync)]
    pub fn bluetooth_central_opened(&self, link: String, max_packet: u32) {
        self.hub.central_opened(&link, max_packet as usize);
    }

    #[frb(sync)]
    pub fn bluetooth_central_received(&self, link: String, data: Vec<u8>) {
        self.hub.central_received(&link, data);
    }

    #[frb(sync)]
    pub fn bluetooth_central_closed(&self, link: String) {
        self.hub.central_closed(&link);
    }

    #[frb(sync)]
    pub fn bluetooth_peripheral_received(&self, client: String, data: Vec<u8>) {
        self.hub.peripheral_received(&client, data);
    }

    #[frb(sync)]
    pub fn bluetooth_peripheral_closed(&self, client: String) {
        self.hub.peripheral_closed(&client);
    }
}
