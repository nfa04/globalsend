//! The running side of "My devices": presence, sending and receiving.

use super::keys::{NonceCache, derive, open, seal};
use super::socket::RoomSocket;
use super::{IceServer, Peer};
use crate::crypto::token::generate_key;
use crate::http::server::common::save::{FileTimestamps, write_file_from_receiver};
use crate::model::transfer::{FileContent, FileDto};
use crate::util::base64;
use crate::webrtc::rooms::{RoomClientMessage, RoomServerMessage};
use crate::webrtc::webrtc::{RTCFile, RTCSendFileResponse, RTCStatus, accept_offer, send_offer};
use bytes::Bytes;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::{CancellationToken, DropGuard};
use uuid::Uuid;

/// How long an online device may take to answer an offer.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(60);

/// Progress is reported once this many further bytes are transferred.
const PROGRESS_STEP: u64 = 256 * 1024;

const MAX_RECONNECT_DELAY: Duration = Duration::from_secs(30);

const MAX_INCOMING_SESSIONS_PER_PEER: usize = 4;

const NONCE_CACHE_CAPACITY: usize = 512;

pub struct NodeConfig {
    /// Base URL of the rendezvous server.
    pub server: String,

    /// The ID of this device, as known by the coupled devices.
    pub id: String,

    pub ice_servers: Vec<IceServer>,

    pub peers: Vec<Peer>,

    /// For a short-lived process which only sends: it does not show up as
    /// online and ignores offers, so another process of this device which is
    /// running stays the one the coupled devices see and send to.
    pub send_only: bool,
}

/// Where the application wants an incoming file.
#[derive(Debug)]
pub enum SaveTarget {
    Path(PathBuf),

    /// An open file descriptor whose ownership is transferred (Android only).
    #[cfg(target_os = "android")]
    Fd(std::os::fd::RawFd),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SessionResult {
    /// All accepted files were transferred or reported their own error.
    Finished,
    Declined,
    Cancelled,
    Failed(String),
}

#[derive(Debug)]
pub enum NodeEvent {
    ServerConnected,
    ServerDisconnected {
        error: String,
    },
    Online {
        peer_id: String,
    },
    Offline {
        peer_id: String,
    },

    /// A coupled device wants to send files. Answer with the accepted file IDs,
    /// or `None` to decline.
    Incoming {
        session_id: String,
        peer_id: String,
        files: Vec<FileDto>,
        decision: oneshot::Sender<Option<Vec<String>>>,
    },

    /// The first byte of an accepted file is about to arrive.
    FileIncoming {
        session_id: String,
        file_id: String,
        target: oneshot::Sender<Result<SaveTarget, String>>,
    },

    /// An accepted file of an outgoing session is about to be sent.
    FileRequested {
        session_id: String,
        file_id: String,
        content: oneshot::Sender<Result<FileContent, String>>,
    },

    /// The other device accepted these files of an outgoing session.
    Accepted {
        session_id: String,
        file_ids: Vec<String>,
    },

    Progress {
        session_id: String,
        file_id: String,
        bytes: u64,
    },

    FileDone {
        session_id: String,
        file_id: String,
        error: Option<String>,
    },

    SessionEnded {
        session_id: String,
        result: SessionResult,
    },
}

enum Command {
    SetPeers(Vec<Peer>),
    Send {
        session_id: String,
        peer_id: String,
        files: Vec<FileDto>,
    },
    Cancel {
        session_id: String,
    },
}

/// A handle to a running node. Dropping it stops the node and its transfers.
pub struct Node {
    commands: mpsc::UnboundedSender<Command>,
    _stop: DropGuard,
}

impl Node {
    pub fn start(config: NodeConfig) -> (Node, mpsc::UnboundedReceiver<NodeEvent>) {
        let (commands, command_rx) = mpsc::unbounded_channel();
        let (events, event_rx) = mpsc::unbounded_channel();
        let (internal, internal_rx) = mpsc::unbounded_channel();
        let stop = CancellationToken::new();

        let actor = Actor {
            server: config.server,
            id: config.id,
            send_only: config.send_only,
            ice_servers: config.ice_servers,
            peers: build_peers(config.peers),
            online: HashMap::new(),
            sessions: HashMap::new(),
            seen: NonceCache::new(NONCE_CACHE_CAPACITY),
            events,
            internal,
            stop: stop.clone(),
        };
        let cancelled = stop.clone();
        tokio::spawn(async move {
            tokio::select! {
                _ = actor.run(command_rx, internal_rx) => {}
                _ = cancelled.cancelled() => {}
            }
        });

        (
            Node {
                commands,
                _stop: stop.drop_guard(),
            },
            event_rx,
        )
    }

