//! Rendezvous for coupled devices.
//!
//! Unlike `/v1/ws`, which introduces devices behind the same IP address, a room
//! connects whoever knows its unguessable ID, so it works across networks.
//! Messages are relayed as they are and nothing is stored.

use crate::config::error::AppError;
use crate::config::state::{AppState, RoomMap};
use crate::controller::ws_controller::{protect_ddos_request_count, MAX_CONNECTIONS};
use crate::util::ip::get_ip_group;
use axum::body::Body;
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{ConnectInfo, State, WebSocketUpgrade};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use futures_util::stream::StreamExt;
use futures_util::SinkExt;
use localsend::webrtc::rooms::{RoomClientMessage, RoomServerMessage};
use std::collections::HashSet;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::sync::mpsc;
use uuid::Uuid;

/// Two coupled devices, plus stale connections of them that have not timed out yet.
pub(crate) const MAX_ROOM_MEMBERS: usize = 4;

pub(crate) const MAX_ROOMS_PER_CONNECTION: usize = 64;

const MAX_ROOM_ID_LENGTH: usize = 64;

/// A compressed SDP is a few kilobytes.
const MAX_MESSAGE_SIZE: usize = 64 * 1024;

/// Clients ping every 30 seconds.
const IDLE_TIMEOUT: Duration = Duration::from_secs(90);

const CHANNEL_CAPACITY: usize = 256;

pub async fn rooms_handler(
    State(state): State<AppState>,
    ws: WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Response<Body>, AppError> {
    // The forwarded address is only believed when a trusted proxy sent it.
    let ip = get_ip_group(state.trusted_proxies.client_ip(addr.ip(), &headers));

    protect_ddos_request_count(&state.request_count_map, &ip).await?;

    {
        let mut connections = state.room_connections.lock().await;
        let count = connections.entry(ip.clone()).or_insert(0);
        if *count >= *MAX_CONNECTIONS {
            return Err(AppError::status(StatusCode::TOO_MANY_REQUESTS, None));
        }
        *count += 1;
    }

    let failed_state = state.clone();
    let failed_ip = ip.clone();
    Ok(ws
        .max_message_size(MAX_MESSAGE_SIZE)
        .on_failed_upgrade(move |_| {
            tokio::spawn(async move { release(&failed_state, &failed_ip).await });
        })
        .on_upgrade(move |socket| async move {
            handle_socket(&state, socket, &ip).await;
            release(&state, &ip).await;
        }))
}

async fn release(state: &AppState, ip: &str) {
    let mut connections = state.room_connections.lock().await;
    if let Some(count) = connections.get_mut(ip) {
        *count -= 1;
        if *count == 0 {
            connections.remove(ip);
        }
    }
}

/// One connected device.
async fn handle_socket(state: &AppState, socket: WebSocket, ip: &str) {
    let id = Uuid::new_v4();
    let (tx, mut rx) = mpsc::channel::<RoomServerMessage>(CHANNEL_CAPACITY);
    let (mut sender, mut receiver) = socket.split();
    let mut joined = HashSet::new();

    let send = async {
        while let Some(message) = rx.recv().await {
            let text = serde_json::to_string(&message).expect("Failed to serialize");
            if sender.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    };

    let receive = async {
        while let Ok(Some(Ok(message))) = tokio::time::timeout(IDLE_TIMEOUT, receiver.next()).await
        {
            let Message::Text(text) = message else {
                continue;
            };
            let Ok(message) = serde_json::from_str::<RoomClientMessage>(&text) else {
                continue;
            };
            if protect_ddos_request_count(&state.request_count_map, ip)
                .await
                .is_err()
            {
                break;
            }
            match message {
                RoomClientMessage::Join { room } => {
                    let allowed = room.len() <= MAX_ROOM_ID_LENGTH
                        && joined.len() < MAX_ROOMS_PER_CONNECTION
                        && !joined.contains(&room);
                    if allowed && join(&state.rooms, &room, id, &tx).await {
                        joined.insert(room);
                    } else {
                        let _ = tx.try_send(RoomServerMessage::Error {
                            code: StatusCode::FORBIDDEN.as_u16(),
                        });
                    }
                }
                RoomClientMessage::Leave { room } => {
                    if joined.remove(&room) {
                        leave(&state.rooms, &room, id).await;
                    }
                }
                RoomClientMessage::Send { room, data } => {
                    if !joined.contains(&room) {
                        continue;
                    }
                    let rooms = state.rooms.lock().await;
                    let members = rooms.get(&room).into_iter().flatten();
                    for (member, member_tx) in members {
                        if *member != id {
                            let _ = member_tx.try_send(RoomServerMessage::Message {
                                room: room.clone(),
                                from: id,
                                data: data.clone(),
                            });
                        }
                    }
                }
            }
        }
    };

    // If either direction ends, the connection is over.
    tokio::select! {
        _ = send => {}
        _ = receive => {}
    }

    for room in joined {
        leave(&state.rooms, &room, id).await;
    }
}

/// Returns `false` when the room is full.
async fn join(rooms: &RoomMap, room: &str, id: Uuid, tx: &mpsc::Sender<RoomServerMessage>) -> bool {
    let mut rooms = rooms.lock().await;
    let members = rooms.entry(room.to_owned()).or_default();
    if members.len() >= MAX_ROOM_MEMBERS {
        return false;
    }
    for (member, member_tx) in members.iter() {
        let _ = member_tx.try_send(RoomServerMessage::PeerJoined {
            room: room.to_owned(),
            peer: id,
        });
        let _ = tx.try_send(RoomServerMessage::PeerJoined {
            room: room.to_owned(),
            peer: *member,
        });
    }
    members.insert(id, tx.clone());
    true
}

async fn leave(rooms: &RoomMap, room: &str, id: Uuid) {
    let mut rooms = rooms.lock().await;
    let Some(members) = rooms.get_mut(room) else {
        return;
    };
    members.remove(&id);
    for member_tx in members.values() {
        let _ = member_tx.try_send(RoomServerMessage::PeerLeft {
            room: room.to_owned(),
            peer: id,
        });
    }
    if members.is_empty() {
        rooms.remove(room);
    }
}
