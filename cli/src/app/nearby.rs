//! The devices in Bluetooth range in the interactive mode: they get a hotkey like
//! the others, sending to one connects to it first, and their requests to connect
//! are answered with Y/N.

use super::App;
use crate::nearby::{CliNearby, NearbyEvent, at_address};
use crate::sanitize;
use crate::slots::slot_label;
use crate::ui::Category;
use localsend::nearby::hotspot::{Credentials, Hosted};
use localsend::nearby::{NearbyInfo, Phase, State};
use qrcode::render::unicode::Dense1x2;
use qrcode::{EcLevel, QrCode};
use std::collections::HashSet;
use std::path::PathBuf;
use tokio::sync::oneshot;

/// The hotspot turned on with H.
#[derive(Default, PartialEq)]
enum OwnHotspot {
    #[default]
    Off,
    Starting,
    On,
}

#[derive(Default)]
pub(super) struct Nearby {
    hotspot: OwnHotspot,

    /// `None` before [App::start_nearby], and when it failed.
    handle: Option<CliNearby>,

    /// The state the user was told about.
    known: State,

    /// A request to connect which waits for Y or N.
    pub(super) confirm: Option<oneshot::Sender<bool>>,

    /// The files to send once a device is connected.
    waiting: Option<(String, Vec<PathBuf>)>,

    problem: Option<String>,
}

impl App {
    /// Without `bluetooth`, only the hotspot can be used.
    pub(super) fn start_nearby(&mut self, bluetooth: bool) {
        match CliNearby::start(
            self.storage.identity.clone(),
            self.discovery.clone(),
            self.events_tx.clone(),
            bluetooth,
        ) {
            Ok(handle) => self.nearby.handle = Some(handle),
            Err(e) => self
                .ui
                .log(Category::Discovery, &format!("Bluetooth: {e:#}")),
        }
    }

    /// Turns the hotspot for other devices on or off.
    pub(super) fn toggle_hotspot(&mut self) {
        let Some(handle) = &self.nearby.handle else {
            return;
        };
        match self.nearby.hotspot {
            OwnHotspot::Off => {
                handle.host();
                self.nearby.hotspot = OwnHotspot::Starting;
                self.ui.log(Category::Discovery, "Creating a hotspot...");
            }
            OwnHotspot::Starting => {}
            OwnHotspot::On => {
                handle.stop_hosting();
                self.nearby.hotspot = OwnHotspot::Off;
                self.ui.log(Category::Discovery, "Hotspot stopped");
            }
        }
    }

    pub(super) async fn stop_nearby(&mut self) {
        if let Some(handle) = self.nearby.handle.take() {
            handle.shutdown().await;
        }
    }

    /// The device in Bluetooth range with that fingerprint.
    pub(super) fn nearby_peer(&self, fingerprint: &str) -> Option<NearbyInfo> {
        self.nearby.known.peers.get(fingerprint).cloned()
    }

    pub(super) fn nearby_peers(&self) -> impl Iterator<Item = &NearbyInfo> {
        self.nearby.known.peers.values()
    }

    /// Sends once the device is connected.
    pub(super) fn send_nearby(&mut self, fingerprint: &str, picked: Vec<PathBuf>) {
        let Some(peer) = self.nearby_peer(fingerprint) else {
            return;
        };
        if self.send.is_some() || self.nearby.waiting.is_some() {
            self.ui.log(Category::Send, "A send is already in progress");
            return;
        }
        let Some(handle) = &self.nearby.handle else {
            return;
        };
        handle.connect(fingerprint.to_string());
        self.nearby.waiting = Some((fingerprint.to_string(), picked));
        self.ui.log(
            Category::Send,
            &format!("{}: Connecting...", sanitize::single_line(&peer.alias)),
        );
    }

    /// Returns `true` when the application should quit.
    pub(super) fn handle_nearby_event(&mut self, event: NearbyEvent) -> bool {
        match event {
            NearbyEvent::State(state) => self.handle_nearby_state(state),
            NearbyEvent::Status(status) => {
                if let Some(problem) = status.problem
                    && self.nearby.problem.as_ref() != Some(&problem)
                {
                    self.ui.log(
                        Category::Discovery,
                        &format!("Bluetooth: {}", sanitize::single_line(&problem)),
                    );
                    self.nearby.problem = Some(problem);
                }
            }
            NearbyEvent::Confirm { alias, answer } => {
                if self.has_pending_prompt() {
                    let _ = answer.send(false);
                    self.ui.log(
                        Category::Receive,
                        &format!(
                            "{}: Declined, another request is waiting",
                            sanitize::single_line(&alias)
                        ),
                    );
                } else {
                    self.nearby.confirm = Some(answer);
                    self.ui.log(
                        Category::Receive,
                        &format!(
                            "{}: Wants to connect directly to send files. Accept? [Y]es [N]o",
                            sanitize::single_line(&alias)
                        ),
                    );
                }
            }
            NearbyEvent::Hotspot(Ok(hosted)) => {
                self.nearby.hotspot = OwnHotspot::On;
                self.ui.log_plain(&hotspot_text(&hosted));
            }
            NearbyEvent::Hotspot(Err(reason)) => {
                self.nearby.hotspot = OwnHotspot::Off;
                self.ui.log(
                    Category::Discovery,
                    &format!(
                        "Could not create a hotspot ({}). Turn on the one of your system instead.",
                        sanitize::single_line(&reason)
                    ),
                );
            }
            NearbyEvent::Connected {
                fingerprint,
                result,
            } => {
                let Some((_, picked)) = self
                    .nearby
                    .waiting
                    .take_if(|(waiting, _)| *waiting == fingerprint)
                else {
                    return false;
                };
                let sent = match result {
                    Ok(host) => match at_address(&self.discovery, &fingerprint, &host) {
                        Some(device) => {
                            self.start_send_to(device, picked);
                            self.send.is_some()
                        }
                        None => {
                            self.ui.log(
                                Category::Send,
                                &format!("Connected to {host}, but could not find the device in discovery"),
                            );
                            false
                        }
                    },
                    Err(reason) => {
                        self.ui.log(Category::Send, &sanitize::single_line(&reason));
                        false
                    }
                };
                // In `send` mode the transfer is the whole program.
                if !sent && !self.preselected.is_empty() {
                    self.exit_error = Some(anyhow::anyhow!("Could not connect"));
                    return true;
                }
            }
        }
        false
    }

