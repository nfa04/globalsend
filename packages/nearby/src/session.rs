//! Who is around, and the connection to one of them.

use crate::hotspot::{Credentials, Hosted, Hotspot};
use crate::link::{self, RawLink, SealedLink};
use crate::{Error, ErrorKind, Host, Identity, NearbyInfo};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};

/// How long the user of the other device has to accept.
const ACCEPT_TIMEOUT: Duration = Duration::from_secs(60);
const HOST_TIMEOUT: Duration = Duration::from_secs(60);
const JOIN_TIMEOUT: Duration = Duration::from_secs(90);
const REFRESH_TIMEOUT: Duration = Duration::from_secs(5);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(20);
const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(10);
const WATCH_INTERVAL: Duration = Duration::from_secs(2);
const RETRY: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Requesting,
    Connecting,
    Connected,
}

/// The direct connection to one other device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub fingerprint: String,
    pub alias: String,
    pub phase: Phase,
    /// The other device asked for it.
    pub incoming: bool,
    /// Tells apart connections to the same device.
    id: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Devices in Bluetooth range, by fingerprint.
    pub peers: BTreeMap<String, NearbyInfo>,
    pub connection: Option<Connection>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
enum Message {
    Hello(NearbyInfo),
    Refresh,
    Connect,
    Accept,
    Decline,
    Busy,
    Host,
    Hosting {
        ssid: String,
        password: String,
        ips: Vec<String>,
        firewall_blocked: bool,
    },
    Join {
        ssid: String,
        password: String,
    },
    Joined {
        ips: Vec<String>,
    },
    Failed {
        error: ErrorKind,
        detail: Option<String>,
    },
    Bye,
}

/// The answers a request waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Awaited {
    Hello,
    Consent,
    Hosting,
    Joined,
}

impl Awaited {
    fn matches(self, message: &Message) -> bool {
        matches!(
            (self, message),
            (Awaited::Hello, Message::Hello(_))
                | (
                    Awaited::Consent,
                    Message::Accept | Message::Decline | Message::Busy
                )
                | (
                    Awaited::Hosting,
                    Message::Hosting { .. } | Message::Failed { .. }
                )
                | (
                    Awaited::Joined,
                    Message::Joined { .. } | Message::Failed { .. }
                )
        )
    }
}

/// The hotspot this device is on because of this connection.
#[derive(Clone, Copy)]
enum Holding {
    Hosted,
    Joined,
    /// The user turned it on with [Nearby::host], connections leave it alone.
    Manual,
}

#[derive(Default)]
struct Shared {
    state: State,
    links: HashMap<String, Vec<(u64, Arc<link::Sender>)>>,
    awaiting: HashMap<(String, Awaited), oneshot::Sender<Message>>,
    manual_hosting: bool,
    next_id: u64,
    idle: u32,
    transferred: bool,
}

struct Inner {
    host: Arc<dyn Host>,
    identity: Arc<dyn Identity>,
    hotspot: Arc<dyn Hotspot>,
    shared: Mutex<Shared>,
    state: watch::Sender<State>,
    /// Held while the hotspot is changed.
    holding: tokio::sync::Mutex<Option<Holding>>,
}

/// Cheap to clone.
#[derive(Clone)]
pub struct Nearby {
    inner: Arc<Inner>,
}

impl Nearby {
    /// `links` are the Bluetooth connections, see [crate::ble].
    pub fn new(
        host: Arc<dyn Host>,
        identity: Arc<dyn Identity>,
        hotspot: Arc<dyn Hotspot>,
        mut links: mpsc::UnboundedReceiver<RawLink>,
    ) -> Self {
        let inner = Arc::new(Inner {
            host,
            identity,
            hotspot,
            shared: Mutex::default(),
            state: watch::Sender::new(State::default()),
            holding: tokio::sync::Mutex::new(None),
        });
        let weak = Arc::downgrade(&inner);
        tokio::spawn(async move {
            while let Some(raw) = links.recv().await {
                let Some(inner) = weak.upgrade() else { break };
                tokio::spawn(inner.serve(raw));
            }
        });
        Self { inner }
    }

