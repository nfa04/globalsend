//! Finds devices in Bluetooth range and connects them through a hotspot when they do not
//! share a network. Used by the app and the CLI.
//!
//! The device that wants to send asks over Bluetooth. Once the other user agrees, one of the two
//! creates a hotspot, the other one joins it, and it is removed again after the transfer.

pub mod ble;
pub mod hotspot;
pub mod link;
mod session;

pub use session::{Connection, Nearby, Phase, State};

use serde::{Deserialize, Serialize};

/// What two devices tell each other over Bluetooth.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NearbyInfo {
    pub fingerprint: String,
    pub alias: String,
    #[serde(default)]
    pub device_model: Option<String>,
    /// `mobile`, `desktop`, `web`, `headless` or `server`.
    pub device_type: String,
    pub port: u16,
    pub https: bool,
    /// Whether this device can create a hotspot.
    pub can_host: bool,
    /// Whether this device can create a hotspot without dropping its existing Wi-Fi.
    #[serde(default)]
    pub concurrent_host: bool,
    /// The addresses on the networks the device is currently connected to.
    #[serde(default)]
    pub ips: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorKind {
    /// The other user said no, or did not answer.
    Declined,
    /// Connected to someone else.
    Busy,
    /// Out of Bluetooth range.
    Lost,
    /// Neither device can create a hotspot.
    NoHost,
    PermissionDenied,
    Hotspot,
    /// The hotspot is there, but the devices do not reach each other over it.
    Unreachable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub detail: Option<String>,
}

impl Error {
    pub fn new(kind: ErrorKind) -> Self {
        Self { kind, detail: None }
    }

    pub fn with(kind: ErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: Some(detail.into()),
        }
    }
}

impl From<ErrorKind> for Error {
    fn from(kind: ErrorKind) -> Self {
        Self::new(kind)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self.kind {
            ErrorKind::Declined => "The other device declined",
            ErrorKind::Busy => "The other device is busy",
            ErrorKind::Lost => "The other device is out of range",
            ErrorKind::NoHost => "Neither device can create a hotspot",
            ErrorKind::PermissionDenied => "Not allowed to change the network",
            ErrorKind::Hotspot => "The hotspot did not work",
            ErrorKind::Unreachable => "The devices do not reach each other over the hotspot",
        })?;
        match &self.detail {
            Some(detail) => write!(f, ": {detail}"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for Error {}

/// How a device proves its identity: a signature made with the key of its certificate.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Proof {
    pub certificate: String,
    pub signature: String,
}

/// The certificate this device is known by.
pub trait Identity: Send + Sync + 'static {
    fn prove(&self, message: &[u8]) -> Option<Proof>;

    /// Returns the fingerprint of the certificate if `proof` is a valid signature of `message`.
    fn verify(&self, proof: &Proof, message: &[u8]) -> Option<String>;
}

/// What connecting to a nearby device needs from the program using this.
#[async_trait::async_trait]
pub trait Host: Send + Sync + 'static {
    /// This device, including its current addresses.
    async fn info(&self) -> NearbyInfo;

    async fn local_ips(&self) -> Vec<String>;

    /// Tries once to reach `peer` on one of `ips`, returning the one that answers.
    async fn probe(&self, peer: &NearbyInfo, ips: &[String]) -> Option<String>;

    /// Asks the user whether `peer` may connect.
    async fn confirm(&self, peer: &NearbyInfo) -> bool;

    async fn transfer_active(&self, fingerprint: &str) -> bool;

    /// A hotspot was removed or left.
    async fn network_changed(&self);
}
