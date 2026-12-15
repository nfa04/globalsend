//! Turns what a Bluetooth stack reports into links.

use crate::link::{Packet, RawLink, Role, starts_handshake};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, oneshot};

/// Something the Bluetooth stack has to do.
pub enum Command {
    /// Write to the peripheral of the central link `id`.
    Write {
        id: String,
        data: Vec<u8>,
        done: oneshot::Sender<bool>,
    },
    /// Notify the subscribed centrals.
    Notify {
        data: Vec<u8>,
        done: oneshot::Sender<bool>,
    },
}

const MAX_LINKS: usize = 16;
const INCOMING_CAPACITY: usize = 64;

#[derive(Default)]
struct Links {
    centrals: HashMap<String, mpsc::Sender<Vec<u8>>>,
    peripherals: HashMap<String, mpsc::Sender<Vec<u8>>>,
}

#[derive(Clone)]
pub struct Hub {
    links: mpsc::UnboundedSender<RawLink>,
    commands: mpsc::Sender<Command>,
    open: Arc<Mutex<Links>>,
    /// Links are reported from threads of the Bluetooth stack, which have no runtime.
    runtime: tokio::runtime::Handle,
}

impl Hub {
    /// Returns the hub, the links it finds and what the Bluetooth stack has to do.
    /// Must be called within a Tokio runtime.
    pub fn new() -> (
        Hub,
        mpsc::UnboundedReceiver<RawLink>,
        mpsc::Receiver<Command>,
    ) {
        let (links, links_rx) = mpsc::unbounded_channel();
        let (commands, commands_rx) = mpsc::channel(16);
        let hub = Hub {
            links,
            commands,
            open: Arc::default(),
            runtime: tokio::runtime::Handle::current(),
        };
        (hub, links_rx, commands_rx)
    }

    /// This device connected to the peripheral `id`.
    pub fn central_opened(&self, id: &str, max_packet: usize) {
        let mut open = self.open.lock().unwrap_or_else(|e| e.into_inner());
        if !open.centrals.contains_key(id) && open.centrals.len() >= MAX_LINKS {
            return;
        }
        let incoming = self.open(id, Role::Central, max_packet);
        open.centrals.insert(id.to_owned(), incoming);
    }

    pub fn central_received(&self, id: &str, data: Vec<u8>) {
        if let Some(link) = self
            .open
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .centrals
            .get(id)
        {
            let _ = link.try_send(data);
        }
    }

    pub fn central_closed(&self, id: &str) {
        self.open
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .centrals
            .remove(id);
    }

    /// The central `client` wrote to this device.
    pub fn peripheral_received(&self, client: &str, data: Vec<u8>) {
        let mut open = self.open.lock().unwrap_or_else(|e| e.into_inner());
        if starts_handshake(&data) {
            if !open.peripherals.contains_key(client) && open.peripherals.len() >= MAX_LINKS {
                return;
            }
            let incoming = self.open(client, Role::Peripheral, 0);
            let _ = incoming.try_send(data);
            open.peripherals.insert(client.to_owned(), incoming);
        } else if let Some(link) = open.peripherals.get(client) {
            let _ = link.try_send(data);
        }
    }

    pub fn peripheral_closed(&self, client: &str) {
        self.open
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .peripherals
            .remove(client);
    }

    /// The centrals which currently have a link.
    pub fn clients(&self) -> Vec<String> {
        self.open
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .peripherals
            .keys()
            .cloned()
            .collect()
    }

    /// Bluetooth was turned off.
    pub fn close_all(&self) {
        *self.open.lock().unwrap_or_else(|e| e.into_inner()) = Links::default();
    }

    fn open(&self, id: &str, role: Role, max_packet: usize) -> mpsc::Sender<Vec<u8>> {
        let (incoming_tx, incoming) = mpsc::channel(INCOMING_CAPACITY);
        let (outgoing, mut outgoing_rx) = mpsc::channel::<Packet>(1);
        let commands = self.commands.clone();
        let id = id.to_owned();
        self.runtime.spawn(async move {
            while let Some(Packet { data, done }) = outgoing_rx.recv().await {
                let command = match role {
                    Role::Central => Command::Write {
                        id: id.clone(),
                        data,
                        done,
                    },
                    Role::Peripheral => Command::Notify { data, done },
                };
                if commands.send(command).await.is_err() {
                    break;
                }
            }
        });
        let _ = self.links.send(RawLink {
            role,
            max_packet,
            incoming,
            outgoing,
        });
        incoming_tx
    }
}
