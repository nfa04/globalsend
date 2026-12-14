//! Coupled devices ("My devices") that share files over WebRTC.
//!
//! Two devices are coupled once through [pairing] and share a secret key from
//! then on. A [node] uses one rendezvous room per coupled device to see whether
//! it is online and to exchange the WebRTC offer and answer. Those messages are
//! authenticated with the key, which covers the DTLS certificate fingerprint in
//! the SDP, so the server cannot put itself in the middle of a transfer.
//!
//! Nothing is stored here: the application keeps the [Peer] list.

mod keys;
pub mod node;
pub mod pairing;
mod socket;

use serde::{Deserialize, Serialize};

/// A coupled device.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Peer {
    pub id: String,
    pub name: String,

    /// The secret shared with this device (base64).
    pub key: String,
}

pub use crate::webrtc::webrtc::IceServer;