    /// Changes whenever a device appears or goes, or the connection changes.
    pub fn state(&self) -> watch::Receiver<State> {
        self.inner.state.subscribe()
    }

    /// Returns an address files can be sent to, connecting to the device first if needed.
    pub async fn connect(&self, fingerprint: &str) -> Result<String, Error> {
        self.inner.clone().connect(fingerprint).await
    }

    /// Ends the connection and removes or leaves the hotspot made for it.
    pub async fn disconnect(&self) {
        self.inner.disconnect(true).await;
    }

    /// Creates a hotspot other devices can join by hand, with its name and password.
    /// It stays until [Nearby::stop_hosting].
    pub async fn host(&self) -> Result<Hosted, Error> {
        self.inner.host_manually().await
    }

    /// Removes the hotspot of [Nearby::host]. Call this before quitting.
    pub async fn stop_hosting(&self) {
        self.inner.stop_hosting().await;
    }
}

impl Inner {
    fn lock<T>(&self, change: impl FnOnce(&mut Shared) -> T) -> T {
        let mut shared = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        let result = change(&mut shared);
        self.state.send_if_modified(|state| {
            let changed = *state != shared.state;
            if changed {
                state.clone_from(&shared.state);
            }
            changed
        });
        result
    }

    /// Handles one link until it is gone.
    async fn serve(self: Arc<Self>, raw: RawLink) {
        let Some(SealedLink {
            fingerprint,
            sender,
            mut receiver,
        }) = link::establish(raw, self.identity.clone()).await
        else {
            tracing::debug!("A Bluetooth link did not come up");
            return;
        };
        if fingerprint == self.host.info().await.fingerprint {
            return;
        }
        let sender = Arc::new(sender);
        let id = self.lock(|shared| {
            shared.next_id += 1;
            shared.next_id
        });
        let mut registered = false;
        self.introduce(&sender).await;

        let mut awaiting_heartbeat = false;
        loop {
            let wait = if awaiting_heartbeat {
                HEARTBEAT_TIMEOUT
            } else {
                HEARTBEAT_INTERVAL
            };
            let bytes = match tokio::time::timeout(wait, receiver.receive()).await {
                Ok(Some(bytes)) => {
                    awaiting_heartbeat = false;
                    if !registered {
                        registered = true;
                        self.lock(|shared| {
                            shared
                                .links
                                .entry(fingerprint.clone())
                                .or_default()
                                .push((id, sender.clone()));
                        });
                    }
                    bytes
                }
                Ok(None) => break,
                Err(_) => {
                    let busy = self.lock(|shared| {
                        shared
                            .state
                            .connection
                            .as_ref()
                            .is_some_and(|c| c.phase != Phase::Connected)
                    });
                    if busy {
                        awaiting_heartbeat = false;
                        continue;
                    }
                    if awaiting_heartbeat {
                        tracing::debug!("Bluetooth peer {fingerprint} timed out");
                        break;
                    }
                    let sent = tokio::time::timeout(
                        HEARTBEAT_TIMEOUT,
                        send_on(&sender, &Message::Refresh),
                    )
                    .await;
                    if sent != Ok(true) {
                        break;
                    }
                    awaiting_heartbeat = true;
                    continue;
                }
            };
            let Ok(message) = serde_json::from_slice::<Message>(&bytes) else {
                continue;
            };
            match message {
                Message::Hello(mut info) => {
                    // Only the proven identity counts.
                    info.fingerprint.clone_from(&fingerprint);
                    self.lock(|shared| {
                        shared.state.peers.insert(fingerprint.clone(), info.clone());
                    });
                    self.complete(&fingerprint, Message::Hello(info));
                }
                message => {
                    let inner = self.clone();
                    let fingerprint = fingerprint.clone();
                    let sender = sender.clone();
                    // The next message must not wait, the user may be asked.
                    tokio::spawn(async move { inner.handle(&fingerprint, &sender, message).await });
                }
            }
        }

        if !registered {
            return;
        }
        let gone = self.lock(|shared| {
            let links = shared.links.get_mut(&fingerprint)?;
            links.retain(|(other, _)| *other != id);
            if !links.is_empty() {
                return None;
            }
            shared.links.remove(&fingerprint);
            shared.state.peers.remove(&fingerprint);
            // A transfer over an established hotspot does not need Bluetooth.
            let connection = shared.state.connection.as_ref()?;
            (connection.fingerprint == fingerprint && connection.phase != Phase::Connected)
                .then_some(connection.id)
        });
        if let Some(conn_id) = gone {
            self.disconnect_if(conn_id, false).await;
        }
    }