    fn handle_nearby_state(&mut self, state: State) {
        let previous = std::mem::replace(&mut self.nearby.known, state.clone());
        for (fingerprint, peer) in &state.peers {
            if previous.peers.contains_key(fingerprint) {
                continue;
            }
            let slot = self.slots.assign(fingerprint);
            // Devices on the network are logged by the discovery.
            if self.discovery.device_by_fingerprint(fingerprint).is_none() {
                self.ui.log(
                    Category::Discovery,
                    &format!(
                        "[{}] {} (Bluetooth)",
                        slot_label(slot),
                        sanitize::single_line(&peer.alias)
                    ),
                );
            }
        }

        match (&previous.connection, &state.connection) {
            (before, Some(now))
                if now.phase == Phase::Connected
                    && before.as_ref().map(|c| c.phase) != Some(Phase::Connected) =>
            {
                self.ui.log(
                    Category::Discovery,
                    &format!("{}: Connected", sanitize::single_line(&now.alias)),
                );
            }
            (Some(before), None) => {
                if before.phase == Phase::Connected {
                    self.ui.log(
                        Category::Discovery,
                        &format!("{}: Disconnected", sanitize::single_line(&before.alias)),
                    );
                }
                // A request which was withdrawn cannot be answered anymore.
                self.nearby.confirm = None;
            }
            _ => {}
        }
    }

    /// Answers a pending request to connect; `false` if there is none.
    pub(super) fn answer_nearby(&mut self, accept: bool) -> bool {
        match self.nearby.confirm.take() {
            Some(answer) => {
                let _ = answer.send(accept);
                true
            }
            None => false,
        }
    }

    /// Ctrl+C: declines a request and gives up a connection being set up.
    pub(super) fn cancel_nearby(&mut self) -> bool {
        let declined = self.answer_nearby(false);
        let waiting = self.nearby.waiting.take().is_some();
        if waiting && let Some(handle) = &self.nearby.handle {
            handle.cancel();
        }
        declined || waiting
    }

    /// The connection to a device stays as long as something is transferred.
    pub(super) fn track_nearby_transfers(&mut self) {
        let Some(handle) = &self.nearby.handle else {
            return;
        };
        let mut active = HashSet::new();
        if let Some(send) = &self.send {
            active.insert(send.fingerprint.clone());
        }
        if let Some(pending) = &self.pending {
            active.insert(pending.sender.fingerprint.clone());
        }
        if let Some(receive) = &self.receive {
            active.insert(receive.sender.fingerprint.clone());
        }
        handle.set_active(active);
    }
}

/// What the other device needs to join, also as a QR code for its camera.
fn hotspot_text(hosted: &Hosted) -> String {
    let Credentials { ssid, password } = &hosted.credentials;
    let ssid_line = sanitize::single_line(ssid);
    let password_line = sanitize::single_line(password);
    let mut text = format!("\nHotspot:  {ssid_line}\nPassword: {password_line}\n");
    if let Ok(code) = QrCode::with_error_correction_level(wifi_code(ssid, password), EcLevel::L) {
        let qr = code.render::<Dense1x2>().quiet_zone(false).build();
        text.push_str(&format!("\n{qr}\n"));
    }
    if let Some(command) = &hosted.firewall_command {
        let command = sanitize::single_line(command);
        text.push_str(&format!(
            "\nThe firewall blocks the other device. Run:\n{command}\n"
        ));
    }
    text.push_str("\nJoin it with the other device. Press H to stop it.\n");
    text
}

/// The QR code format phone cameras understand.
fn wifi_code(ssid: &str, password: &str) -> String {
    let escape = |value: &str| {
        value
            .chars()
            .flat_map(|c| {
                let special = matches!(c, '\\' | ';' | ',' | ':' | '"');
                special.then_some('\\').into_iter().chain([c])
            })
            .collect::<String>()
    };
    let security = if password.is_empty() { "nopass" } else { "WPA" };
    format!(
        "WIFI:T:{security};S:{};P:{};;",
        escape(ssid),
        escape(password)
    )
}

#[cfg(test)]
mod tests {
    use super::wifi_code;

    #[test]
    fn escapes_the_wifi_code() {
        assert_eq!(
            wifi_code("My;Net", "a:b\\c"),
            "WIFI:T:WPA;S:My\\;Net;P:a\\:b\\\\c;;"
        );
        assert_eq!(wifi_code("Open", ""), "WIFI:T:nopass;S:Open;P:;;");
    }
}
