//! Files to and from coupled devices, over WebRTC. The core [Node] does the
//! transfer; here the content is read and the destinations are chosen.

use super::sending::{self, Payload};
use super::{App, AppEvent, status};
use crate::sanitize;
use crate::send_task::FileSource;
use crate::storage::{MyDevice, Repository};
use crate::ui::{Category, Ui};
use crate::util::{self, SpeedMeter};
use anyhow::{Context, anyhow};
use bytes::Bytes;
use localsend::model::transfer::{FileContent, FileDto};
use localsend::my_devices::node::{Node, NodeConfig, NodeEvent, SaveTarget, SessionResult};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

/// How long `send` waits for the destination to show up.
const ONLINE_TIMEOUT: Duration = Duration::from_secs(15);

/// Maximum number of files listed in an incoming request prompt.
const MAX_LISTED_FILES: usize = 20;

/// The bytes moved so far, per file.
#[derive(Default)]
struct Progress {
    files: HashMap<String, u64>,
}

impl Progress {
    fn total(&self) -> u64 {
        self.files.values().sum()
    }
}

/// A session with a coupled device that is being received.
struct Receiving {
    name: String,
    files: HashMap<String, FileDto>,
    total_bytes: u64,
    progress: Progress,
    speed: SpeedMeter,
    /// The files that are created but not completely written yet.
    incomplete: HashMap<String, PathBuf>,
    received: usize,
    failed: usize,
}

struct Request {
    session_id: String,
    receiving: Receiving,
    decision: oneshot::Sender<Option<Vec<String>>>,
}

/// The coupled devices of the running interactive mode.
pub(super) struct Coupled {
    node: Node,
    /// The request waiting for Y/N.
    pending: Option<Request>,
    sessions: HashMap<String, Receiving>,
    connected: Option<bool>,
}

impl Coupled {
    pub(super) fn has_pending(&self) -> bool {
        self.pending.is_some()
    }
}

/// Starts receiving from the coupled devices, if there are any.
pub(super) fn start(
    ui: &mut Ui,
    storage: &Repository,
    events_tx: mpsc::Sender<AppEvent>,
) -> Option<Coupled> {
    if storage.my_devices.devices().is_empty() {
        return None;
    }
    let Some(server) = server_of(storage) else {
        ui.log(
            Category::Discovery,
            "My devices: no server known, set `server` in config.toml",
        );
        return None;
    };
    let peers = storage
        .my_devices
        .devices()
        .iter()
        .map(MyDevice::peer)
        .collect();
    let (node, mut node_rx) = Node::start(NodeConfig {
        send_only: false,
        server,
        id: storage.identity.fingerprint.clone(),
        ice_servers: storage.ice_servers.clone(),
        peers,
    });
    tokio::spawn(async move {
        while let Some(event) = node_rx.recv().await {
            if events_tx.send(AppEvent::MyDevices(event)).await.is_err() {
                return;
            }
        }
    });
    Some(Coupled {
        node,
        pending: None,
        sessions: HashMap::new(),
        connected: None,
    })
}

fn server_of(storage: &Repository) -> Option<String> {
    storage
        .server
        .clone()
        .or_else(|| storage.my_devices.server().map(str::to_string))
}

fn name_of(storage: &Repository, id: &str) -> String {
    storage
        .my_devices
        .get(id)
        .map(|device| sanitize::single_line(&device.name))
        .unwrap_or_else(|| "Unknown device".to_string())
}

fn accept_all(receiving: &Receiving) -> Option<Vec<String>> {
    Some(receiving.files.keys().cloned().collect())
}

