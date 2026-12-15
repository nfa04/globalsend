//! Couples two devices.
//!
//! The inviting device shows a code holding a one-time secret. The other device
//! joins the room derived from it, and both perform an ephemeral X25519 DH
//! exchange authenticated with the secret once the inviting user confirms.

use super::Peer;
use super::keys::{NonceCache, derive, open, random_secret, seal};
use super::socket::RoomSocket;
use crate::util::base64;
use crate::webrtc::rooms::{RoomClientMessage, RoomServerMessage};
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;
use x25519_dalek::{PublicKey, StaticSecret};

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
    Join { name: String, dh_pub: String },
    Accept { dh_pub: String },
    Decline,
}

fn invite_room(secret: &[u8; 32]) -> String {
    derive(secret, &["invite"])
}

fn pair_key(secret: &[u8; 32], dh_shared: &[u8], inviter: &str, joiner: &str) -> String {
    let dh_b64 = base64::encode(dh_shared);
    derive(secret, &["pair-v2", &dh_b64, inviter, joiner])
}

fn validate_server_url(server: &str) -> Result<()> {
    let parsed = url::Url::parse(server).context("Invalid server URL")?;
    if !matches!(parsed.scheme(), "ws" | "wss") || parsed.host_str().is_none() {
        bail!("Server URL must use ws:// or wss://");
    }
    Ok(())
}

/// The server URL a code points to, so the joining device can store it.
pub fn server_of(code: &str) -> Result<String> {
    Ok(decode(code)?.0.server)
}

fn decode(code: &str) -> Result<(Code, [u8; 32])> {
    let encoded = code
        .trim()
        .strip_prefix(CODE_PREFIX)
        .context("Not a device code")?;
    let bytes = base64::decode(encoded).context("The code is incomplete")?;
    let parsed: Code = serde_json::from_slice(&bytes).context("The code is incomplete")?;
    validate_server_url(&parsed.server)?;
    let secret_bytes = base64::decode(&parsed.secret).context("The code is incomplete")?;
    let secret: [u8; 32] = secret_bytes
        .try_into()
        .map_err(|_| anyhow!("The code has an invalid secret"))?;
    Ok((parsed, secret))
}

fn decode_dh_pub(encoded: &str) -> Option<PublicKey> {
    let bytes = base64::decode(encoded).ok()?;
    let array: [u8; 32] = bytes.try_into().ok()?;
    Some(PublicKey::from(array))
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
    dh_pub: [u8; 32],
    dh_shared: [u8; 32],
    socket: RoomSocket,
}

impl Invite {
    pub async fn create(server: &str, id: &str, name: &str) -> Result<Self> {
        validate_server_url(server)?;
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
        let room = invite_room(&self.secret);
        let mut seen = NonceCache::new(64);
        let (from, name, joiner_pub) = tokio::time::timeout(INVITE_TIMEOUT, async {
            while let Some(message) = self.socket.rx.recv().await {
                let RoomServerMessage::Message { data, .. } = message else {
                    continue;
                };
                if let Some((from, Message::Join { name, dh_pub })) =
                    open(&self.secret, &room, &self.id, &data, &mut seen)
                {
                    if let Some(pub_key) = decode_dh_pub(&dh_pub) {
                        return Ok((from, name, pub_key));
                    }
                }
            }
            Err(anyhow!("Lost the connection to the server"))
        })
        .await
        .map_err(|_| anyhow!("The code expired"))??;

        let dh_secret = StaticSecret::from(random_secret());
        let dh_pub = PublicKey::from(&dh_secret).to_bytes();
        let dh_shared = dh_secret.diffie_hellman(&joiner_pub);
        if !dh_shared.was_contributory() {
            bail!("Invalid key exchange from the other device");
        }

        Ok(JoinRequest {
            id: from,
            name,
            room,
            secret: self.secret,
            own_id: self.id,
            dh_pub,
            dh_shared: dh_shared.to_bytes(),
            socket: self.socket,
        })
    }
}