    async fn introduce(&self, sender: &link::Sender) {
        send_on(sender, &Message::Hello(self.host.info().await)).await;
    }

    async fn handle(self: Arc<Self>, fingerprint: &str, sender: &link::Sender, message: Message) {
        // Only a connection the user agreed to (while connecting) may change the network of this device.
        let connecting_id = self.lock(|shared| {
            shared.state.connection.as_ref().and_then(|c| {
                (c.incoming && c.fingerprint == fingerprint && c.phase == Phase::Connecting)
                    .then_some(c.id)
            })
        });
        match message {
            Message::Refresh => self.introduce(sender).await,
            Message::Connect => self.on_request(fingerprint).await,
            Message::Host if connecting_id.is_some() => {
                let conn_id = connecting_id.unwrap();
                let port = self.host.info().await.port;
                let answer = match self.start_hotspot(conn_id, port).await {
                    Ok((hosted, ips)) => {
                        self.set_phase(conn_id, Phase::Connected);
                        Message::Hosting {
                            ssid: hosted.credentials.ssid,
                            password: hosted.credentials.password,
                            ips,
                            firewall_blocked: hosted.firewall_command.is_some(),
                        }
                    }
                    Err(e) => failed(e),
                };
                let _ = self.send(fingerprint, &answer).await;
            }
            Message::Join { ssid, password } if connecting_id.is_some() => {
                let conn_id = connecting_id.unwrap();
                let credentials = Credentials { ssid, password };
                let answer = match credentials.validate() {
                    Ok(()) => match self.join_hotspot(conn_id, &credentials).await {
                        Ok(ips) => {
                            self.set_phase(conn_id, Phase::Connected);
                            Message::Joined { ips }
                        }
                        Err(e) => failed(e),
                    },
                    Err(e) => failed(e),
                };
                let _ = self.send(fingerprint, &answer).await;
            }
            Message::Bye => {
                let ours = self.lock(|shared| {
                    shared
                        .state
                        .connection
                        .as_ref()
                        .and_then(|c| (c.fingerprint == fingerprint).then_some(c.id))
                });
                if let Some(conn_id) = ours {
                    self.disconnect_if(conn_id, false).await;
                }
            }
            message => self.complete(fingerprint, message),
        }
    }

    async fn on_request(self: Arc<Self>, fingerprint: &str) {
        let request = self.lock(|shared| {
            let peer = shared.state.peers.get(fingerprint)?.clone();
            if shared.state.connection.is_some() || shared.manual_hosting {
                return Some(Err(()));
            }
            shared.next_id += 1;
            shared.state.connection = Some(Connection {
                fingerprint: fingerprint.to_owned(),
                alias: peer.alias.clone(),
                phase: Phase::Requesting,
                incoming: true,
                id: shared.next_id,
            });
            Some(Ok((peer, shared.next_id)))
        });
        let (peer, id) = match request {
            None => return,
            Some(Err(())) => {
                let _ = self.send(fingerprint, &Message::Busy).await;
                return;
            }
            Some(Ok(request)) => request,
        };

        let accepted = self.host.confirm(&peer).await;
        // `false` if it was withdrawn in the meantime.
        let current = self.lock(|shared| {
            let Some(connection) = shared.state.connection.as_mut().filter(|c| c.id == id) else {
                return false;
            };
            if accepted {
                connection.phase = Phase::Connecting;
            } else {
                shared.state.connection = None;
            }
            true
        });
        if !current {
            return;
        }
        if !accepted {
            let _ = self.send(fingerprint, &Message::Decline).await;
            return;
        }
        self.start_watching(id);
        let _ = self.send(fingerprint, &Message::Accept).await;
    }

