//! Key derivation and authenticated encrypted messages.

use crate::util::base64;
use chacha20poly1305::ChaCha20Poly1305;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use hmac::{Hmac, KeyInit as HmacKeyInit, Mac};
use lru::LruCache;
use rand::Rng;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::num::NonZeroUsize;
use std::time::{SystemTime, UNIX_EPOCH};

/// Allowed clock skew / lifetime for signaling envelopes.
const MAX_MESSAGE_AGE_SECS: u64 = 120;

pub(crate) fn random_secret() -> [u8; 32] {
    let mut secret = [0; 32];
    rand::rng().fill_bytes(&mut secret);
    secret
}

/// Every part is length prefixed, so parts cannot be shifted into each other.
fn mac(key: &[u8; 32], parts: &[&str]) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts 32-byte keys");
    for part in parts {
        mac.update(&(part.len() as u64).to_le_bytes());
        mac.update(part.as_bytes());
    }
    mac
}

pub(crate) fn derive_bytes(key: &[u8; 32], parts: &[&str]) -> [u8; 32] {
    mac(key, parts).finalize().into_bytes().into()
}

pub(crate) fn derive(key: &[u8; 32], parts: &[&str]) -> String {
    base64::encode(derive_bytes(key, parts))
}

pub(crate) struct NonceCache {
    seen: LruCache<[u8; 12], ()>,
}

impl NonceCache {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            seen: LruCache::new(NonZeroUsize::new(capacity.max(1)).unwrap()),
        }
    }
}

#[derive(Deserialize, Serialize)]
struct Plaintext {
    from: String,
    to: String,
    ts: u64,
    body: String,
}

#[derive(Deserialize, Serialize)]
struct Envelope {
    nonce: String,
    ciphertext: String,
}

fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub(crate) fn seal<T: Serialize>(
    key: &[u8; 32],
    room: &str,
    from: &str,
    to: &str,
    message: &T,
) -> String {
    let body = serde_json::to_string(message).expect("Failed to serialize message");
    let plaintext = serde_json::to_vec(&Plaintext {
        from: from.to_owned(),
        to: to.to_owned(),
        ts: unix_timestamp(),
        body,
    })
    .expect("Failed to serialize plaintext");

    let mut nonce = [0u8; 12];
    rand::rng().fill_bytes(&mut nonce);

    let aead_key = derive_bytes(key, &["aead"]);
    let cipher = ChaCha20Poly1305::new(&aead_key.into());
    let ciphertext = cipher
        .encrypt(
            &nonce.into(),
            Payload {
                msg: &plaintext,
                aad: room.as_bytes(),
            },
        )
        .expect("AEAD encryption failed");

    serde_json::to_string(&Envelope {
        nonce: base64::encode(nonce),
        ciphertext: base64::encode(ciphertext),
    })
    .expect("Failed to serialize envelope")
}

/// Returns the sender and the message if `data` was sealed with `key` for `to`
/// inside `room`, is within the allowed time window, and has not been seen before.
pub(crate) fn open<T: DeserializeOwned>(
    key: &[u8; 32],
    room: &str,
    to: &str,
    data: &str,
    seen: &mut NonceCache,
) -> Option<(String, T)> {
    let envelope: Envelope = serde_json::from_str(data).ok()?;
    let nonce_bytes = base64::decode(&envelope.nonce).ok()?;
    let nonce: [u8; 12] = nonce_bytes.try_into().ok()?;
    let ciphertext = base64::decode(&envelope.ciphertext).ok()?;

    let aead_key = derive_bytes(key, &["aead"]);
    let cipher = ChaCha20Poly1305::new(&aead_key.into());
    let plaintext = cipher
        .decrypt(
            &nonce.into(),
            Payload {
                msg: &ciphertext,
                aad: room.as_bytes(),
            },
        )
        .ok()?;

    let payload: Plaintext = serde_json::from_slice(&plaintext).ok()?;
    if payload.to != to || payload.from == to {
        return None;
    }
    if unix_timestamp().abs_diff(payload.ts) > MAX_MESSAGE_AGE_SECS {
        return None;
    }
    if seen.seen.contains(&nonce) {
        return None;
    }
    seen.seen.put(nonce, ());

    Some((payload.from, serde_json::from_str(&payload.body).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_only_untampered_unreplayed_messages_for_the_recipient() {
        let key = random_secret();
        let room = "room-1";
        let sealed = seal(&key, room, "a", "b", &"hello");

        let mut cache = NonceCache::new(16);
        assert_eq!(
            open::<String>(&key, room, "b", &sealed, &mut cache),
            Some(("a".to_owned(), "hello".to_owned()))
        );
        // Replaying the same message is rejected.
        assert_eq!(open::<String>(&key, room, "b", &sealed, &mut cache), None);

        let mut fresh = NonceCache::new(16);
        assert_eq!(
            open::<String>(&random_secret(), room, "b", &sealed, &mut fresh),
            None
        );
        // Wrong room (AAD mismatch).
        assert_eq!(open::<String>(&key, "room-2", "b", &sealed, &mut fresh), None);
        // Reflected back to the sender, or delivered to someone else.
        assert_eq!(open::<String>(&key, room, "a", &sealed, &mut fresh), None);
        assert_eq!(open::<String>(&key, room, "c", &sealed, &mut fresh), None);
    }

    #[test]
    fn rejects_expired_timestamp() {
        let key = random_secret();
        let room = "room-1";
        let plaintext = serde_json::to_vec(&Plaintext {
            from: "a".to_owned(),
            to: "b".to_owned(),
            ts: unix_timestamp().saturating_sub(MAX_MESSAGE_AGE_SECS + 10),
            body: serde_json::to_string(&"hello").unwrap(),
        })
        .unwrap();
        let nonce = [7u8; 12];
        let aead_key = derive_bytes(&key, &["aead"]);
        let ciphertext = ChaCha20Poly1305::new(&aead_key.into())
            .encrypt(
                &nonce.into(),
                Payload {
                    msg: &plaintext,
                    aad: room.as_bytes(),
                },
            )
            .unwrap();
        let sealed = serde_json::to_string(&Envelope {
            nonce: base64::encode(nonce),
            ciphertext: base64::encode(ciphertext),
        })
        .unwrap();
        let mut cache = NonceCache::new(16);
        assert_eq!(open::<String>(&key, room, "b", &sealed, &mut cache), None);
    }

    #[test]
    fn parts_cannot_be_shifted() {
        let key = random_secret();
        assert_ne!(derive(&key, &["ab", "c"]), derive(&key, &["a", "bc"]));
    }
}