impl App {
    pub(super) fn handle_my_devices_event(&mut self, event: NodeEvent) {
        let Some(coupled) = &mut self.coupled else {
            return;
        };
        match event {
            NodeEvent::ServerConnected => {
                if coupled.connected.replace(true) == Some(false) {
                    self.ui
                        .log(Category::Discovery, "My devices: connected to the server");
                }
            }
            NodeEvent::ServerDisconnected { error } => {
                // Reconnecting is silent after the first report.
                if coupled.connected.replace(false) != Some(false) {
                    self.ui.log(
                        Category::Discovery,
                        &format!(
                            "My devices: not connected to the server, retrying ({})",
                            sanitize::single_line(&error)
                        ),
                    );
                }
            }
            NodeEvent::Online { peer_id } => {
                let name = name_of(&self.storage, &peer_id);
                self.ui.log(
                    Category::Discovery,
                    &format!("{name} (my device) is online"),
                );
            }
            NodeEvent::Offline { peer_id } => {
                let name = name_of(&self.storage, &peer_id);
                self.ui.log(
                    Category::Discovery,
                    &format!("{name} (my device) went offline"),
                );
            }
            NodeEvent::Incoming {
                session_id,
                peer_id,
                files,
                decision,
            } => {
                // Another `localsend-cli` may have removed the device or
                // changed whether it is auto-accepted.
                if let Err(err) = self.storage.my_devices.reload() {
                    self.ui.log(Category::Receive, &format!("{err:#}"));
                    return;
                }
                coupled.node.set_peers(
                    self.storage
                        .my_devices
                        .devices()
                        .iter()
                        .map(|d| d.peer())
                        .collect(),
                );
                let Some(device) = self.storage.my_devices.get(&peer_id) else {
                    let _ = decision.send(None);
                    return;
                };
                let auto_accept = device.auto_accept;
                let name = sanitize::single_line(&device.name);
                let receiving = Receiving {
                    name: name.clone(),
                    total_bytes: files.iter().map(|file| file.size).sum(),
                    files: files.into_iter().map(|f| (f.id.clone(), f)).collect(),
                    progress: Progress::default(),
                    speed: SpeedMeter::new(),
                    incomplete: HashMap::new(),
                    received: 0,
                    failed: 0,
                };
                if auto_accept {
                    let _ = decision.send(accept_all(&receiving));
                    coupled.sessions.insert(session_id, receiving);
                } else if self.pending.is_some()
                    || self.nearby.confirm.is_some()
                    || coupled.pending.is_some()
                {
                    let _ = decision.send(None);
                    self.ui.log(
                        Category::Receive,
                        &format!("{name}: Declined, another request is waiting"),
                    );
                } else {
                    self.ui.log(Category::Receive, &prompt(&receiving));
                    coupled.pending = Some(Request {
                        session_id,
                        receiving,
                        decision,
                    });
                }
            }
            NodeEvent::FileIncoming {
                session_id,
                file_id,
                target,
            } => {
                let Some(receiving) = coupled.sessions.get_mut(&session_id) else {
                    return;
                };
                let Some(file) = receiving.files.get(&file_id) else {
                    return;
                };
                let destination = &self.storage.destination;
                let path = util::create_unique(destination, &file.file_name).map_err(|err| {
                    format!(
                        "Failed to create a file in {}: {err}",
                        destination.display()
                    )
                });
                if let Ok(path) = &path {
                    receiving.incomplete.insert(file_id, path.clone());
                }
                let _ = target.send(path.map(SaveTarget::Path));
            }
            NodeEvent::Progress {
                session_id,
                file_id,
                bytes,
            } => {
                if let Some(receiving) = coupled.sessions.get_mut(&session_id) {
                    receiving.progress.files.insert(file_id, bytes);
                }
            }
            NodeEvent::FileDone {
                session_id,
                file_id,
                error,
            } => {
                let Some(receiving) = coupled.sessions.get_mut(&session_id) else {
                    return;
                };
                let path = receiving.incomplete.remove(&file_id);
                match error {
                    None => receiving.received += 1,
                    Some(error) => {
                        receiving.failed += 1;
                        if let Some(path) = path {
                            let _ = std::fs::remove_file(path);
                        }
                        let file = receiving.files.get(&file_id);
                        let file = file.map_or(&file_id, |file| &file.file_name);
                        self.ui.log(
                            Category::Receive,
                            &format!(
                                "{}: Failed to receive {}: {}",
                                receiving.name,
                                sanitize::single_line(file),
                                sanitize::single_line(&error)
                            ),
                        );
                    }
                }
            }
            NodeEvent::SessionEnded { session_id, result } => {
                if coupled
                    .pending
                    .as_ref()
                    .is_some_and(|request| request.session_id == session_id)
                {
                    let request = coupled.pending.take().unwrap();
                    self.ui.log(
                        Category::Receive,
                        &format!("{}: Aborted by sender", request.receiving.name),
                    );
                    return;
                }
                let Some(receiving) = coupled.sessions.remove(&session_id) else {
                    return;
                };
                for path in receiving.incomplete.values() {
                    let _ = std::fs::remove_file(path);
                }
                self.ui
                    .log(Category::Receive, &summary(&receiving, &result));
                self.render_status();
            }
            // Outgoing sessions only exist in the `send` mode.
            NodeEvent::FileRequested { .. } | NodeEvent::Accepted { .. } => {}
        }
    }