    async fn connect(self: Arc<Self>, fingerprint: &str) -> Result<String, Error> {
        let current = self.lock(|shared| shared.state.connection.clone());
        if current
            .as_ref()
            .is_some_and(|c| c.fingerprint != fingerprint || c.phase != Phase::Connected)
        {
            return Err(ErrorKind::Busy.into());
        }
        self.peer(fingerprint)?;

        // Maybe there is a shared network already. The addresses may have changed since the introduction.
        let _ = self
            .request(
                fingerprint,
                Message::Refresh,
                Awaited::Hello,
                REFRESH_TIMEOUT,
            )
            .await;
        let peer = self.peer(fingerprint)?;
        if let Some(ip) = self.host.probe(&peer, &peer.ips).await {
            self.lock(|shared| shared.idle = 0);
            return Ok(ip);
        }

        if let Some(prev) = current {
            // The connection does not work anymore.
            self.disconnect_if(prev.id, true).await;
        }

        if self.lock(|shared| shared.manual_hosting) {
            return Err(ErrorKind::Busy.into());
        }

        let info = self.host.info().await;
        let can_host = self.hotspot.can_host();
        if !can_host && !peer.can_host {
            return Err(ErrorKind::NoHost.into());
        }

        let id = self.lock(|shared| {
            if shared.state.connection.is_some() || shared.manual_hosting {
                return None;
            }
            shared.next_id += 1;
            shared.state.connection = Some(Connection {
                fingerprint: fingerprint.to_owned(),
                alias: peer.alias.clone(),
                phase: Phase::Requesting,
                incoming: false,
                id: shared.next_id,
            });
            Some(shared.next_id)
        });
        let id = id.ok_or(ErrorKind::Busy)?;

        let result = self.clone().establish(id, &info, &peer, can_host).await;
        if result.is_err() {
            self.disconnect_if(id, true).await;
        }
        result
    }

    async fn establish(
        self: Arc<Self>,
        id: u64,
        info: &NearbyInfo,
        peer: &NearbyInfo,
        can_host: bool,
    ) -> Result<String, Error> {
        let fingerprint = &peer.fingerprint;
        let answer = self
            .request(
                fingerprint,
                Message::Connect,
                Awaited::Consent,
                ACCEPT_TIMEOUT,
            )
            .await
            .map_err(|e| match e.kind {
                // No answer of the user.
                ErrorKind::Unreachable => Error::new(ErrorKind::Declined),
                _ => e,
            })?;
        match answer {
            Message::Accept => {}
            Message::Busy => return Err(ErrorKind::Busy.into()),
            _ => return Err(ErrorKind::Declined.into()),
        }
        self.set_phase(id, Phase::Connecting);

        // Which side tries to create the hotspot, best first.
        // Prefer a device that can host without dropping its Wi-Fi, then computers.
        let mut order = Vec::new();
        if can_host {
            order.push((true, self.hotspot.can_host_concurrently(), is_computer(info)));
        }
        if peer.can_host {
            order.push((false, peer.concurrent_host, is_computer(peer)));
        }
        order.sort_by_key(|&(_, concurrent, computer)| (!concurrent, !computer));

        let mut failure = Error::new(ErrorKind::NoHost);
        for (self_hosts, _, _) in order {
            if !self.is_current(id) {
                return Err(ErrorKind::Lost.into());
            }
            let result = if self_hosts {
                self.connect_as_host(id, peer, info.port).await
            } else {
                self.connect_as_guest(id, peer).await
            };
            match result {
                Ok(ip) => {
                    self.set_phase(id, Phase::Connected);
                    self.start_watching(id);
                    return Ok(ip);
                }
                Err(e) => {
                    tracing::warn!("Connecting failed, this device hosting: {self_hosts}: {e}");
                    failure = e;
                    self.release_hotspot().await;
                }
            }
        }
        Err(failure)
    }

