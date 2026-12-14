//! Couples two devices.
//!
//! The inviting device shows a code holding a one-time secret. The other device
//! joins the room derived from it, and both derive their shared key once the
//! inviting user confirms.

use super::keys::{derive, open, random_secret, seal};
use super::socket::RoomSocket;
use super::Peer;
use crate::util::base64;
use crate::webrtc::rooms::{RoomClientMessage, RoomServerMessage};
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const CODE_PREFIX: &str = "LSMD1.";

/// How long a code can be used.
pub const INVITE_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// How long the joining device waits for the inviting one to show up.
const PRESENCE_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Deserialize, Serialize)]
struct Code {
    server: String,
    secret: String,
    id: String,
    name: String,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
enum Message {
    Join { name: String },
    Accept,
    Decline,
}

fn invite_room(secret: &[u8]) -> String {
    derive(secret, &["invite"])
}

fn pair_key(secret: &[u8], inviter: &str, joiner: &str) -> String {
    derive(secret, &["pair", inviter, joiner])
}

/// The server URL a code points to, so the joining device can store it.
pub fn server_of(code: &str) -> Result<String> {
    Ok(decode(code)?.server)
}

fn decode(code: &str) -> Result<Code> {
    let encoded = code
        .trim()
        .strip_prefix(CODE_PREFIX)
        .context("Not a device code")?;
    let bytes = base64::decode(encoded).context("The code is incomplete")?;
    serde_json::from_slice(&bytes).context("The code is incomplete")
}

/// A shown code waiting to be used. Dropping it invalidates the code.
pub struct Invite {
    pub code: String,
    id: String,
    secret: [u8; 32],
    socket: RoomSocket,
}

/// The device that used the code, waiting for the user's confirmation.
pub struct JoinRequest {
    pub id: String,
    pub name: String,
    room: String,
    secret: [u8; 32],
    own_id: String,
    socket: RoomSocket,
}

impl Invite {
    pub async fn create(server: &str, id: &str, name: &str) -> Result<Self> {
        let secret = random_secret();
        let code = Code {
            server: server.to_owned(),
            secret: base64::encode(secret),
            id: id.to_owned(),
            name: name.to_owned(),
        };
        let socket = RoomSocket::connect(server).await?;
        socket.send(RoomClientMessage::Join {
            room: invite_room(&secret),
        });
        Ok(Self {
            code: format!(
                "{CODE_PREFIX}{}",
                base64::encode(serde_json::to_vec(&code)?)
            ),
            id: id.to_owned(),
            secret,
            socket,
        })
    }

    /// Waits for a device to use the code. The code cannot be used again.
    pub async fn wait(mut self) -> Result<JoinRequest> {
        let request = tokio::time::timeout(INVITE_TIMEOUT, async {
            while let Some(message) = self.socket.rx.recv().await {
                let RoomServerMessage::Message { data, .. } = message else {
                    continue;
                };
                if let Some((from, Message::Join { name })) = open(&self.secret, &self.id, &data) {
                    return Ok((from, name));
                }
            }
            Err(anyhow!("Lost the connection to the server"))
        })
        .await
        .map_err(|_| anyhow!("The code expired"))??;

        Ok(JoinRequest {
            id: request.0,
            name: request.1,
            room: invite_room(&self.secret),
            secret: self.secret,
            own_id: self.id,
            socket: self.socket,
        })
    }
}

impl JoinRequest {
    async fn answer(self, message: Message) {
        self.socket.send(RoomClientMessage::Send {
            room: self.room,
            data: seal(&self.secret, &self.own_id, &self.id, &message),
        });
        self.socket.close().await;
    }

    pub async fn accept(self) -> Peer {
        let peer = Peer {
            id: self.id.clone(),
            name: self.name.clone(),
            key: pair_key(&self.secret, &self.own_id, &self.id),
        };
        self.answer(Message::Accept).await;
        peer
    }

    pub async fn decline(self) {
        self.answer(Message::Decline).await;
    }
}

/// Uses a code shown by another device and waits for its confirmation.
pub async fn join(code: &str, id: &str, name: &str) -> Result<Peer> {
    let code = decode(code)?;
    if code.id == id {
        bail!("This is the code of this device");
    }
    let secret = base64::decode(&code.secret).context("The code is incomplete")?;
    let room = invite_room(&secret);

    let mut socket = RoomSocket::connect(&code.server).await?;
    socket.send(RoomClientMessage::Join { room: room.clone() });

    tokio::time::timeout(PRESENCE_TIMEOUT, async {
        while let Some(message) = socket.rx.recv().await {
            if matches!(message, RoomServerMessage::PeerJoined { .. }) {
                return Ok(());
            }
        }
        Err(anyhow!("Lost the connection to the server"))
    })
    .await
    .map_err(|_| anyhow!("The code is no longer valid"))??;

    socket.send(RoomClientMessage::Send {
        room,
        data: seal(
            &secret,
            id,
            &code.id,
            &Message::Join {
                name: name.to_owned(),
            },
        ),
    });

    tokio::time::timeout(INVITE_TIMEOUT, async {
        while let Some(message) = socket.rx.recv().await {
            let RoomServerMessage::Message { data, .. } = message else {
                continue;
            };
            match open::<Message>(&secret, id, &data) {
                Some((from, Message::Accept)) if from == code.id => return Ok(()),
                Some((from, Message::Decline)) if from == code.id => {
                    bail!("The other device declined")
                }
                _ => {}
            }
        }
        Err(anyhow!("Lost the connection to the server"))
    })
    .await
    .map_err(|_| anyhow!("The other device did not answer"))??;

    Ok(Peer {
        key: pair_key(&secret, &code.id, id),
        id: code.id,
        name: code.name,
    })
}