    pub fn set_peers(&self, peers: Vec<Peer>) {
        let _ = self.commands.send(Command::SetPeers(peers));
    }

    /// Starts sending `files` as the session `session_id`, a new ID chosen by
    /// the caller. Their content is asked for with [NodeEvent::FileRequested].
    pub fn send(&self, session_id: &str, peer_id: &str, files: Vec<FileDto>) {
        let _ = self.commands.send(Command::Send {
            session_id: session_id.to_owned(),
            peer_id: peer_id.to_owned(),
            files,
        });
    }

    pub fn cancel(&self, session_id: &str) {
        let _ = self.commands.send(Command::Cancel {
            session_id: session_id.to_owned(),
        });
    }
}

/// What coupled devices say to each other, sealed with their key.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
enum Signal {
    Hello,
    Offer { session: String, sdp: String },
    Answer { session: String, sdp: String },
    Cancel { session: String },
}

enum Internal {
    Signal { peer_id: String, signal: Signal },
    Ended { session_id: String },
}

struct Session {
    peer_id: String,
    cancel: CancellationToken,
    /// Set while an outgoing session waits for the answer.
    answer: Option<oneshot::Sender<String>>,
}

#[derive(Clone)]
struct ValidPeer {
    peer: Peer,
    key: [u8; 32],
    room: String,
}

fn decode_key(peer: &Peer) -> Option<[u8; 32]> {
    let bytes = base64::decode(&peer.key).ok()?;
    bytes.try_into().ok()
}

fn build_peers(peers: Vec<Peer>) -> HashMap<String, ValidPeer> {
    let mut map = HashMap::new();
    for peer in peers {
        match decode_key(&peer) {
            Some(key) => {
                let room = derive(&key, &["room"]);
                map.insert(peer.id.clone(), ValidPeer { peer, key, room });
            }
            None => {
                tracing::warn!(
                    "Ignoring coupled device {} ({}) with invalid key",
                    peer.id,
                    peer.name
                );
            }
        }
    }
    map
}

struct Actor {
    server: String,
    id: String,
    send_only: bool,
    ice_servers: Vec<IceServer>,
    peers: HashMap<String, ValidPeer>,
    /// Peer ID -> active server connection IDs of that peer.
    online: HashMap<String, HashSet<Uuid>>,
    sessions: HashMap<String, Session>,
    seen: NonceCache,
    events: mpsc::UnboundedSender<NodeEvent>,
    internal: mpsc::UnboundedSender<Internal>,
    stop: CancellationToken,
}

impl Actor {
    async fn run(
        mut self,
        mut commands: mpsc::UnboundedReceiver<Command>,
        mut internal: mpsc::UnboundedReceiver<Internal>,
    ) {
        let mut socket: Option<RoomSocket> = None;
        let mut delay = Duration::from_secs(1);
        let mut connected_at: Option<tokio::time::Instant> = None;
        let mut connect = Box::pin(connect_after(self.server.clone(), Duration::ZERO));

        loop {
            tokio::select! {
                result = &mut connect, if socket.is_none() => match result {
                    Ok(connected) => {
                        connected_at = Some(tokio::time::Instant::now());
                        for peer in self.peers.values() {
                            connected.send(RoomClientMessage::Join {
                                room: peer.room.clone(),
                            });
                        }
                        socket = Some(connected);
                        self.emit(NodeEvent::ServerConnected);
                    }
                    Err(e) => {
                        self.emit(NodeEvent::ServerDisconnected { error: format!("{e:#}") });
                        connect = Box::pin(connect_after(self.server.clone(), delay));
                        delay = (delay * 2).min(MAX_RECONNECT_DELAY);
                    }
                },
                message = receive(&mut socket) => match message {
                    Some(message) => self.on_server_message(message, socket.as_ref()),
                    None => {
                        socket = None;
                        if connected_at
                            .take()
                            .is_some_and(|t| t.elapsed() >= Duration::from_secs(10))
                        {
                            delay = Duration::from_secs(1);
                        } else {
                            delay = (delay * 2).min(MAX_RECONNECT_DELAY);
                        }
                        for peer_id in std::mem::take(&mut self.online).into_keys() {
                            self.emit(NodeEvent::Offline { peer_id });
                        }
                        self.emit(NodeEvent::ServerDisconnected { error: "Connection lost".to_owned() });
                        connect = Box::pin(connect_after(self.server.clone(), delay));
                    }
                },
                command = commands.recv() => match command {
                    Some(command) => self.on_command(command, socket.as_ref()),
                    None => return,
                },
                Some(message) = internal.recv() => match message {
                    Internal::Signal { peer_id, signal } => self.signal(&peer_id, &signal, socket.as_ref()),
                    Internal::Ended { session_id } => {
                        self.sessions.remove(&session_id);
                    }
                },
            }
        }
    }