    /// Answers the waiting request of a coupled device, if there is one.
    pub(super) fn answer_coupled(&mut self, accept: bool) {
        let Some(coupled) = &mut self.coupled else {
            return;
        };
        let Some(request) = coupled.pending.take() else {
            return;
        };
        let name = &request.receiving.name;
        match accept {
            true => {
                self.ui
                    .log(Category::Receive, &format!("{name}: You accepted"));
                let _ = request.decision.send(accept_all(&request.receiving));
                coupled
                    .sessions
                    .insert(request.session_id, request.receiving);
            }
            false => {
                self.ui
                    .log(Category::Receive, &format!("{name}: You declined"));
                let _ = request.decision.send(None);
            }
        }
    }

    /// Declines the waiting request and cancels the running sessions; `false`
    /// when there was nothing to cancel.
    pub(super) fn cancel_coupled(&mut self) -> bool {
        let Some(coupled) = &self.coupled else {
            return false;
        };
        let pending = coupled.pending.is_some();
        let running = !coupled.sessions.is_empty();
        for session_id in coupled.sessions.keys() {
            coupled.node.cancel(session_id);
        }
        if pending {
            self.answer_coupled(false);
        }
        pending || running
    }

    /// Name, bytes done, bytes in total and speed of each running session.
    pub(super) fn coupled_transfers(&mut self) -> Vec<(String, u64, u64, f64)> {
        let Some(coupled) = &mut self.coupled else {
            return Vec::new();
        };
        coupled
            .sessions
            .values_mut()
            .map(|receiving| {
                let done = receiving.progress.total();
                let speed = receiving.speed.update(done);
                (receiving.name.clone(), done, receiving.total_bytes, speed)
            })
            .collect()
    }
}

fn prompt(receiving: &Receiving) -> String {
    let mut files: Vec<&FileDto> = receiving.files.values().collect();
    files.sort_by_key(|file| std::cmp::Reverse(file.size));
    let mut lines = vec![
        format!("{} (my device)", receiving.name),
        format!(
            "\nFiles ({}, {}):",
            files.len(),
            util::format_bytes(receiving.total_bytes)
        ),
    ];
    for file in files.iter().take(MAX_LISTED_FILES) {
        lines.push(format!(
            "  {} ({})",
            sanitize::single_line(&file.file_name),
            util::format_bytes(file.size)
        ));
    }
    if files.len() > MAX_LISTED_FILES {
        lines.push(format!("  ... and {} more", files.len() - MAX_LISTED_FILES));
    }
    lines.push("\nAccept? Y/N".to_string());
    lines.join("\n")
}

fn summary(receiving: &Receiving, result: &SessionResult) -> String {
    let name = &receiving.name;
    let received = receiving.received;
    let total = receiving.files.len();
    match result {
        SessionResult::Finished => {
            let failed = match receiving.failed {
                0 => String::new(),
                failed => format!(", {failed} failed"),
            };
            format!("{name}: Received {received} of {total} files{failed}")
        }
        SessionResult::Declined => format!("{name}: Declined"),
        SessionResult::Cancelled => {
            format!("{name}: Cancelled ({received} of {total} files received)")
        }
        SessionResult::Failed(error) => format!(
            "{name}: Failed ({received} of {total} files received): {}",
            sanitize::single_line(error)
        ),
    }
}

/// The files of a `send` and where their content comes from.
fn outgoing(
    ui: &mut Ui,
    payload: Payload,
) -> anyhow::Result<(Vec<FileDto>, HashMap<String, FileSource>)> {
    let (files, sources) = match payload {
        Payload::Files(paths) => {
            let (files, paths, _) = sending::collect_files(ui, paths);
            let sources = paths
                .into_iter()
                .map(|(id, path)| (id, FileSource::Path(path)))
                .collect();
            (files, sources)
        }
        Payload::Text(text) => {
            let (files, sources, _) = sending::text_transfer(ui, text);
            (files, sources)
        }
    };
    anyhow::ensure!(!files.is_empty(), "No files selected");
    Ok((files.into_values().collect(), sources))
}

