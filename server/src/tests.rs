//! Couples and connects two devices through a real server and real peer connections.

use crate::config::state::AppState;
use crate::util::proxy::TrustedProxies;
use localsend::model::transfer::{FileContent, FileDto};
use localsend::my_devices::Peer;
use localsend::my_devices::node::{Node, NodeConfig, NodeEvent, SaveTarget, SessionResult};
use localsend::my_devices::pairing::{Invite, join};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;

async fn start_server() -> String {
    let state = AppState::new(TrustedProxies::from_env().unwrap());
    let app = crate::configure_routes()
        .with_state(state)
        .into_make_service_with_connect_info::<SocketAddr>();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("ws://{address}")
}

async fn couple(server: &str) -> (Peer, Peer) {
    let invite = Invite::create(server, "alice", "Alice's PC").await.unwrap();
    let code = invite.code.clone();
    let joining = tokio::spawn(async move { join(&code, "bob", "Bob's phone").await });
    let request = invite.wait().await.unwrap();
    assert_eq!(request.name, "Bob's phone");
    let bob = request.accept().await;
    let alice = joining.await.unwrap().unwrap();
    assert_eq!(alice.name, "Alice's PC");
    assert_eq!(alice.key, bob.key);
    (alice, bob)
}

struct Device {
    node: Node,
    events: UnboundedReceiver<NodeEvent>,
    /// File ID -> path of the files this device sends.
    sources: HashMap<String, PathBuf>,
}

impl Device {
    fn start(server: &str, id: &str, peers: Vec<Peer>) -> Self {
        Self::with(server, id, peers, false)
    }

    fn with(server: &str, id: &str, peers: Vec<Peer>, send_only: bool) -> Self {
        let (node, events) = Node::start(NodeConfig {
            send_only,
            server: server.to_owned(),
            id: id.to_owned(),
            ice_servers: vec![],
            peers,
        });
        Self {
            node,
            events,
            sources: HashMap::new(),
        }
    }

    async fn next(&mut self) -> NodeEvent {
        loop {
            let event = tokio::time::timeout(Duration::from_secs(60), self.events.recv())
                .await
                .expect("No event")
                .expect("Node stopped");
            match event {
                NodeEvent::FileRequested {
                    file_id, content, ..
                } => {
                    let path = self.sources[&file_id].clone();
                    content.send(Ok(FileContent::Path(path))).unwrap();
                }
                event => return event,
            }
        }
    }

    fn send(&mut self, peer_id: &str, files: Vec<(FileDto, PathBuf)>) -> String {
        let dtos = files.iter().map(|(dto, _)| dto.clone()).collect();
        self.sources
            .extend(files.into_iter().map(|(dto, path)| (dto.id, path)));
        let session_id = uuid::Uuid::new_v4().to_string();
        self.node.send(&session_id, peer_id, dtos);
        session_id
    }

    async fn wait_online(&mut self) {
        while !matches!(self.next().await, NodeEvent::Online { .. }) {}
    }
}

struct Outcome {
    result: SessionResult,
    file_errors: Vec<String>,
}

/// Serves one incoming session, saving into `directory`, or declining.
async fn receive(device: &mut Device, directory: Option<&Path>) -> Outcome {
    let mut file_errors = vec![];
    let mut names = vec![];
    loop {
        match device.next().await {
            NodeEvent::Incoming {
                files, decision, ..
            } => {
                names = files.clone();
                let accepted = directory.map(|_| files.iter().map(|f| f.id.clone()).collect());
                decision.send(accepted).unwrap();
            }
            NodeEvent::FileIncoming {
                file_id, target, ..
            } => {
                let name = &names.iter().find(|f| f.id == file_id).unwrap().file_name;
                target
                    .send(match name.as_str() {
                        "refused" => Err("Not wanted".to_owned()),
                        _ => Ok(SaveTarget::Path(directory.unwrap().join(name))),
                    })
                    .unwrap();
            }
            NodeEvent::FileDone { error, .. } => file_errors.extend(error),
            NodeEvent::SessionEnded { result, .. } => {
                return Outcome {
                    result,
                    file_errors,
                };
            }
            _ => {}
        }
    }
}

async fn wait_end(device: &mut Device) -> Outcome {
    receive(device, None).await
}

fn outgoing(directory: &Path, name: &str, content: &[u8]) -> (FileDto, PathBuf) {
    let path = directory.join(name);
    std::fs::write(&path, content).unwrap();
    (
        FileDto {
            id: format!("id-{name}"),
            file_name: name.to_owned(),
            size: content.len() as u64,
            file_type: "application/octet-stream".to_owned(),
            sha256: None,
            preview: None,
            metadata: None,
        },
        path,
    )
}

fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("my-devices-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&path).unwrap();
    path
}