    fn emit(&self, event: NodeEvent) {
        let _ = self.events.send(event);
    }

    fn signal(&self, peer_id: &str, signal: &Signal, socket: Option<&RoomSocket>) {
        if let (Some(socket), Some(peer)) = (socket, self.peers.get(peer_id)) {
            socket.send(RoomClientMessage::Send {
                room: peer.room.clone(),
                data: seal(&peer.key, &peer.room, &self.id, &peer.peer.id, signal),
            });
        }
    }

    fn set_offline(&mut self, peer_id: &str) {
        if self.online.remove(peer_id).is_some() {
            self.emit(NodeEvent::Offline {
                peer_id: peer_id.to_owned(),
            });
        }
    }

    fn on_server_message(&mut self, message: RoomServerMessage, socket: Option<&RoomSocket>) {
        match message {
            RoomServerMessage::PeerJoined { room, .. } => {
                let peer = self.peers.values().find(|p| p.room == room);
                if let Some(peer) = peer.filter(|_| !self.send_only) {
                    let peer_id = peer.peer.id.clone();
                    self.signal(&peer_id, &Signal::Hello, socket);
                }
            }
            RoomServerMessage::PeerLeft { room, peer: conn } => {
                let peer_id = self
                    .peers
                    .values()
                    .find(|p| p.room == room)
                    .map(|p| p.peer.id.clone());
                if let Some(peer_id) = peer_id {
                    if let Some(conns) = self.online.get_mut(&peer_id) {
                        conns.remove(&conn);
                        if conns.is_empty() {
                            self.set_offline(&peer_id);
                        }
                    }
                }
            }
            RoomServerMessage::Message { room, from, data } => {
                let Some(peer) = self.peers.values().find(|p| p.room == room).cloned() else {
                    return;
                };
                match open::<Signal>(&peer.key, &peer.room, &self.id, &data, &mut self.seen) {
                    Some((sender, signal)) if sender == peer.peer.id => {
                        self.on_signal(peer.peer.id, from, signal)
                    }
                    _ => tracing::warn!("Dropped a message that failed authentication"),
                }
            }
            RoomServerMessage::Error { code } => {
                tracing::warn!("The server reported an error: {code}");
            }
        }
    }