    async fn connect_as_host(
        &self,
        id: u64,
        peer: &NearbyInfo,
        port: u16,
    ) -> Result<String, Error> {
        let (hosted, _) = self.start_hotspot(id, port).await?;
        let join = Message::Join {
            ssid: hosted.credentials.ssid,
            password: hosted.credentials.password,
        };
        let answer = self
            .request(&peer.fingerprint, join, Awaited::Joined, JOIN_TIMEOUT)
            .await?;
        match answer {
            Message::Joined { ips } => self.probe_repeatedly(id, peer, &ips).await,
            Message::Failed { error, detail } => Err(Error {
                kind: error,
                detail,
            }),
            _ => Err(ErrorKind::Hotspot.into()),
        }
    }

    async fn connect_as_guest(&self, id: u64, peer: &NearbyInfo) -> Result<String, Error> {
        let answer = self
            .request(
                &peer.fingerprint,
                Message::Host,
                Awaited::Hosting,
                HOST_TIMEOUT,
            )
            .await?;
        match answer {
            Message::Hosting {
                ssid,
                password,
                ips,
                firewall_blocked,
            } => {
                let credentials = Credentials { ssid, password };
                credentials.validate()?;
                self.join_hotspot(id, &credentials).await?;
                self.probe_repeatedly(id, peer, &ips)
                    .await
                    .map_err(|e| {
                        if firewall_blocked {
                            Error::with(
                                e.kind,
                                "The other device's firewall may be blocking the connection",
                            )
                        } else {
                            e
                        }
                    })
            }
            Message::Failed { error, detail } => Err(Error {
                kind: error,
                detail,
            }),
            _ => Err(ErrorKind::Hotspot.into()),
        }
    }

    async fn host_manually(&self) -> Result<Hosted, Error> {
        let port = self.host.info().await.port;
        let mut holding = self.holding.lock().await;
        if holding.is_some() || self.lock(|shared| shared.state.connection.is_some()) {
            return Err(ErrorKind::Busy.into());
        }
        let hosted = self.hotspot.start(port).await?;
        *holding = Some(Holding::Manual);
        self.lock(|shared| shared.manual_hosting = true);
        drop(holding);
        self.host.network_changed().await;
        Ok(hosted)
    }

    async fn stop_hosting(&self) {
        let mut holding = self.holding.lock().await;
        if !matches!(*holding, Some(Holding::Manual)) {
            return;
        }
        *holding = None;
        self.lock(|shared| shared.manual_hosting = false);
        self.hotspot.stop().await;
        drop(holding);
        self.host.network_changed().await;
    }

    /// Returns the hotspot and the addresses of this device on it.
    async fn start_hotspot(&self, id: u64, port: u16) -> Result<(Hosted, Vec<String>), Error> {
        if !self.is_current(id) {
            return Err(ErrorKind::Lost.into());
        }
        // Left over from a failed attempt the other way around.
        self.release_hotspot().await;
        let previous = self.host.local_ips().await;
        let mut holding = self.holding.lock().await;
        if !self.is_current(id) {
            return Err(ErrorKind::Lost.into());
        }
        if holding.is_some() {
            return Err(ErrorKind::Busy.into());
        }
        let hosted = self.hotspot.start(port).await?;
        if !self.is_current(id) {
            self.hotspot.stop().await;
            drop(holding);
            self.host.network_changed().await;
            return Err(ErrorKind::Lost.into());
        }
        *holding = Some(Holding::Hosted);
        drop(holding);
        Ok((hosted, self.new_ips(&previous).await))
    }

