//! WebSocket connection to the rendezvous server.

use crate::webrtc::rooms::{RoomClientMessage, RoomServerMessage};
use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::tungstenite::{Bytes, Message};
use tokio_util::task::AbortOnDropHandle;

const PING_INTERVAL: Duration = Duration::from_secs(30);

/// Without any traffic (the server answers pings) the connection is dead.
const IDLE_TIMEOUT: Duration = Duration::from_secs(75);

const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);

const MAX_MESSAGE_SIZE: usize = 64 * 1024;

pub(crate) struct RoomSocket {
    tx: Option<mpsc::UnboundedSender<RoomClientMessage>>,

    /// Closed when the connection is lost.
    pub rx: mpsc::UnboundedReceiver<RoomServerMessage>,

    writer: Option<tokio::task::JoinHandle<()>>,
    _reader: AbortOnDropHandle<()>,
}

impl Drop for RoomSocket {
    fn drop(&mut self) {
        if let Some(writer) = self.writer.take() {
            writer.abort();
        }
    }
}

impl RoomSocket {
    /// `server` is the base URL, e.g. `wss://example.com` or `ws://192.168.1.2:3000`.
    pub async fn connect(server: &str) -> Result<Self> {
        // Only fails if a provider is already installed.
        let _ = rustls::crypto::ring::default_provider().install_default();

        let url = format!("{}/v1/rooms", server.trim_end_matches('/'));
        let config = WebSocketConfig::default().max_message_size(Some(MAX_MESSAGE_SIZE));
        let (stream, _) = tokio::time::timeout(
            CONNECT_TIMEOUT,
            tokio_tungstenite::connect_async_with_config(&url, Some(config), false),
        )
        .await
        .context("Timed out connecting to the server")?
        .with_context(|| format!("Could not connect to {url}"))?;
        let (mut sink, mut stream) = stream.split();

        let (tx, mut send_rx) = mpsc::unbounded_channel::<RoomClientMessage>();
        let writer = tokio::spawn(async move {
            let mut ping =
                tokio::time::interval_at(tokio::time::Instant::now() + PING_INTERVAL, PING_INTERVAL);
            loop {
                let message = tokio::select! {
                    message = send_rx.recv() => match message {
                        Some(message) => Message::Text(
                            serde_json::to_string(&message).expect("Failed to serialize").into(),
                        ),
                        None => break,
                    },
                    _ = ping.tick() => Message::Ping(Bytes::new()),
                };
                if sink.send(message).await.is_err() {
                    return;
                }
            }
            let _ = sink.close().await;
        });

        let (receive_tx, rx) = mpsc::unbounded_channel();
        let reader = tokio::spawn(async move {
            while let Ok(Some(Ok(message))) =
                tokio::time::timeout(IDLE_TIMEOUT, stream.next()).await
            {
                let Message::Text(text) = message else {
                    continue;
                };
                match serde_json::from_str(&text) {
                    Ok(message) => {
                        if receive_tx.send(message).is_err() {
                            break;
                        }
                    }
                    Err(e) => tracing::warn!("Unexpected message from the server: {e}"),
                }
            }
        });

        Ok(Self {
            tx: Some(tx),
            rx,
            writer: Some(writer),
            _reader: AbortOnDropHandle::new(reader),
        })
    }

    pub fn send(&self, message: RoomClientMessage) {
        // A lost connection is reported through `rx`.
        if let Some(tx) = &self.tx {
            let _ = tx.send(message);
        }
    }

    /// Sends what is still queued, then closes the connection.
    pub async fn close(mut self) {
        drop(self.tx.take());
        if let Some(writer) = self.writer.take() {
            let abort_handle = writer.abort_handle();
            if tokio::time::timeout(Duration::from_secs(5), writer)
                .await
                .is_err()
            {
                abort_handle.abort();
            }
        }
    }
}