impl JoinRequest {
    async fn answer(self, message: Message) {
        self.socket.send(RoomClientMessage::Send {
            room: self.room.clone(),
            data: seal(
                &self.secret,
                &self.room,
                &self.own_id,
                &self.id,
                &message,
            ),
        });
        self.socket.close().await;
    }

    pub async fn accept(self) -> Peer {
        let peer = Peer {
            id: self.id.clone(),
            name: self.name.clone(),
            key: pair_key(&self.secret, &self.dh_shared, &self.own_id, &self.id),
        };
        let dh_pub = base64::encode(self.dh_pub);
        self.answer(Message::Accept { dh_pub }).await;
        peer
    }

    pub async fn decline(self) {
        self.answer(Message::Decline).await;
    }
}

/// Uses a code shown by another device and waits for its confirmation.
pub async fn join(code: &str, id: &str, name: &str) -> Result<Peer> {
    let (code, secret) = decode(code)?;
    if code.id == id {
        bail!("This is the code of this device");
    }
    let room = invite_room(&secret);

    let mut socket = RoomSocket::connect(&code.server).await?;
    socket.send(RoomClientMessage::Join { room: room.clone() });

    let inviter_conn: Uuid = tokio::time::timeout(PRESENCE_TIMEOUT, async {
        while let Some(message) = socket.rx.recv().await {
            if let RoomServerMessage::PeerJoined { peer, .. } = message {
                return Ok(peer);
            }
        }
        Err(anyhow!("Lost the connection to the server"))
    })
    .await
    .map_err(|_| anyhow!("The code is no longer valid"))??;

    let dh_secret = StaticSecret::from(random_secret());
    let dh_pub = base64::encode(PublicKey::from(&dh_secret).as_bytes());

    socket.send(RoomClientMessage::Send {
        room: room.clone(),
        data: seal(
            &secret,
            &room,
            id,
            &code.id,
            &Message::Join {
                name: name.to_owned(),
                dh_pub,
            },
        ),
    });

    let mut seen = NonceCache::new(64);
    let inviter_pub = tokio::time::timeout(INVITE_TIMEOUT, async {
        while let Some(message) = socket.rx.recv().await {
            match message {
                RoomServerMessage::PeerLeft { peer, .. } if peer == inviter_conn => {
                    bail!("The other device cancelled")
                }
                RoomServerMessage::Message { data, .. } => {
                    match open::<Message>(&secret, &room, id, &data, &mut seen) {
                        Some((from, Message::Accept { dh_pub })) if from == code.id => {
                            if let Some(pub_key) = decode_dh_pub(&dh_pub) {
                                return Ok(pub_key);
                            }
                        }
                        Some((from, Message::Decline)) if from == code.id => {
                            bail!("The other device declined")
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        Err(anyhow!("Lost the connection to the server"))
    })
    .await
    .map_err(|_| anyhow!("The other device did not answer"))??;

    let dh_shared = dh_secret.diffie_hellman(&inviter_pub);
    if !dh_shared.was_contributory() {
        bail!("Invalid key exchange from the other device");
    }

    Ok(Peer {
        key: pair_key(&secret, dh_shared.as_bytes(), &code.id, id),
        id: code.id,
        name: code.name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_secret_length_and_server_scheme() {
        let short_secret = Code {
            server: "wss://example.com".to_owned(),
            secret: base64::encode([1u8; 8]),
            id: "alice".to_owned(),
            name: "Alice".to_owned(),
        };
        let encoded_short = format!(
            "{CODE_PREFIX}{}",
            base64::encode(serde_json::to_vec(&short_secret).unwrap())
        );
        assert!(decode(&encoded_short).is_err());

        let bad_scheme = Code {
            server: "http://example.com".to_owned(),
            secret: base64::encode([1u8; 32]),
            id: "alice".to_owned(),
            name: "Alice".to_owned(),
        };
        let encoded_scheme = format!(
            "{CODE_PREFIX}{}",
            base64::encode(serde_json::to_vec(&bad_scheme).unwrap())
        );
        assert!(decode(&encoded_scheme).is_err());
    }
}