fn content_of(source: FileSource) -> FileContent {
    match source {
        FileSource::Path(path) => FileContent::Path(path),
        FileSource::Bytes(bytes) => {
            let (tx, rx) = mpsc::channel::<Bytes>(1);
            // The channel has room for the one chunk.
            let _ = tx.try_send(bytes);
            FileContent::Stream(rx)
        }
    }
}

/// `send --to <name>` for a coupled device.
pub(super) async fn send(
    storage: Repository,
    device: MyDevice,
    payload: Payload,
) -> anyhow::Result<()> {
    let mut ui = Ui::new();
    let name = sanitize::single_line(&device.name);
    let server = server_of(&storage).context("No server known, set `server` in config.toml")?;
    let (files, mut sources) = outgoing(&mut ui, payload)?;

    let (node, mut events) = Node::start(NodeConfig {
        send_only: true,
        server,
        id: storage.identity.fingerprint.clone(),
        ice_servers: storage.ice_servers.clone(),
        peers: vec![device.peer()],
    });
    ui.log_plain(&format!("Waiting for {name} (my device)..."));

    let session_id = Uuid::new_v4().to_string();
    let online_deadline = tokio::time::sleep(ONLINE_TIMEOUT);
    tokio::pin!(online_deadline);
    let mut tick = tokio::time::interval(Duration::from_millis(250));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    let mut started = false;
    let mut server_error = None;
    let mut total_bytes = 0;
    let mut failed = 0;
    let mut progress = Progress::default();
    let mut speed = SpeedMeter::new();

    let result = loop {
        let event = tokio::select! {
            event = events.recv() => event.context("The transfer stopped unexpectedly")?,
            _ = &mut online_deadline, if !started => {
                break Err(match server_error.take() {
                    Some(error) => anyhow!("Could not reach the server: {error}"),
                    None => anyhow!("{name} is offline"),
                });
            }
            _ = tick.tick(), if total_bytes > 0 => {
                let done = progress.total();
                let speed = speed.update(done);
                let width = util::terminal_width().saturating_sub(1);
                ui.set_status(Some(status::transfer_status(
                    Category::Send, &name, done, total_bytes, speed, width,
                )));
                continue;
            }
            _ = tokio::signal::ctrl_c() => {
                node.cancel(&session_id);
                break Err(anyhow!("Cancelled"));
            }
        };
        match event {
            NodeEvent::ServerConnected => server_error = None,
            NodeEvent::ServerDisconnected { error } => server_error = Some(error),
            NodeEvent::Online { .. } if !started => {
                started = true;
                ui.log(Category::Send, &format!("{name}: Waiting for the answer"));
                node.send(&session_id, &device.id, files.clone());
            }
            NodeEvent::Accepted { file_ids, .. } => {
                total_bytes = files
                    .iter()
                    .filter(|file| file_ids.contains(&file.id))
                    .map(|file| file.size)
                    .sum();
                speed = SpeedMeter::new();
            }
            NodeEvent::FileRequested {
                file_id, content, ..
            } => {
                let source = sources.remove(&file_id).map(content_of);
                let _ = content.send(source.ok_or_else(|| "Unknown file".to_string()));
            }
            NodeEvent::Progress { file_id, bytes, .. } => {
                progress.files.insert(file_id, bytes);
            }
            NodeEvent::FileDone {
                file_id,
                error: Some(error),
                ..
            } => {
                failed += 1;
                let file = files.iter().find(|file| file.id == file_id);
                let file = file.map_or(&file_id, |file| &file.file_name);
                ui.log(
                    Category::Send,
                    &format!(
                        "{name}: Failed to send {}: {}",
                        sanitize::single_line(file),
                        sanitize::single_line(&error)
                    ),
                );
            }
            NodeEvent::SessionEnded { result, .. } => {
                break match result {
                    SessionResult::Finished if failed == 0 => Ok(()),
                    SessionResult::Finished => Err(anyhow!("{failed} files were not sent")),
                    SessionResult::Declined => Err(anyhow!("{name} declined")),
                    SessionResult::Cancelled => Err(anyhow!("{name} cancelled")),
                    SessionResult::Failed(error) => Err(anyhow!(
                        "Transfer failed: {}",
                        sanitize::single_line(&error)
                    )),
                };
            }
            _ => {}
        }
    };

    ui.set_status(None);
    if result.is_ok() {
        ui.log(Category::Send, &format!("{name}: Sent"));
    }
    result
}
