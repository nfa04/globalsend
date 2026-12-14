//! A sealed channel over a Bluetooth connection.
//!
//! Bluetooth here is not encrypted, and a notification of a peripheral reaches every device
//! subscribed to it. So both sides agree on a key for the link (X25519) and sign the exchange with
//! the certificate they are known by. Only the device with that fingerprint can read what is sent,
//! the hotspot password in particular.
//!
//! Packets are `[flags][tag; 4][payload]`. The tag tells apart the links which share a peripheral.

use crate::{Identity, Proof};
use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use chacha20poly1305::{ChaCha20Poly1305, KeyInit, Nonce, aead::Aead};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use x25519_dalek::{PublicKey, StaticSecret};

const LAST: u8 = 1;
const FIRST: u8 = 2;
const HANDSHAKE: u8 = 4;

const HEADER: usize = 5;
const MIN_PACKET: usize = 20;
const MAX_PACKET: usize = 512;
const MAX_MESSAGE: usize = 16 * 1024;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// This device opened the connection.
    Central,
    Peripheral,
}

/// A packet to send. `done` tells whether it left.
pub struct Packet {
    pub data: Vec<u8>,
    pub done: oneshot::Sender<bool>,
}

/// A Bluetooth connection which carries packets.
pub struct RawLink {
    pub role: Role,
    /// The largest packet, only known to the central.
    pub max_packet: usize,
    pub incoming: mpsc::UnboundedReceiver<Vec<u8>>,
    pub outgoing: mpsc::Sender<Packet>,
}

/// Whether this packet begins a new link.
pub(crate) fn starts_handshake(packet: &[u8]) -> bool {
    packet
        .first()
        .is_some_and(|flags| flags & (FIRST | HANDSHAKE) == FIRST | HANDSHAKE)
}

#[derive(Serialize, Deserialize)]
struct Handshake {
    key: String,
    /// Sent by the central, which knows it.
    #[serde(default)]
    max_packet: Option<usize>,
    proof: Proof,
}

struct Framing {
    tag: [u8; 4],
    max_packet: usize,
    buffer: Vec<u8>,
    receiving: bool,
}

impl Framing {
    async fn send(
        &self,
        outgoing: &mpsc::Sender<Packet>,
        handshake: u8,
        bytes: &[u8],
    ) -> Option<()> {
        let size = self.max_packet.clamp(MIN_PACKET, MAX_PACKET) - HEADER;
        let count = bytes.len().div_ceil(size);
        for (index, chunk) in bytes.chunks(size).enumerate() {
            let mut data = Vec::with_capacity(HEADER + chunk.len());
            let first = if index == 0 { FIRST } else { 0 };
            let last = if index + 1 == count { LAST } else { 0 };
            data.push(handshake | first | last);
            data.extend_from_slice(&self.tag);
            data.extend_from_slice(chunk);
            let (done, sent) = oneshot::channel();
            outgoing.send(Packet { data, done }).await.ok()?;
            if !sent.await.ok()? {
                return None;
            }
        }
        Some(())
    }

    /// Returns a message once it is complete.
    fn receive(&mut self, packet: &[u8]) -> Option<(u8, Vec<u8>)> {
        if packet.len() <= HEADER || packet[1..HEADER] != self.tag {
            return None;
        }
        let flags = packet[0];
        if flags & FIRST != 0 {
            self.buffer.clear();
            self.receiving = true;
        }
        if !self.receiving {
            return None;
        }
        self.buffer.extend_from_slice(&packet[HEADER..]);
        if self.buffer.len() > MAX_MESSAGE {
            self.buffer.clear();
            self.receiving = false;
        }
        if flags & LAST == 0 || !self.receiving {
            return None;
        }
        self.receiving = false;
        Some((flags & HANDSHAKE, std::mem::take(&mut self.buffer)))
    }
}

/// The sending half of a sealed link.
pub struct Sender {
    cipher: ChaCha20Poly1305,
    direction: u8,
    state: tokio::sync::Mutex<u64>,
    framing: Framing,
    outgoing: mpsc::Sender<Packet>,
}

impl Sender {
    /// One message after the other. Returns `None` if the connection is gone.
    pub async fn send(&self, message: &[u8]) -> Option<()> {
        let mut counter = self.state.lock().await;
        *counter += 1;
        let sealed = self
            .cipher
            .encrypt(&nonce(self.direction, *counter), message)
            .ok()?;
        let mut bytes = counter.to_be_bytes().to_vec();
        bytes.extend(sealed);
        self.framing.send(&self.outgoing, 0, &bytes).await
    }
}

/// The receiving half of a sealed link.
pub struct Receiver {
    cipher: ChaCha20Poly1305,
    direction: u8,
    last: u64,
    framing: Framing,
    incoming: mpsc::UnboundedReceiver<Vec<u8>>,
}

