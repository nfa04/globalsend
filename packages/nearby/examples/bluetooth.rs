//! Runs Bluetooth for a while and prints what works and which links appear.
//! `cargo run -p localsend-nearby --example bluetooth`

use localsend_nearby::ble::{self, Hub, Status};
use std::time::Duration;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (hub, mut links, commands) = Hub::new();
    let (status, mut changes) = tokio::sync::watch::channel(Status::default());
    let seconds = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(15);
    let watching = async {
        loop {
            tokio::select! {
                Ok(()) = changes.changed() => println!("{:?}", *changes.borrow()),
                Some(link) = links.recv() => println!("link: {:?}, packets of {}", link.role, link.max_packet),
            }
        }
    };
    tokio::select! {
        _ = ble::run(hub, commands, status) => println!("Bluetooth stopped"),
        _ = watching => {}
        _ = tokio::time::sleep(Duration::from_secs(seconds)) => {}
    }
}
