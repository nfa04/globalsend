//! Key derivation and authenticated messages.

use crate::util::base64;
use hmac::{Hmac, KeyInit, Mac};
use rand::Rng;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

pub(crate) fn random_secret() -> [u8; 32] {
    let mut secret = [0; 32];
    rand::rng().fill_bytes(&mut secret);
    secret
}

/// Every part is length prefixed, so parts cannot be shifted into each other.
fn mac(key: &[u8], parts: &[&str]) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    for part in parts {
        mac.update(&(part.len() as u64).to_le_bytes());
        mac.update(part.as_bytes());
    }
    mac
}

pub(crate) fn derive(key: &[u8], parts: &[&str]) -> String {
    base64::encode(mac(key, parts).finalize().into_bytes())
}

#[derive(Deserialize, Serialize)]
struct Envelope {
    from: String,
    to: String,
    body: String,
    mac: String,
}

pub(crate) fn seal<T: Serialize>(key: &[u8], from: &str, to: &str, message: &T) -> String {
    let body = serde_json::to_string(message).expect("Failed to serialize message");
    let mac = derive(key, &["message", from, to, &body]);
    serde_json::to_string(&Envelope {
        from: from.to_owned(),
        to: to.to_owned(),
        body,
        mac,
    })
    .expect("Failed to serialize envelope")
}

/// Returns the sender and the message if `data` was sealed with `key` for `to`.
pub(crate) fn open<T: DeserializeOwned>(key: &[u8], to: &str, data: &str) -> Option<(String, T)> {
    let envelope: Envelope = serde_json::from_str(data).ok()?;
    if envelope.to != to || envelope.from == to {
        return None;
    }
    let tag = base64::decode(&envelope.mac).ok()?;
    mac(
        key,
        &["message", &envelope.from, &envelope.to, &envelope.body],
    )
    .verify_slice(&tag)
    .ok()?;
    Some((envelope.from, serde_json::from_str(&envelope.body).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_only_untampered_messages_for_the_recipient() {
        let key = random_secret();
        let sealed = seal(&key, "a", "b", &"hello");

        assert_eq!(
            open::<String>(&key, "b", &sealed),
            Some(("a".to_owned(), "hello".to_owned()))
        );
        assert_eq!(open::<String>(&random_secret(), "b", &sealed), None);
        // Reflected back to the sender, or delivered to someone else.
        assert_eq!(open::<String>(&key, "a", &sealed), None);
        assert_eq!(open::<String>(&key, "c", &sealed), None);
        let tampered = sealed.replace("hello", "jello");
        assert_eq!(open::<String>(&key, "b", &tampered), None);
    }

    #[test]
    fn parts_cannot_be_shifted() {
        let key = random_secret();
        assert_ne!(derive(&key, &["ab", "c"]), derive(&key, &["a", "bc"]));
    }
}