    fn on_signal(&mut self, peer_id: String, conn: Uuid, signal: Signal) {
        match signal {
            Signal::Hello => {
                let conns = self.online.entry(peer_id.clone()).or_default();
                let was_offline = conns.is_empty();
                conns.insert(conn);
                if was_offline {
                    self.emit(NodeEvent::Online { peer_id });
                }
            }
            Signal::Offer { session, sdp } => {
                let active_incoming = self
                    .sessions
                    .values()
                    .filter(|s| s.peer_id == peer_id && s.answer.is_none())
                    .count();
                if !self.send_only
                    && !self.sessions.contains_key(&session)
                    && active_incoming < MAX_INCOMING_SESSIONS_PER_PEER
                {
                    self.receive(peer_id, session, sdp);
                }
            }
            Signal::Answer { session, sdp } => {
                let answer = self
                    .sessions
                    .get_mut(&session)
                    .filter(|s| s.peer_id == peer_id)
                    .and_then(|s| s.answer.take());
                if let Some(answer) = answer {
                    let _ = answer.send(sdp);
                }
            }
            Signal::Cancel { session } => {
                if let Some(s) = self.sessions.get(&session) {
                    if s.peer_id == peer_id {
                        s.cancel.cancel();
                    }
                }
            }
        }
    }

    fn on_command(&mut self, command: Command, socket: Option<&RoomSocket>) {
        match command {
            Command::SetPeers(peers) => {
                let peers = build_peers(peers);
                let removed: Vec<ValidPeer> = self
                    .peers
                    .values()
                    .filter(|p| peers.get(&p.peer.id).map(|n| &n.key) != Some(&p.key))
                    .cloned()
                    .collect();
                for peer in removed {
                    if let Some(socket) = socket {
                        socket.send(RoomClientMessage::Leave { room: peer.room });
                    }
                    self.set_offline(&peer.peer.id);
                    for session in self.sessions.values() {
                        if session.peer_id == peer.peer.id {
                            session.cancel.cancel();
                        }
                    }
                }
                for peer in peers.values() {
                    let known = self.peers.get(&peer.peer.id).map(|p| &p.key) == Some(&peer.key);
                    if let (false, Some(socket)) = (known, socket) {
                        socket.send(RoomClientMessage::Join {
                            room: peer.room.clone(),
                        });
                    }
                }
                self.peers = peers;
            }
            Command::Send {
                session_id,
                peer_id,
                files,
            } => {
                if !self.online.contains_key(&peer_id) {
                    self.emit(NodeEvent::SessionEnded {
                        session_id,
                        result: SessionResult::Failed("The device is offline".to_owned()),
                    });
                    return;
                }
                self.send(peer_id, session_id, files);
            }
            Command::Cancel { session_id } => {
                if let Some(session) = self.sessions.get(&session_id) {
                    session.cancel.cancel();
                    let signal = Signal::Cancel {
                        session: session_id.clone(),
                    };
                    self.signal(&session.peer_id, &signal, socket);
                }
            }
        }
    }

    fn session(&self, peer_id: String, session_id: String) -> SessionContext {
        SessionContext {
            peer_id,
            session_id,
            ice_servers: self.ice_servers.clone(),
            events: self.events.clone(),
            internal: self.internal.clone(),
            cancel: self.stop.child_token(),
        }
    }

    fn send(&mut self, peer_id: String, session_id: String, files: Vec<FileDto>) {
        if self.sessions.contains_key(&session_id) {
            self.emit(NodeEvent::SessionEnded {
                session_id,
                result: SessionResult::Failed("Duplicate session ID".to_owned()),
            });
            return;
        }
        let context = self.session(peer_id.clone(), session_id.clone());
        let (answer_tx, answer_rx) = oneshot::channel();
        self.sessions.insert(
            session_id,
            Session {
                peer_id,
                cancel: context.cancel.clone(),
                answer: Some(answer_tx),
            },
        );
        tokio::spawn(run_send(context, files, answer_rx));
    }

    fn receive(&mut self, peer_id: String, session_id: String, offer: String) {
        let context = self.session(peer_id.clone(), session_id.clone());
        self.sessions.insert(
            session_id,
            Session {
                peer_id,
                cancel: context.cancel.clone(),
                answer: None,
            },
        );
        tokio::spawn(run_receive(context, offer));
    }
}

async fn connect_after(server: String, delay: Duration) -> anyhow::Result<RoomSocket> {
    tokio::time::sleep(delay).await;
    RoomSocket::connect(&server).await
}

async fn receive(socket: &mut Option<RoomSocket>) -> Option<RoomServerMessage> {
    match socket {
        Some(socket) => socket.rx.recv().await,
        None => std::future::pending().await,
    }
}

#[derive(Clone)]
struct SessionContext {
    peer_id: String,
    session_id: String,
    ice_servers: Vec<IceServer>,
    events: mpsc::UnboundedSender<NodeEvent>,
    internal: mpsc::UnboundedSender<Internal>,
    cancel: CancellationToken,
}

impl SessionContext {
    fn emit(&self, event: NodeEvent) {
        let _ = self.events.send(event);
    }