impl Receiver {
    /// Returns `None` once the connection is gone.
    pub async fn receive(&mut self) -> Option<Vec<u8>> {
        loop {
            let packet = self.incoming.recv().await?;
            let Some((0, bytes)) = self.framing.receive(&packet) else {
                continue;
            };
            let Some((counter, sealed)) = bytes.split_first_chunk::<8>() else {
                continue;
            };
            let counter = u64::from_be_bytes(*counter);
            // Refuses replayed messages.
            if counter <= self.last {
                continue;
            }
            if let Ok(message) = self.cipher.decrypt(&nonce(self.direction, counter), sealed) {
                self.last = counter;
                return Some(message);
            }
        }
    }
}

fn nonce(direction: u8, counter: u64) -> Nonce {
    let mut nonce = [0; 12];
    nonce[0] = direction;
    nonce[4..].copy_from_slice(&counter.to_be_bytes());
    nonce.into()
}

fn random<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes)
}

fn transcript(role: &str, keys: &[&[u8]]) -> Vec<u8> {
    let mut message = format!("globalsend-nearby-1 {role}").into_bytes();
    for key in keys {
        message.extend_from_slice(key);
    }
    message
}

pub struct SealedLink {
    /// Of the certificate the other device proved to have.
    pub fingerprint: String,
    pub sender: Sender,
    pub receiver: Receiver,
}

/// Agrees on a key with the other side. Returns `None` if it does not answer or cannot prove who it is.
pub async fn establish(link: RawLink, identity: Arc<dyn Identity>) -> Option<SealedLink> {
    tokio::time::timeout(HANDSHAKE_TIMEOUT, handshake(link, identity))
        .await
        .ok()?
}

async fn handshake(link: RawLink, identity: Arc<dyn Identity>) -> Option<SealedLink> {
    let RawLink {
        role,
        max_packet,
        mut incoming,
        outgoing,
    } = link;
    let secret = StaticSecret::from(random::<32>()?);
    let own = PublicKey::from(&secret).to_bytes();
    let mut framing = Framing {
        tag: random()?,
        max_packet,
        buffer: Vec::new(),
        receiving: false,
    };

    let (peer, fingerprint, central, peripheral) = match role {
        Role::Central => {
            let hello = Handshake {
                key: BASE64.encode(own),
                max_packet: Some(max_packet),
                proof: identity.prove(&transcript("central", &[&own]))?,
            };
            framing
                .send(&outgoing, HANDSHAKE, &serde_json::to_vec(&hello).ok()?)
                .await?;
            loop {
                let packet = incoming.recv().await?;
                let Some((HANDSHAKE, bytes)) = framing.receive(&packet) else {
                    continue;
                };
                let (answer, peer) = parse(&bytes)?;
                let message = transcript("peripheral", &[&own, &peer]);
                let fingerprint = identity.verify(&answer.proof, &message)?;
                break (peer, fingerprint, own, peer);
            }
        }
        Role::Peripheral => loop {
            let packet = incoming.recv().await?;
            if starts_handshake(&packet) && packet.len() > HEADER {
                framing.tag.copy_from_slice(&packet[1..HEADER]);
            }
            let Some((HANDSHAKE, bytes)) = framing.receive(&packet) else {
                continue;
            };
            let (hello, peer) = parse(&bytes)?;
            let fingerprint = identity.verify(&hello.proof, &transcript("central", &[&peer]))?;
            framing.max_packet = hello.max_packet.unwrap_or(MIN_PACKET);
            let answer = Handshake {
                key: BASE64.encode(own),
                max_packet: None,
                proof: identity.prove(&transcript("peripheral", &[&peer, &own]))?,
            };
            framing
                .send(&outgoing, HANDSHAKE, &serde_json::to_vec(&answer).ok()?)
                .await?;
            break (peer, fingerprint, peer, own);
        },
    };

    let shared = secret.diffie_hellman(&PublicKey::from(peer));
    // A low order key of the other side would make the result predictable.
    if !shared.was_contributory() {
        return None;
    }
    let mut hash = Sha256::new();
    hash.update(shared.as_bytes());
    hash.update(central);
    hash.update(peripheral);
    let cipher = ChaCha20Poly1305::new_from_slice(&hash.finalize()).ok()?;

    let (send_direction, receive_direction) = match role {
        Role::Central => (0, 1),
        Role::Peripheral => (1, 0),
    };
    let receiver_framing = Framing {
        tag: framing.tag,
        max_packet: framing.max_packet,
        buffer: Vec::new(),
        receiving: false,
    };
    Some(SealedLink {
        fingerprint,
        sender: Sender {
            cipher: cipher.clone(),
            direction: send_direction,
            state: tokio::sync::Mutex::new(0),
            framing,
            outgoing,
        },
        receiver: Receiver {
            cipher,
            direction: receive_direction,
            last: 0,
            framing: receiver_framing,
            incoming,
        },
    })
}

fn parse(bytes: &[u8]) -> Option<(Handshake, [u8; 32])> {
    let handshake: Handshake = serde_json::from_slice(bytes).ok()?;
    let key = BASE64.decode(&handshake.key).ok()?.try_into().ok()?;
    Some((handshake, key))
}
