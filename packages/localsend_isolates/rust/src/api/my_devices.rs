//! "My devices": coupling and WebRTC transfers, see `localsend::my_devices`.

use crate::api::cancel::RsCancellationToken;
use crate::frb_generated::StreamSink;
use flutter_rust_bridge::frb;
use localsend::model::transfer::{FileContent, FileDto};
use localsend::my_devices::node::{Node, NodeConfig, NodeEvent, SaveTarget, SessionResult};
use localsend::my_devices::pairing::{Invite, JoinRequest, join, server_of};
use localsend::my_devices::{IceServer, Peer};
use std::collections::HashMap;
use std::sync::Mutex;
use tokio::sync::{mpsc, oneshot};

pub struct RsPeer {
    pub id: String,
    pub name: String,
    pub key: String,
}

impl From<Peer> for RsPeer {
    fn from(peer: Peer) -> Self {
        Self {
            id: peer.id,
            name: peer.name,
            key: peer.key,
        }
    }
}

impl From<RsPeer> for Peer {
    fn from(peer: RsPeer) -> Self {
        Self {
            id: peer.id,
            name: peer.name,
            key: peer.key,
        }
    }
}

pub struct RsIceServer {
    pub urls: Vec<String>,
    pub username: String,
    pub credential: String,
}

pub struct RsInvite {
    code: String,
    inner: Mutex<Option<Invite>>,
}

pub struct RsJoinRequest {
    id: String,
    name: String,
    inner: Mutex<Option<JoinRequest>>,
}

pub async fn create_my_devices_invite(
    server: String,
    id: String,
    name: String,
) -> anyhow::Result<RsInvite> {
    let invite = Invite::create(&server, &id, &name).await?;
    Ok(RsInvite {
        code: invite.code.clone(),
        inner: Mutex::new(Some(invite)),
    })
}

impl RsInvite {
    #[frb(sync)]
    pub fn code(&self) -> String {
        self.code.clone()
    }

    /// Waits for a device to use the code. Can only be called once.
    pub async fn wait(&self, cancel_token: &RsCancellationToken) -> anyhow::Result<RsJoinRequest> {
        let invite = self
            .inner
            .lock()
            .unwrap()
            .take()
            .ok_or_else(|| anyhow::anyhow!("The code was already used"))?;
        let request = tokio::select! {
            request = invite.wait() => request?,
            _ = cancel_token.inner.cancelled() => anyhow::bail!("Cancelled"),
        };
        Ok(RsJoinRequest {
            id: request.id.clone(),
            name: request.name.clone(),
            inner: Mutex::new(Some(request)),
        })
    }
}

impl RsJoinRequest {
    #[frb(sync)]
    pub fn id(&self) -> String {
        self.id.clone()
    }

    #[frb(sync)]
    pub fn name(&self) -> String {
        self.name.clone()
    }

    fn take(&self) -> anyhow::Result<JoinRequest> {
        self.inner
            .lock()
            .unwrap()
            .take()
            .ok_or_else(|| anyhow::anyhow!("Already answered"))
    }

    pub async fn accept(&self) -> anyhow::Result<RsPeer> {
        Ok(self.take()?.accept().await.into())
    }

    pub async fn decline(&self) -> anyhow::Result<()> {
        self.take()?.decline().await;
        Ok(())
    }
}

/// The server URL a code points to.
#[frb(sync)]
pub fn my_devices_server_of(code: String) -> anyhow::Result<String> {
    server_of(&code)
}

/// Uses a code shown by another device and waits for its confirmation.
pub async fn join_my_device(
    code: String,
    id: String,
    name: String,
    cancel_token: &RsCancellationToken,
) -> anyhow::Result<RsPeer> {
    tokio::select! {
        peer = join(&code, &id, &name) => Ok(peer?.into()),
        _ = cancel_token.inner.cancelled() => Err(anyhow::anyhow!("Cancelled")),
    }
}