async fn connected_pair(server: &str) -> (Device, Device) {
    let (alice, bob) = couple(server).await;
    let mut a = Device::start(server, "alice", vec![bob]);
    let mut b = Device::start(server, "bob", vec![alice]);
    a.wait_online().await;
    b.wait_online().await;
    (a, b)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_send_only_process_leaves_the_presence_of_the_running_one() {
    let server = start_server().await;
    let (alice_peer, bob_peer) = couple(&server).await;
    let source = temp_dir("source");
    let target = temp_dir("target");

    let mut alice = Device::start(&server, "alice", vec![bob_peer]);
    let mut bob = Device::start(&server, "bob", vec![alice_peer.clone()]);
    alice.wait_online().await;
    bob.wait_online().await;

    let mut one_shot = Device::with(&server, "bob", vec![alice_peer], true);
    one_shot.wait_online().await;
    one_shot.send("alice", vec![outgoing(&source, "one", b"1")]);
    let (sent, received) =
        tokio::join!(wait_end(&mut one_shot), receive(&mut alice, Some(&target)));
    assert_eq!(sent.result, SessionResult::Finished);
    assert_eq!(received.result, SessionResult::Finished);
    drop(one_shot);

    let offline = tokio::time::timeout(Duration::from_secs(2), alice.next()).await;
    assert!(offline.is_err(), "unexpected event: {offline:?}");

    alice.send("bob", vec![outgoing(&source, "two", b"2")]);
    let (sent, received) = tokio::join!(wait_end(&mut alice), receive(&mut bob, Some(&target)));
    assert_eq!(sent.result, SessionResult::Finished);
    assert_eq!(received.result, SessionResult::Finished);
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_files_between_coupled_devices() {
    let server = start_server().await;
    let (mut a, mut b) = connected_pair(&server).await;
    let source = temp_dir("source");
    let target = temp_dir("target");

    // Larger than every buffer on the way.
    let large: Vec<u8> = (0..20 * 1024 * 1024u32).map(|i| (i % 251) as u8).collect();
    let mut files = vec![
        outgoing(&source, "large", &large),
        outgoing(&source, "empty", b""),
        outgoing(&source, "refused", b"refused"),
    ];
    for i in 0..40 {
        files.push(outgoing(&source, &format!("small-{i}"), &[i; 100]));
    }
    a.send("bob", files);

    let (sent, received) = tokio::join!(wait_end(&mut a), receive(&mut b, Some(&target)));

    assert_eq!(received.result, SessionResult::Finished);
    assert_eq!(sent.result, SessionResult::Finished);
    assert_eq!(received.file_errors, ["Not wanted"]);
    assert_eq!(sent.file_errors, ["Not wanted"]);
    assert!(std::fs::read(target.join("large")).unwrap() == large);
    assert_eq!(std::fs::read(target.join("empty")).unwrap(), b"");
    assert_eq!(std::fs::read(target.join("small-39")).unwrap(), [39; 100]);

    // The other direction.
    b.send("alice", vec![outgoing(&source, "back", b"hi")]);
    let (sent, received) = tokio::join!(wait_end(&mut b), receive(&mut a, Some(&target)));
    assert_eq!(sent.result, SessionResult::Finished);
    assert_eq!(received.result, SessionResult::Finished);
    assert_eq!(std::fs::read(target.join("back")).unwrap(), b"hi");

    std::fs::remove_dir_all(source).unwrap();
    std::fs::remove_dir_all(target).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn declines_cancels_and_removes() {
    let server = start_server().await;
    let (mut a, mut b) = connected_pair(&server).await;
    let source = temp_dir("source");

    a.send("bob", vec![outgoing(&source, "file", b"data")]);
    let (sent, received) = tokio::join!(wait_end(&mut a), receive(&mut b, None));
    assert_eq!(sent.result, SessionResult::Declined);
    assert_eq!(received.result, SessionResult::Declined);

    // Cancelled while the receiver is still deciding.
    let session = a.send("bob", vec![outgoing(&source, "file", b"data")]);
    let _decision = loop {
        if let NodeEvent::Incoming { decision, .. } = b.next().await {
            break decision;
        }
    };
    a.node.cancel(&session);
    let (sent, received) = tokio::join!(wait_end(&mut a), wait_end(&mut b));
    assert_eq!(sent.result, SessionResult::Cancelled);
    assert_eq!(received.result, SessionResult::Cancelled);

    // A removed device goes offline and cannot be sent to.
    a.node.set_peers(vec![]);
    while !matches!(b.next().await, NodeEvent::Offline { .. }) {}
    b.send("alice", vec![outgoing(&source, "file", b"data")]);
    assert!(matches!(
        wait_end(&mut b).await.result,
        SessionResult::Failed(_)
    ));

    std::fs::remove_dir_all(source).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_code_works_once() {
    let server = start_server().await;
    let invite = Invite::create(&server, "alice", "Alice").await.unwrap();
    let code = invite.code.clone();
    let joining = {
        let code = code.clone();
        tokio::spawn(async move { join(&code, "bob", "Bob").await })
    };
    invite.wait().await.unwrap().decline().await;
    assert!(joining.await.unwrap().is_err());

    // Nobody is showing it anymore.
    assert!(join(&code, "eve", "Eve").await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn pairing_join_fails_promptly_when_inviter_leaves() {
    let server = start_server().await;
    let invite = Invite::create(&server, "alice", "Alice").await.unwrap();
    let code = invite.code.clone();
    let joining = tokio::spawn(async move { join(&code, "bob", "Bob").await });

    let _request = invite.wait().await.unwrap();
    // Dropping the JoinRequest closes the socket without calling decline().
    drop(_request);

    let outcome = tokio::time::timeout(Duration::from_secs(5), joining)
        .await
        .expect("join should fail promptly on PeerLeft")
        .unwrap();
    assert!(outcome.is_err());
}