    fn signal(&self, signal: Signal) {
        let _ = self.internal.send(Internal::Signal {
            peer_id: self.peer_id.clone(),
            signal,
        });
    }

    fn progress(&self, file_id: &str, bytes: u64) {
        self.emit(NodeEvent::Progress {
            session_id: self.session_id.clone(),
            file_id: file_id.to_owned(),
            bytes,
        });
    }

    fn file_done(&self, file_id: &str, error: Option<String>) {
        self.emit(NodeEvent::FileDone {
            session_id: self.session_id.clone(),
            file_id: file_id.to_owned(),
            error,
        });
    }

    /// Runs the protocol next to the code serving its channels, then reports
    /// how the session ended.
    async fn run<F: std::future::Future<Output = bool>>(
        &self,
        protocol: impl std::future::Future<Output = anyhow::Result<()>>,
        serve: impl FnOnce(CancellationToken) -> F,
    ) {
        let done = CancellationToken::new();
        let (result, declined) = tokio::join!(
            async {
                let result = protocol.await;
                done.cancel();
                result
            },
            serve(done.clone()),
        );

        let result = match result {
            _ if declined => SessionResult::Declined,
            _ if self.cancel.is_cancelled() => SessionResult::Cancelled,
            Ok(()) => SessionResult::Finished,
            Err(e) => SessionResult::Failed(e.to_string()),
        };
        let _ = self.internal.send(Internal::Ended {
            session_id: self.session_id.clone(),
        });
        self.emit(NodeEvent::SessionEnded {
            session_id: self.session_id.clone(),
            result,
        });
    }
}

async fn run_send(
    context: SessionContext,
    files: Vec<FileDto>,
    answer_rx: oneshot::Receiver<String>,
) {
    let (offer_tx, offer_rx) = oneshot::channel();
    let (answer_tx, protocol_answer_rx) = oneshot::channel();
    let (status_tx, mut status_rx) = mpsc::channel(8);
    let (selected_tx, selected_rx) = oneshot::channel();
    let (result_tx, mut result_rx) = mpsc::channel(16);
    let (pin_tx, _) = mpsc::channel(1);
    let (pair_tx, _) = oneshot::channel();
    let (sending_tx, sending_rx) = mpsc::channel(1);

    let protocol = send_offer(
        context.ice_servers.clone(),
        offer_tx,
        protocol_answer_rx,
        generate_key(),
        None,
        None,
        files.clone(),
        status_tx,
        selected_tx,
        result_tx,
        pin_tx,
        pair_tx,
        sending_rx,
        context.cancel.clone(),
    );

    let serve_context = context.clone();
    let serve = |done: CancellationToken| async move {
        let context = serve_context;
        let signaling = async {
            let sdp = tokio::select! {
                res = offer_rx => match res {
                    Ok(sdp) => sdp,
                    Err(_) => return,
                },
                _ = done.cancelled() => return,
            };
            context.signal(Signal::Offer {
                session: context.session_id.clone(),
                sdp,
            });
            // Dropping the sender fails the protocol.
            tokio::select! {
                res = tokio::time::timeout(ANSWER_TIMEOUT, answer_rx) => {
                    if let Ok(Ok(answer)) = res {
                        let _ = answer_tx.send(answer);
                    }
                }
                _ = done.cancelled() => {}
            }
        };

        let status = async {
            let mut declined = false;
            while let Some(status) = status_rx.recv().await {
                declined |= status == RTCStatus::Declined;
            }
            declined
        };

        let feed = async {
            let selected = tokio::select! {
                res = selected_rx => match res {
                    Ok(selected) => selected,
                    Err(_) => return,
                },
                _ = done.cancelled() => return,
            };
            context.emit(NodeEvent::Accepted {
                session_id: context.session_id.clone(),
                file_ids: selected.iter().cloned().collect(),
            });
            for file in files {
                if !selected.contains(&file.id) {
                    continue;
                }
                if !feed_file(&context, file.id, &sending_tx, &done).await {
                    return;
                }
            }
            drop(sending_tx);
        };

        let results = async {
            while let Some(response) = result_rx.recv().await {
                let response: RTCSendFileResponse = response;
                let error = (!response.success)
                    .then(|| response.error.unwrap_or_else(|| "Unknown error".to_owned()));
                context.file_done(&response.id, error);
            }
        };

        let (_, declined, _, _) = tokio::join!(signaling, status, feed, results);
        declined
    };

    context.run(protocol, serve).await;
}

/// Returns `false` when the protocol no longer takes files.
async fn feed_file(
    context: &SessionContext,
    file_id: String,
    sending_tx: &mpsc::Sender<RTCFile>,
    done: &CancellationToken,
) -> bool {
    let (content_tx, content_rx) = oneshot::channel();
    context.emit(NodeEvent::FileRequested {
        session_id: context.session_id.clone(),
        file_id: file_id.clone(),
        content: content_tx,
    });
    let content = tokio::select! {
        res = content_rx => match res {
            Ok(Ok(content)) => content,
            Ok(Err(e)) => {
                context.file_done(&file_id, Some(e));
                return true;
            }
            Err(_) => {
                context.file_done(&file_id, Some("No content".to_owned()));
                return true;
            }
        },
        _ = done.cancelled() => return false,
    };

    let (binary_tx, binary_rx) = mpsc::channel::<Bytes>(4);
    if sending_tx
        .send(RTCFile {
            file_id: file_id.clone(),
            binary_rx,
        })
        .await
        .is_err()
    {
        return false;
    }

    let mut stream = content.into_stream();
    let mut sent = 0u64;
    let mut reported = 0u64;
    while let Some(chunk) = stream.next().await {
        let chunk = match chunk {
            Ok(chunk) => chunk,
            // The receiver notices the missing bytes and reports the file as failed.
            Err(e) => {
                tracing::warn!("Could not read a file: {e}");
                break;
            }
        };
        sent += chunk.len() as u64;
        if binary_tx.send(chunk).await.is_err() {
            return false;
        }
        if sent - reported >= PROGRESS_STEP {
            reported = sent;
            context.progress(&file_id, sent);
        }
    }
    context.progress(&file_id, sent);
    true
}

async fn run_receive(context: SessionContext, offer: String) {
    let (answer_tx, answer_rx) = oneshot::channel();
    let (status_tx, mut status_rx) = mpsc::channel(8);
    let (files_tx, files_rx) = oneshot::channel::<Vec<FileDto>>();
    let (selected_tx, selected_rx) = oneshot::channel();
    let (pin_tx, _) = mpsc::channel(1);
    let (receiving_tx, mut receiving_rx) = mpsc::channel::<RTCFile>(1);
    let (result_tx, result_rx) = mpsc::channel(1);

    let protocol = accept_offer(
        context.ice_servers.clone(),
        offer,
        answer_tx,
        generate_key(),
        None,
        None,
        status_tx,
        files_tx,
        selected_rx,
        pin_tx,
        receiving_tx,
        result_rx,
        context.cancel.clone(),
    );

    let serve_context = context.clone();
    let serve = |done: CancellationToken| async move {
        let context = serve_context;
        let signaling = async {
            tokio::select! {
                res = answer_rx => {
                    if let Ok(sdp) = res {
                        context.signal(Signal::Answer {
                            session: context.session_id.clone(),
                            sdp,
                        });
                    }
                }
                _ = done.cancelled() => {}
            }
        };

        let status = async { while status_rx.recv().await.is_some() {} };

        let files = async {
            let files = tokio::select! {
                res = files_rx => match res {
                    Ok(files) => files,
                    Err(_) => return false,
                },
                _ = done.cancelled() => return false,
            };
            let (decision, decided) = oneshot::channel();
            context.emit(NodeEvent::Incoming {
                session_id: context.session_id.clone(),
                peer_id: context.peer_id.clone(),
                files: files.clone(),
                decision,
            });
            let selected = tokio::select! {
                res = decided => res.ok().flatten(),
                _ = done.cancelled() => return false,
            };
            let declined = selected.is_none();
            let _ = selected_tx.send(selected.map(|ids| ids.into_iter().collect()));

            while let Some(incoming) = receiving_rx.recv().await {
                let Some(file) = files.iter().find(|f| f.id == incoming.file_id) else {
                    continue;
                };
                let error = save_file(&context, file, incoming.binary_rx, &done)
                    .await
                    .err();
                context.file_done(&file.id, error.clone());
                let _ = result_tx
                    .send(RTCSendFileResponse {
                        id: file.id.clone(),
                        success: error.is_none(),
                        error,
                    })
                    .await;
            }
            declined
        };

        let (_, _, declined) = tokio::join!(signaling, status, files);
        declined
    };

    context.run(protocol, serve).await;
}

async fn save_file(
    context: &SessionContext,
    file: &FileDto,
    mut binary_rx: mpsc::Receiver<Bytes>,
    done: &CancellationToken,
) -> Result<(), String> {
    let (target_tx, target_rx) = oneshot::channel();
    context.emit(NodeEvent::FileIncoming {
        session_id: context.session_id.clone(),
        file_id: file.id.clone(),
        target: target_tx,
    });

    let target_res = tokio::select! {
        res = target_rx => Some(res),
        _ = done.cancelled() => None,
    };
    let result = match target_res {
        Some(Ok(Ok(target))) => write_to(context, file, target, &mut binary_rx).await,
        Some(Ok(Err(e))) => Err(e),
        Some(Err(_)) => Err("No destination".to_owned()),
        None => Err("Cancelled".to_owned()),
    };

    // The protocol needs the whole file to be consumed before it can go on.
    while binary_rx.recv().await.is_some() {}

    result
}

async fn write_to(
    context: &SessionContext,
    file: &FileDto,
    target: SaveTarget,
    binary_rx: &mut mpsc::Receiver<Bytes>,
) -> Result<(), String> {
    let timestamps = match &file.metadata {
        Some(metadata) => FileTimestamps {
            modified: metadata.modified_time(),
            accessed: metadata.accessed_time(),
        },
        None => FileTimestamps::default(),
    };

    let open = async move {
        match target {
            SaveTarget::Path(path) => tokio::fs::File::create(&path)
                .await
                .map_err(|e| format!("Failed to create {}: {e}", path.display())),
            #[cfg(target_os = "android")]
            SaveTarget::Fd(fd) => {
                use std::os::fd::FromRawFd;

                // SAFETY: the descriptor is owned by this transfer.
                let file = unsafe { std::fs::File::from_raw_fd(fd) };
                Ok(tokio::fs::File::from_std(file))
            }
        }
    };

    let (progress_tx, mut progress_rx) = mpsc::channel(8);
    let write = write_file_from_receiver(open, file.size, binary_rx, Some(progress_tx), timestamps);
    let report = async {
        let mut reported = 0;
        while let Some(bytes) = progress_rx.recv().await {
            if bytes - reported >= PROGRESS_STEP || bytes == file.size {
                reported = bytes;
                context.progress(&file.id, bytes);
            }
        }
    };

    tokio::join!(write, report).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_peers_rejects_empty_or_invalid_length_keys() {
        let valid_key = base64::encode([7u8; 32]);
        let short_key = base64::encode([7u8; 8]);
        let peers = build_peers(vec![
            Peer {
                id: "valid".to_owned(),
                name: "Valid".to_owned(),
                key: valid_key,
            },
            Peer {
                id: "empty".to_owned(),
                name: "Empty".to_owned(),
                key: String::new(),
            },
            Peer {
                id: "short".to_owned(),
                name: "Short".to_owned(),
                key: short_key,
            },
            Peer {
                id: "bad-b64".to_owned(),
                name: "Bad".to_owned(),
                key: "not valid base64!!!".to_owned(),
            },
        ]);

        assert_eq!(peers.len(), 1);
        assert!(peers.contains_key("valid"));
    }
}