pub enum RsSessionResult {
    Finished,
    Declined,
    Cancelled,
    Failed { error: String },
}

pub enum RsMyDevicesEvent {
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

    /// Answer with [RsMyDevices::respond_incoming].
    Incoming {
        session_id: String,
        peer_id: String,
        files: Vec<FileDto>,
    },

    /// Answer with [RsMyDevices::respond_file_incoming].
    FileIncoming {
        session_id: String,
        file_id: String,
    },

    /// Answer with [RsMyDevices::respond_file_requested].
    FileRequested {
        session_id: String,
        file_id: String,
    },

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
        result: RsSessionResult,
    },
}

/// (session ID, file ID) -> the pending answer.
type Pending<T> = Mutex<HashMap<(String, String), oneshot::Sender<T>>>;

pub struct RsMyDevices {
    node: Mutex<Option<Node>>,
    events: Mutex<Option<mpsc::UnboundedReceiver<NodeEvent>>>,
    decisions: Mutex<HashMap<String, oneshot::Sender<Option<Vec<String>>>>>,
    targets: Pending<Result<SaveTarget, String>>,
    contents: Pending<Result<FileContent, String>>,
}

pub async fn start_my_devices(
    server: String,
    id: String,
    ice_servers: Vec<RsIceServer>,
    peers: Vec<RsPeer>,
) -> RsMyDevices {
    let (node, events) = Node::start(NodeConfig {
        send_only: false,
        server,
        id,
        ice_servers: ice_servers
            .into_iter()
            .map(|s| IceServer {
                urls: s.urls,
                username: s.username,
                credential: s.credential,
            })
            .collect(),
        peers: peers.into_iter().map(Peer::from).collect(),
    });
    RsMyDevices {
        node: Mutex::new(Some(node)),
        events: Mutex::new(Some(events)),
        decisions: Default::default(),
        targets: Default::default(),
        contents: Default::default(),
    }
}

impl RsMyDevices {
    /// Runs until [RsMyDevices::shutdown]. Can only be called once.
    pub async fn listen(&self, sink: StreamSink<RsMyDevicesEvent>) {
        let Some(mut events) = self.events.lock().unwrap().take() else {
            return;
        };
        while let Some(event) = events.recv().await {
            if sink.add(self.convert(event)).is_err() {
                break;
            }
        }
    }

    fn convert(&self, event: NodeEvent) -> RsMyDevicesEvent {
        match event {
            NodeEvent::ServerConnected => RsMyDevicesEvent::ServerConnected,
            NodeEvent::ServerDisconnected { error } => {
                RsMyDevicesEvent::ServerDisconnected { error }
            }
            NodeEvent::Online { peer_id } => RsMyDevicesEvent::Online { peer_id },
            NodeEvent::Offline { peer_id } => RsMyDevicesEvent::Offline { peer_id },
            NodeEvent::Incoming {
                session_id,
                peer_id,
                files,
                decision,
            } => {
                self.decisions
                    .lock()
                    .unwrap()
                    .insert(session_id.clone(), decision);
                RsMyDevicesEvent::Incoming {
                    session_id,
                    peer_id,
                    files,
                }
            }
            NodeEvent::FileIncoming {
                session_id,
                file_id,
                target,
            } => {
                self.targets
                    .lock()
                    .unwrap()
                    .insert((session_id.clone(), file_id.clone()), target);
                RsMyDevicesEvent::FileIncoming {
                    session_id,
                    file_id,
                }
            }
            NodeEvent::FileRequested {
                session_id,
                file_id,
                content,
            } => {
                self.contents
                    .lock()
                    .unwrap()
                    .insert((session_id.clone(), file_id.clone()), content);
                RsMyDevicesEvent::FileRequested {
                    session_id,
                    file_id,
                }
            }
            NodeEvent::Accepted {
                session_id,
                file_ids,
            } => RsMyDevicesEvent::Accepted {
                session_id,
                file_ids,
            },
            NodeEvent::Progress {
                session_id,
                file_id,
                bytes,
            } => RsMyDevicesEvent::Progress {
                session_id,
                file_id,
                bytes,
            },
            NodeEvent::FileDone {
                session_id,
                file_id,
                error,
            } => RsMyDevicesEvent::FileDone {
                session_id,
                file_id,
                error,
            },
            NodeEvent::SessionEnded { session_id, result } => {
                self.decisions.lock().unwrap().remove(&session_id);
                self.targets
                    .lock()
                    .unwrap()
                    .retain(|(session, _), _| *session != session_id);
                self.contents
                    .lock()
                    .unwrap()
                    .retain(|(session, _), _| *session != session_id);
                RsMyDevicesEvent::SessionEnded {
                    session_id,
                    result: match result {
                        SessionResult::Finished => RsSessionResult::Finished,
                        SessionResult::Declined => RsSessionResult::Declined,
                        SessionResult::Cancelled => RsSessionResult::Cancelled,
                        SessionResult::Failed(error) => RsSessionResult::Failed { error },
                    },
                }
            }
        }
    }