    /// Returns the addresses of this device on the joined network.
    async fn join_hotspot(&self, id: u64, credentials: &Credentials) -> Result<Vec<String>, Error> {
        credentials.validate()?;
        if !self.is_current(id) {
            return Err(ErrorKind::Lost.into());
        }
        self.release_hotspot().await;
        let previous = self.host.local_ips().await;
        let mut holding = self.holding.lock().await;
        if !self.is_current(id) {
            return Err(ErrorKind::Lost.into());
        }
        if holding.is_some() {
            return Err(ErrorKind::Busy.into());
        }
        self.hotspot.join(credentials).await?;
        if !self.is_current(id) {
            self.hotspot.leave().await;
            drop(holding);
            self.host.network_changed().await;
            return Err(ErrorKind::Lost.into());
        }
        *holding = Some(Holding::Joined);
        drop(holding);
        Ok(self.new_ips(&previous).await)
    }

    async fn release_hotspot(&self) {
        let mut holding = self.holding.lock().await;
        match holding.take() {
            Some(Holding::Hosted) => self.hotspot.stop().await,
            Some(Holding::Joined) => self.hotspot.leave().await,
            manual @ Some(Holding::Manual) => {
                *holding = manual;
                return;
            }
            None => return,
        }
        drop(holding);
        self.host.network_changed().await;
    }

    /// Getting an address takes a moment.
    async fn new_ips(&self, previous: &[String]) -> Vec<String> {
        let mut ips = Vec::new();
        for _ in 0..10 {
            ips = self.host.local_ips().await;
            let added: Vec<_> = ips
                .iter()
                .filter(|ip| !previous.contains(ip))
                .cloned()
                .collect();
            if !added.is_empty() {
                return added;
            }
            tokio::time::sleep(RETRY).await;
        }
        ips
    }

    async fn probe_repeatedly(
        &self,
        id: u64,
        peer: &NearbyInfo,
        ips: &[String],
    ) -> Result<String, Error> {
        for _ in 0..15 {
            if !self.is_current(id) {
                break;
            }
            if let Some(ip) = self.host.probe(peer, ips).await {
                return Ok(ip);
            }
            tokio::time::sleep(RETRY).await;
        }
        Err(ErrorKind::Unreachable.into())
    }

    async fn disconnect(&self, notify: bool) {
        let connection = self.lock(|shared| {
            let connection = shared.state.connection.take()?;
            // Dropping it fails the pending request.
            shared.awaiting.clear();
            Some(connection)
        });
        let Some(connection) = connection else { return };
        if notify {
            let _ = self.send(&connection.fingerprint, &Message::Bye).await;
        }
        self.release_hotspot().await;
    }

    async fn disconnect_if(&self, id: u64, notify: bool) {
        let connection = self.lock(|shared| {
            if shared.state.connection.as_ref().is_some_and(|c| c.id == id) {
                let connection = shared.state.connection.take();
                shared.awaiting.clear();
                connection
            } else {
                None
            }
        });
        let Some(connection) = connection else { return };
        if notify {
            let _ = self.send(&connection.fingerprint, &Message::Bye).await;
        }
        self.release_hotspot().await;
    }

