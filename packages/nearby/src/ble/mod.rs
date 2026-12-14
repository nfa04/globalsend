//! Every device looks for others (central) and is visible to them (peripheral).

mod hub;

pub use hub::{Command, Hub};

#[cfg(any(windows, target_vendor = "apple"))]
mod desktop;
#[cfg(target_os = "linux")]
mod linux;

use uuid::Uuid;

pub const SERVICE_UUID: Uuid = Uuid::from_u128(0x7a2c9d14_5e3b_4f8a_9c61_2b0e6d4a8f37);
/// Written by the central.
pub const TO_PERIPHERAL_UUID: Uuid = Uuid::from_u128(0x7a2c9d14_5e3b_4f8a_9c61_2b0e6d4a8f38);
/// Notified by the peripheral.
pub const FROM_PERIPHERAL_UUID: Uuid = Uuid::from_u128(0x7a2c9d14_5e3b_4f8a_9c61_2b0e6d4a8f39);

/// Whether this crate drives Bluetooth here. On Android the app does it and reports to a [Hub].
pub const BUILT_IN: bool = cfg!(any(target_os = "linux", windows, target_vendor = "apple"));

/// What of Bluetooth works.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// Looking for other devices.
    pub scanning: bool,
    /// Visible to other devices.
    pub visible: bool,
    /// Why one of the two does not work.
    pub problem: Option<String>,
}

/// Runs Bluetooth until the task is dropped, reporting to `hub`.
pub async fn run(
    hub: Hub,
    commands: tokio::sync::mpsc::Receiver<Command>,
    status: tokio::sync::watch::Sender<Status>,
) {
    #[cfg(target_os = "linux")]
    linux::run(hub, commands, status).await;
    #[cfg(any(windows, target_vendor = "apple"))]
    desktop::run(hub, commands, status).await;
    #[cfg(not(any(target_os = "linux", windows, target_vendor = "apple")))]
    {
        let _ = (hub, commands);
        status.send_replace(Status {
            problem: Some("Bluetooth is handled by the app".to_owned()),
            ..Status::default()
        });
    }
}