    pub fn set_peers(&self, peers: Vec<RsPeer>) {
        if let Some(node) = self.node.lock().unwrap().as_ref() {
            node.set_peers(peers.into_iter().map(Peer::from).collect());
        }
    }

    /// `session_id` is a new ID chosen by the caller.
    pub fn send(
        &self,
        session_id: String,
        peer_id: String,
        files: Vec<FileDto>,
    ) -> anyhow::Result<()> {
        let node = self.node.lock().unwrap();
        let node = node
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Already stopped"))?;
        node.send(&session_id, &peer_id, files);
        Ok(())
    }

    pub fn cancel(&self, session_id: String) {
        if let Some(node) = self.node.lock().unwrap().as_ref() {
            node.cancel(&session_id);
        }
    }

    /// `None` declines.
    pub fn respond_incoming(&self, session_id: String, accepted: Option<Vec<String>>) {
        if let Some(decision) = self.decisions.lock().unwrap().remove(&session_id) {
            let _ = decision.send(accepted);
        }
    }

    pub fn respond_file_incoming(
        &self,
        session_id: String,
        file_id: String,
        path: Option<String>,
        file_descriptor: Option<i32>,
        error: Option<String>,
    ) {
        let Some(target) = self.targets.lock().unwrap().remove(&(session_id, file_id)) else {
            return;
        };
        let result = match (path, file_descriptor, error) {
            (_, _, Some(error)) => Err(error),
            (Some(path), None, None) => Ok(SaveTarget::Path(path.into())),
            #[cfg(target_os = "android")]
            (None, Some(fd), None) => Ok(SaveTarget::Fd(fd)),
            _ => Err("Exactly one destination must be provided".to_owned()),
        };
        let _ = target.send(result);
    }

    pub fn respond_file_requested(
        &self,
        session_id: String,
        file_id: String,
        path: Option<String>,
        file_descriptor: Option<i32>,
        bytes: Option<Vec<u8>>,
        error: Option<String>,
    ) {
        let Some(content) = self.contents.lock().unwrap().remove(&(session_id, file_id)) else {
            return;
        };
        let result = match (path, file_descriptor, bytes, error) {
            (_, _, _, Some(error)) => Err(error),
            (Some(path), None, None, None) => Ok(FileContent::Path(path.into())),
            #[cfg(target_os = "android")]
            (None, Some(fd), None, None) => Ok(FileContent::Fd(fd)),
            (None, None, Some(bytes), None) => {
                let (tx, rx) = mpsc::channel(1);
                // Cannot fail: the channel is empty and holds one item.
                let _ = tx.try_send(bytes.into());
                Ok(FileContent::Stream(rx))
            }
            _ => Err("Exactly one source must be provided".to_owned()),
        };
        let _ = content.send(result);
    }

    pub fn shutdown(&self) {
        self.node.lock().unwrap().take();
    }
}