    /// Ends the connection once nothing is being transferred anymore.
    fn start_watching(self: &Arc<Self>, id: u64) {
        self.lock(|shared| {
            shared.idle = 0;
            shared.transferred = false;
        });
        let weak = Arc::downgrade(self);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(WATCH_INTERVAL);
            interval.tick().await;
            loop {
                interval.tick().await;
                let Some(inner) = weak.upgrade() else { break };
                let connection = inner.lock(|shared| shared.state.connection.clone());
                let Some(connection) = connection.filter(|c| c.id == id) else {
                    break;
                };
                let active = inner.host.transfer_active(&connection.fingerprint).await;
                let done = inner.lock(|shared| {
                    if active {
                        shared.transferred = true;
                        shared.idle = 0;
                        return false;
                    }
                    shared.idle += 1;
                    // The device which asked ends it. The other one only gives up if that does not arrive.
                    let limit = match (connection.incoming, shared.transferred) {
                        (false, _) => 5,
                        (true, true) => 30,
                        (true, false) => 90,
                    };
                    shared.idle >= limit
                });
                if done {
                    inner.disconnect_if(id, true).await;
                    break;
                }
            }
        });
    }

    fn peer(&self, fingerprint: &str) -> Result<NearbyInfo, Error> {
        self.lock(|shared| shared.state.peers.get(fingerprint).cloned())
            .ok_or_else(|| ErrorKind::Lost.into())
    }

    fn is_current(&self, id: u64) -> bool {
        self.lock(|shared| shared.state.connection.as_ref().is_some_and(|c| c.id == id))
    }

    fn set_phase(&self, id: u64, phase: Phase) {
        self.lock(|shared| {
            if let Some(connection) = shared.state.connection.as_mut().filter(|c| c.id == id) {
                connection.phase = phase;
            }
        });
    }

    async fn send(&self, fingerprint: &str, message: &Message) -> Result<(), Error> {
        let sender = self.lock(|shared| {
            shared
                .links
                .get(fingerprint)
                .and_then(|links| links.last())
                .map(|(_, sender)| sender.clone())
        });
        match sender {
            Some(sender) if send_on(&sender, message).await => Ok(()),
            _ => Err(ErrorKind::Lost.into()),
        }
    }

    /// Fails with [ErrorKind::Unreachable] if there is no answer in time.
    async fn request(
        &self,
        fingerprint: &str,
        message: Message,
        kind: Awaited,
        timeout: Duration,
    ) -> Result<Message, Error> {
        struct AwaitingGuard<'a> {
            inner: &'a Inner,
            key: (String, Awaited),
        }
        impl Drop for AwaitingGuard<'_> {
            fn drop(&mut self) {
                self.inner.lock(|shared| {
                    shared.awaiting.remove(&self.key);
                });
            }
        }

        let key = (fingerprint.to_owned(), kind);
        let (answer, answered) = oneshot::channel();
        let inserted = self.lock(|shared| {
            if shared.awaiting.contains_key(&key) {
                false
            } else {
                shared.awaiting.insert(key.clone(), answer);
                true
            }
        });
        if !inserted {
            return Err(ErrorKind::Busy.into());
        }
        let _guard = AwaitingGuard { inner: self, key };
        self.send(fingerprint, &message).await?;
        match tokio::time::timeout(timeout, answered).await {
            Ok(answer) => answer.map_err(|_| ErrorKind::Lost.into()),
            Err(_) => Err(ErrorKind::Unreachable.into()),
        }
    }

    fn complete(&self, fingerprint: &str, message: Message) {
        let awaiting = self.lock(|shared| {
            let found = shared
                .awaiting
                .keys()
                .find(|(fp, kind)| fp == fingerprint && kind.matches(&message))
                .cloned()?;
            shared.awaiting.remove(&found)
        });
        if let Some(awaiting) = awaiting {
            let _ = awaiting.send(message);
        }
    }
}

async fn send_on(sender: &link::Sender, message: &Message) -> bool {
    match serde_json::to_vec(message) {
        Ok(bytes) => sender.send(&bytes).await.is_some(),
        Err(_) => false,
    }
}

fn failed(error: Error) -> Message {
    Message::Failed {
        error: error.kind,
        detail: error.detail,
    }
}

fn is_computer(info: &NearbyInfo) -> bool {
    info.device_type != "mobile"
}
