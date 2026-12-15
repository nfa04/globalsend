use crate::crypto;
use crate::crypto::token::{SigningTokenKey, VerifyingTokenKey};
use crate::model::transfer::FileDto;
use crate::util::base64;
use anyhow::Result;
use bytes::{Bytes, BytesMut};
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::io::{Read, Write};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::CancellationToken;
use tokio_util::task::AbortOnDropHandle;
use uuid::Uuid;
use webrtc::api::APIBuilder;
use webrtc::data_channel::data_channel_init::RTCDataChannelInit;
use webrtc::data_channel::data_channel_message::DataChannelMessage;
use webrtc::data_channel::RTCDataChannel;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::peer_connection::RTCPeerConnection;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(45);

/// Nonce message exchanged by both peers
/// starting with the sending peer.
#[derive(Debug, Deserialize, Serialize)]
struct RTCNonceMessage {
    /// Nonce to be used to hash in combination with the public key.
    /// Encoded in base64 (url-safe without padding).
    nonce: String,
}

/// Sending peer sends the token.
#[derive(Debug, Deserialize, Serialize)]
struct RTCTokenRequest {
    /// Token using the received nonce and the public key.
    /// HASH_METHOD.HASH.SIGN_METHOD.SIGN
    token: String,
}

/// Receiving peer sends the token as well but
/// also the status for the next step.
/// After this step, the sending peer may close the connection due to `InvalidSignature`.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
enum RTCTokenResponse {
    Ok { token: String },
    PinRequired { token: String },
    InvalidSignature,
}

/// This struct is used by both sender and receiver.
/// (1) The sender tries to resolve PIN first, waiting for `RTCPinReceivingResponse`.
/// (2) The receiver tries to resolve PIN, waiting for `RTCPinSendingResponse`.
///
/// This step may be skipped by the sending peer if `RTCInitResponse` is `Ok`.
/// In this case, the sending peer sends the `RTCPinSendingResponse` right away.
#[derive(Debug, Deserialize, Serialize)]
struct RTCPinMessage {
    pin: String,
}

/// Response to the PIN message by the receiving peer.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
enum RTCPinReceivingResponse {
    Ok,
    PinRequired,
    TooManyAttempts,
}

/// Response to the PIN message by the sending peer.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
enum RTCPinSendingResponse {
    Ok { files: Vec<FileDto> },
    PinRequired,
    TooManyAttempts,
}

/// Sent by receiving peer after receiving `RTCPinSendingResponse::Ok`.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
enum RTCFileListResponse {
    Ok {
        files: HashMap<String, String>,
    },
    Pair {
        #[serde(rename = "publicKey")]
        public_key: String,
    },
    Declined,
    InvalidSignature,
}

/// Pair response by the sending peer.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
enum RTCPairResponse {
    Ok {
        #[serde(rename = "publicKey")]
        public_key: String,
    },
    PairDeclined,
    InvalidSignature,
}

#[derive(Debug)]
pub struct RTCFile {
    pub file_id: String,
    pub binary_rx: mpsc::Receiver<Bytes>,
}

#[derive(Debug)]
struct RTCFileState {
    file_id: String,
    size: u64,
    received: u64,
    binary_tx: mpsc::Sender<Bytes>,
}

#[derive(Debug, Deserialize, Serialize)]
struct RTCSendFileHeaderRequest {
    pub id: String,
    pub token: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RTCSendFileResponse {
    pub id: String,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum RTCStatus {
    /// Received remote SDP offer/answer. Ready to start P2P connection.
    SdpExchanged,

    /// Opened data channel. Ready to further communication.
    Connected,

    /// PIN is required to proceed.
    PinRequired,

    /// Too many attempts. Connection is closed.
    TooManyAttempts,

    /// Declined by the receiving peer.
    Declined,

    /// Files are being sent.
    Sending,

    /// Data channel closed. Connection is closed.
    Finished,

    /// Error occurred. Connection is closed.
    Error(String),
}

#[derive(Debug, Eq, PartialEq)]
pub struct PinConfig {
    pub pin: String,
    pub max_tries: u8,
}

const CHANNEL_LABEL: &str = "data";

/// Bytes queued on the data channel before the sender pauses reading the file.
const MAX_BUFFERED_AMOUNT: usize = 1024 * 1024;

/// How long the other side may take to close the connection after the last message.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

/// A STUN or TURN server. `username` and `credential` are only used by TURN.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct IceServer {
    pub urls: Vec<String>,
    pub username: String,
    pub credential: String,
}

pub async fn send_offer(
    ice_servers: Vec<IceServer>,
    offer_tx: oneshot::Sender<String>,
    answer_rx: oneshot::Receiver<String>,
    signing_key: SigningTokenKey,
    expecting_public_key: Option<Box<dyn VerifyingTokenKey + Send>>,
    pin: Option<PinConfig>,
    files: Vec<FileDto>,
    status_tx: mpsc::Sender<RTCStatus>,
    selected_files_tx: oneshot::Sender<HashSet<String>>,
    result_tx: mpsc::Sender<RTCSendFileResponse>,
    pin_tx: mpsc::Sender<oneshot::Sender<String>>,
    pair_tx: oneshot::Sender<oneshot::Sender<bool>>,
    mut sending_rx: mpsc::Receiver<RTCFile>,
    cancel: CancellationToken,
) -> Result<()> {
    let (peer_connection, closed) = create_peer_connection(ice_servers).await?;
    let session = async {
        let data_channel = peer_connection
            .create_data_channel(
                CHANNEL_LABEL,
                Some(RTCDataChannelInit {
                    ordered: Some(true),
                    max_packet_life_time: None,
                    max_retransmits: None,
                    protocol: None,
                    negotiated: None,
                }),
            )
            .await?;

        let (connected_tx, mut connected_rx) = mpsc::channel::<()>(1);
        data_channel.on_open(Box::new(move || {
            Box::pin(async move {
                let _ = connected_tx.send(()).await;
            })
        }));

        let mut receive_rx = to_receive_stream(&data_channel, 16);
        close_on_channel_close(&data_channel, &closed);

        let send_task = {
            let data_channel = Arc::clone(&data_channel);
            let status_tx = status_tx.clone();
            AbortOnDropHandle::new(tokio::spawn(async move {
                tokio::time::timeout(CONNECT_TIMEOUT, connected_rx.recv())
                    .await
                    .map_err(|_| anyhow::anyhow!("Timed out waiting for data channel"))?
                    .ok_or_else(|| anyhow::anyhow!("Data channel not opened"))?;

                wait_buffer_empty(&data_channel).await;

                tracing::debug!("Data channel opened. Exchanging nonce...");

                // Nonce exchange
                let nonce = {
                    let mut local_nonce = crypto::nonce::generate_nonce();
                    data_channel
                        .send_text(&serde_json::to_string(&RTCNonceMessage {
                            nonce: base64::encode(&local_nonce),
                        })?)
                        .await
                        .map_err(|e| anyhow::anyhow!("Failed to send nonce: {e}"))?;

                    let mut remote_nonce = receive_nonce(&mut receive_rx).await?;

                    // Final nonce: sender_nonce || receiver_nonce
                    local_nonce.append(&mut remote_nonce);
                    local_nonce
                };

                tracing::debug!("Nonce exchanged. Exchanging token...");

                // Token exchange
                let local_token = crypto::token::generate_token_nonce(&signing_key, &nonce)
                    .map_err(|e| anyhow::anyhow!("Failed to generate token: {e}"))?;

                data_channel
                    .send_text(&serde_json::to_string(&RTCTokenRequest {
                        token: local_token,
                    })?)
                    .await
                    .map_err(|e| anyhow::anyhow!("Failed to send token: {e}"))?;

                let token_response: RTCTokenResponse = match receive_rx.recv().await {
                    Some(msg) => {
                        if !msg.is_string {
                            return Err(anyhow::anyhow!("Expected string message"));
                        }

                        serde_json::from_slice(&msg.data)?
                    }
                    None => {
                        return Err(anyhow::anyhow!("Failed to receive token response"));
                    }
                };

                let remote_token = match &token_response {
                    RTCTokenResponse::Ok { token } | RTCTokenResponse::PinRequired { token } => {
                        if let Some(expecting_public_key) = expecting_public_key {
                            if !crypto::token::verify_token_nonce(
                                &*expecting_public_key,
                                token,
                                &nonce,
                            ) {
                                return Err(anyhow::anyhow!("Invalid token signature or nonce"));
                            }
                        }
                        token.to_owned()
                    }
                    RTCTokenResponse::InvalidSignature => {
                        return Err(anyhow::anyhow!(
                            "Invalid token signature from receiving peer"
                        ));
                    }
                };

                tracing::debug!("Tokens exchanged.");

                if let RTCTokenResponse::PinRequired { .. } = token_response {
                    tracing::debug!("PIN challenge by receiver... (I need to send correct PIN)");
                    handle_pin::<()>(
                        &data_channel,
                        &status_tx,
                        &pin_tx,
                        &mut receive_rx,
                        false,
                        |data| {
                            let Ok(pin_res) =
                                serde_json::from_slice::<RTCPinReceivingResponse>(&data)
                            else {
                                return ChallengePinResult::ParseError(anyhow::anyhow!(
                                    "Failed to parse pin response"
                                ));
                            };

                            match pin_res {
                                RTCPinReceivingResponse::Ok => ChallengePinResult::Ok(()),
                                RTCPinReceivingResponse::PinRequired => {
                                    ChallengePinResult::PinRequired
                                }
                                RTCPinReceivingResponse::TooManyAttempts => {
                                    ChallengePinResult::TooManyAttempts
                                }
                            }
                        },
                    )
                    .await?;

                    tracing::debug!("PIN challenge done.");
                }

                if let Some(pin) = &pin {
                    tracing::debug!(
                        "PIN challenge by sender... (I need to verify the correct PIN)"
                    );
                    verify_pin(
                        pin,
                        &data_channel,
                        &status_tx,
                        &mut receive_rx,
                        true,
                        |data_channel, result| {
                            let data_channel = Arc::clone(data_channel);
                            async move {
                                send_string_in_chunks(
                                    &data_channel,
                                    serde_json::to_string(&match result {
                                        VerifyPinResult::PinRequired => {
                                            RTCPinSendingResponse::PinRequired
                                        }
                                        VerifyPinResult::TooManyAttempts => {
                                            RTCPinSendingResponse::TooManyAttempts
                                        }
                                    })?,
                                    |data_channel, chunk| async move {
                                        data_channel.send(&chunk).await?;
                                        Ok(data_channel)
                                    },
                                )
                                .await?;

                                send_delimiter(&data_channel).await?;

                                Ok(())
                            }
                        },
                    )
                    .await?;
                }

                status_tx.send(RTCStatus::Connected).await?;

                {
                    // send file list message
                    let file_list_req =
                        serde_json::to_string(&RTCPinSendingResponse::Ok { files })?;

                    let result = send_string_in_chunks(
                        Arc::clone(&data_channel),
                        file_list_req,
                        |data_channel, chunk| async move {
                            data_channel.send(&chunk).await?;
                            Ok(data_channel)
                        },
                    )
                    .await;

                    if let Err(e) = result {
                        let _ = status_tx.try_send(RTCStatus::Error(format!(
                            "Failed to send file list message: {e}"
                        )));
                        return Err(e);
                    }

                    if let Err(e) = send_delimiter(&data_channel).await {
                        let _ = status_tx.try_send(RTCStatus::Error(format!(
                            "Failed to send file list message: {e}"
                        )));
                        return Err(e);
                    }
                }

                tracing::debug!("Sent file list message. Waiting for file tokens...");

                // Receive file tokens
                let file_list_res = {
                    let bytes = receive_string_from_chunks(&mut receive_rx).await;
                    let parsed: RTCFileListResponse =
                        serde_json::from_slice(&bytes).map_err(|e| {
                            anyhow::anyhow!("Failed to deserialize file list response: {e}")
                        })?;
                    parsed
                };

                let file_map = match file_list_res {
                    RTCFileListResponse::Ok { files } => files,
                    RTCFileListResponse::Pair { public_key } => {
                        tracing::debug!("Pair request received. Sending pair response...");
                        let signature_identifier =
                            crypto::token::extract_signature_identifier(&remote_token)
                                .ok_or(anyhow::anyhow!("Failed to extract signature identifier"))?;
                        let parsed_key =
                            crypto::token::parse_public_key(&public_key, signature_identifier)?;
                        if !crypto::token::verify_token_nonce(&*parsed_key, &remote_token, &nonce) {
                            wait_buffer_empty(&data_channel).await;
                            data_channel
                                .send_text(&serde_json::to_string(
                                    &RTCPairResponse::InvalidSignature,
                                )?)
                                .await?;
                            return Err(anyhow::anyhow!("Invalid token signature or nonce"));
                        }

                        let (pair_res_tx, pair_res_rx) = oneshot::channel::<bool>();
                        if pair_tx.send(pair_res_tx).is_err() {
                            return Err(anyhow::anyhow!("Failed to send pair response"));
                        }

                        let pair_user_response = pair_res_rx.await?;
                        if pair_user_response {
                            data_channel
                                .send_text(&serde_json::to_string(&RTCPairResponse::Ok {
                                    public_key,
                                })?)
                                .await?;
                        } else {
                            data_channel
                                .send_text(&serde_json::to_string(&RTCPairResponse::PairDeclined)?)
                                .await?;
                        }

                        let file_list_res = {
                            let bytes = receive_string_from_chunks(&mut receive_rx).await;
                            let parsed: RTCFileListResponse = serde_json::from_slice(&bytes)
                                .map_err(|e| {
                                    anyhow::anyhow!("Failed to deserialize file list response: {e}")
                                })?;
                            parsed
                        };

                        match file_list_res {
                            RTCFileListResponse::Ok { files } => files,
                            RTCFileListResponse::Declined => {
                                tracing::debug!("Declined by the receiving peer.");
                                let _ = status_tx.send(RTCStatus::Declined).await;
                                return Ok(());
                            }
                            RTCFileListResponse::InvalidSignature => {
                                let _ = status_tx
                                    .send(RTCStatus::Error(
                                        "Invalid signature (not expected)".to_owned(),
                                    ))
                                    .await;
                                return Err(anyhow::anyhow!("Invalid signature (not expected)"));
                            }
                            RTCFileListResponse::Pair { .. } => {
                                let _ = status_tx
                                    .send(RTCStatus::Error("Unexpected pair response".to_owned()))
                                    .await;
                                return Err(anyhow::anyhow!("Unexpected pair response"));
                            }
                        }
                    }
                    RTCFileListResponse::Declined => {
                        tracing::debug!("Declined by the receiving peer.");
                        let _ = status_tx.send(RTCStatus::Declined).await;
                        return Ok(());
                    }
                    RTCFileListResponse::InvalidSignature => {
                        // This is not expected because the public key is not sent yet.
                        // Likely a bug in the implementation on the receiving side.
                        let _ = status_tx
                            .send(RTCStatus::Error(
                                "Invalid signature (not expected)".to_owned(),
                            ))
                            .await;
                        return Err(anyhow::anyhow!("Invalid signature (not expected)"));
                    }
                };

                // Publish selected files
                if selected_files_tx
                    .send(file_map.keys().cloned().collect())
                    .is_err()
                {
                    let error = "Could not publish selection";
                    let _ = status_tx.send(RTCStatus::Error(error.to_owned())).await;
                    return Err(anyhow::anyhow!(error));
                }

                tracing::debug!("Received file tokens. Sending files...");
                status_tx.send(RTCStatus::Sending).await?;

                // Every sent file is answered by one response, once the receiver
                // has seen the start of the next one.
                let mut pending = 0usize;

                while let Some(message) = sending_rx.recv().await {
                    let Some(file_token) = file_map.get(&message.file_id) else {
                        let _ = result_tx
                            .send(RTCSendFileResponse {
                                id: message.file_id,
                                success: false,
                                error: Some("Failed to get file token".to_string()),
                            })
                            .await;
                        continue;
                    };

                    let header = RTCSendFileHeaderRequest {
                        id: message.file_id.clone(),
                        token: file_token.clone(),
                    };

                    data_channel
                        .send_text(serde_json::to_string(&header)?)
                        .await?;
                    pending += 1;

                    process_in_chunks(
                        Arc::clone(&data_channel),
                        message.binary_rx,
                        |data_channel, chunk| async move {
                            while data_channel.buffered_amount().await > MAX_BUFFERED_AMOUNT {
                                tokio::time::sleep(Duration::from_millis(5)).await;
                            }
                            data_channel.send(&chunk).await?;
                            Ok(data_channel)
                        },
                    )
                    .await?;

                    while let Ok(response) = receive_rx.try_recv() {
                        pending = pending.saturating_sub(1);
                        let _ = result_tx
                            .send(serde_json::from_slice(&response.data)?)
                            .await;
                    }
                }

                send_delimiter(&data_channel).await?;

                while pending > 0 {
                    let response = receive_rx
                        .recv()
                        .await
                        .ok_or_else(|| anyhow::anyhow!("Connection closed"))?;
                    pending -= 1;
                    let _ = result_tx
                        .send(serde_json::from_slice(&response.data)?)
                        .await;
                }

                Ok(())
            }))
        };

        let offer = peer_connection.create_offer(None).await?;
        let mut gather_complete = peer_connection.gathering_complete_promise().await;
        peer_connection.set_local_description(offer).await?;
        let _ = gather_complete.recv().await;

        let local_description = peer_connection
            .local_description()
            .await
            .ok_or_else(|| anyhow::anyhow!("Could not generate local_description"))?;

        offer_tx
            .send(encode_sdp(&local_description.sdp))
            .map_err(|_| anyhow::anyhow!("Failed to send offer"))?;

        let remote_desc = tokio::select! {
            answer = answer_rx => answer.map_err(|_| anyhow::anyhow!("No answer received"))?,
            _ = closed.cancelled() => return Err(anyhow::anyhow!("Connection lost")),
        };

        status_tx.send(RTCStatus::SdpExchanged).await?;

        let answer = RTCSessionDescription::answer(decode_sdp(&remote_desc)?)?;

        peer_connection.set_remote_description(answer).await?;

        finish(send_task, &closed).await
    };

    let result = run_session(session, &cancel).await;
    if result.is_ok() {
        let _ = status_tx.send(RTCStatus::Finished).await;
    }
    peer_connection.close().await?;

    result
}

pub async fn accept_offer(
    ice_servers: Vec<IceServer>,
    offer_sdp: String,
    answer_tx: oneshot::Sender<String>,
    signing_key: SigningTokenKey,
    expecting_public_key: Option<Box<dyn VerifyingTokenKey + Send>>,
    pin: Option<PinConfig>,
    status_tx: mpsc::Sender<RTCStatus>,
    files_tx: oneshot::Sender<Vec<FileDto>>,
    selected_files_rx: oneshot::Receiver<Option<HashSet<String>>>,
    pin_tx: mpsc::Sender<oneshot::Sender<String>>,
    receiving_tx: mpsc::Sender<RTCFile>,
    mut user_error_tx: mpsc::Receiver<RTCSendFileResponse>,
    cancel: CancellationToken,
) -> Result<()> {
    let (peer_connection, closed) = create_peer_connection(ice_servers).await?;
    let session = async {
        let (data_channel_tx, mut data_channel_rx) = mpsc::channel(1);

        let channel_closed = closed.clone();
        peer_connection.on_data_channel(Box::new(move |d: Arc<RTCDataChannel>| {
            if d.label() != CHANNEL_LABEL {
                return Box::pin(async {});
            }

            // Registered before the channel opens, so no message is missed.
            let receive_rx = to_receive_stream(&d, 16);
            close_on_channel_close(&d, &channel_closed);

            let data_channel_tx = data_channel_tx.clone();
            let d_clone = Arc::clone(&d);
            d.on_open(Box::new(move || {
                let _ = data_channel_tx.try_send((d_clone, receive_rx));

                Box::pin(async {})
            }));

            Box::pin(async {})
        }));

        let receive_task = {
            let status_tx = status_tx.clone();
            let closed = closed.clone();
            AbortOnDropHandle::new(tokio::spawn(async move {
                let Some((data_channel, mut receive_rx)) =
                    tokio::time::timeout(CONNECT_TIMEOUT, data_channel_rx.recv())
                        .await
                        .map_err(|_| anyhow::anyhow!("Timed out waiting for data channel"))?
                else {
                    return Err::<(), anyhow::Error>(anyhow::anyhow!("Data channel not found"));
                };

                tracing::debug!("Data channel opened. Exchanging nonce...");

                // Nonce exchange
                let nonce = {
                    let mut remote_nonce = receive_nonce(&mut receive_rx).await?;

                    let mut local_nonce = crypto::nonce::generate_nonce();
                    data_channel
                        .send_text(&serde_json::to_string(&RTCNonceMessage {
                            nonce: base64::encode(&local_nonce),
                        })?)
                        .await
                        .map_err(|e| anyhow::anyhow!("Failed to send nonce: {e}"))?;

                    // Final nonce: sender_nonce || receiver_nonce
                    remote_nonce.append(&mut local_nonce);
                    remote_nonce
                };

                tracing::debug!("Nonce exchanged. Exchanging token...");

                // Token exchange
                let remote_token = match receive_rx.recv().await {
                    Some(msg) => {
                        if !msg.is_string {
                            return Err(anyhow::anyhow!("Expected string message"));
                        }

                        serde_json::from_slice::<RTCTokenRequest>(&msg.data)?.token
                    }
                    None => {
                        return Err(anyhow::anyhow!("Failed to receive token"));
                    }
                };

                if let Some(expecting_public_key) = expecting_public_key {
                    // Optionally, verify the token signature
                    if !crypto::token::verify_token_nonce(
                        &*expecting_public_key,
                        &remote_token,
                        &nonce,
                    ) {
                        data_channel
                            .send_text(&serde_json::to_string(&RTCTokenResponse::InvalidSignature)?)
                            .await?;
                        wait_buffer_empty(&data_channel).await;
                        return Err(anyhow::anyhow!("Invalid token signature or nonce"));
                    }
                    tracing::debug!("Token signature verified.");
                }

                {
                    let local_token = crypto::token::generate_token_nonce(&signing_key, &nonce)
                        .map_err(|e| anyhow::anyhow!("Failed to generate token: {e}"))?;

                    data_channel
                        .send_text(&serde_json::to_string(&match pin {
                            Some(_) => RTCTokenResponse::PinRequired { token: local_token },
                            None => RTCTokenResponse::Ok { token: local_token },
                        })?)
                        .await
                        .map_err(|e| anyhow::anyhow!("Failed to send token: {e}"))?;
                }

                if let Some(pin) = &pin {
                    tracing::debug!("PIN required. Challenging...");
                    verify_pin(
                        pin,
                        &data_channel,
                        &status_tx,
                        &mut receive_rx,
                        false,
                        |data_channel, result| {
                            let data_channel = Arc::clone(data_channel);
                            async move {
                                data_channel
                                    .send_text(&serde_json::to_string(&match result {
                                        VerifyPinResult::PinRequired => {
                                            RTCPinReceivingResponse::PinRequired
                                        }
                                        VerifyPinResult::TooManyAttempts => {
                                            RTCPinReceivingResponse::TooManyAttempts
                                        }
                                    })?)
                                    .await?;
                                Ok(())
                            }
                        },
                    )
                    .await?;

                    data_channel
                        .send_text(
                            serde_json::to_string(&RTCPinReceivingResponse::Ok)
                                .expect("Failed to serialize"),
                        )
                        .await?;

                    tracing::debug!("PIN challenge done.");
                }

                tracing::debug!("Waiting for sender PIN status...");

                let pin_response = {
                    let bytes = receive_string_from_chunks(&mut receive_rx).await;
                    let parsed: RTCPinSendingResponse =
                        serde_json::from_slice(&bytes).map_err(|e| {
                            anyhow::anyhow!("Failed to deserialize file list response: {e}")
                        })?;
                    parsed
                };

                let file_list = match pin_response {
                    RTCPinSendingResponse::Ok { files } => files,
                    RTCPinSendingResponse::PinRequired => {
                        tracing::debug!("PIN challenge by sender... (I need to send correct PIN)");
                        let result = handle_pin::<Vec<FileDto>>(
                            &data_channel,
                            &status_tx,
                            &pin_tx,
                            &mut receive_rx,
                            true,
                            |data| {
                                let Ok(pin_res) =
                                    serde_json::from_slice::<RTCPinSendingResponse>(&data)
                                else {
                                    return ChallengePinResult::ParseError(anyhow::anyhow!(
                                        "Failed to parse pin response"
                                    ));
                                };
                                match pin_res {
                                    RTCPinSendingResponse::Ok { files } => {
                                        ChallengePinResult::Ok(files)
                                    }
                                    RTCPinSendingResponse::PinRequired => {
                                        ChallengePinResult::PinRequired
                                    }
                                    RTCPinSendingResponse::TooManyAttempts => {
                                        ChallengePinResult::TooManyAttempts
                                    }
                                }
                            },
                        )
                        .await?;

                        result
                    }
                    RTCPinSendingResponse::TooManyAttempts => {
                        let _ = status_tx
                            .send(RTCStatus::Error(
                                "Unexpected TooManyAttempts response".to_owned(),
                            ))
                            .await;
                        return Err(anyhow::anyhow!("Unexpected TooManyAttempts response"));
                    }
                };

                status_tx.send(RTCStatus::Connected).await?;

                tracing::debug!("Received file list.");

                files_tx
                    .send(file_list.clone())
                    .map_err(|_| anyhow::anyhow!("Failed to send file list"))?;

                // Init: Receive user selection
                let Ok(selected_files) = selected_files_rx.await else {
                    return Ok(());
                };

                let Some(selected_files) = selected_files else {
                    // Declined by the user
                    send_string_in_chunks(
                        Arc::clone(&data_channel),
                        serde_json::to_string(&RTCFileListResponse::Declined)?,
                        |data_channel, chunk| async move {
                            data_channel.send(&chunk).await?;
                            Ok(data_channel)
                        },
                    )
                    .await?;

                    send_delimiter(&data_channel).await?;
                    wait_closed(&closed).await;

                    return Ok(());
                };

                let mut file_tokens = selected_files
                    .into_iter()
                    .map(|file_id| {
                        let token = Uuid::new_v4().to_string();
                        (file_id, token)
                    })
                    .collect::<HashMap<String, String>>();

                send_string_in_chunks(
                    Arc::clone(&data_channel),
                    serde_json::to_string(&RTCFileListResponse::Ok {
                        files: file_tokens.clone(),
                    })?,
                    |data_channel, chunk| async move {
                        data_channel.send(&chunk).await?;
                        Ok(data_channel)
                    },
                )
                .await?;

                send_delimiter(&data_channel).await?;

                tracing::debug!("Sent file tokens.");

                // Receive files
                let mut file_state: Option<RTCFileState> = None;
                while let Some(msg) = receive_rx.recv().await {
                    if msg.is_string {
                        // End of last file
                        let last_file_id = file_state.take().map(|s| s.file_id);

                        if let Some(last_file_id) = last_file_id {
                            let error = match user_error_tx.recv().await {
                                Some(result) => {
                                    if result.success {
                                        None
                                    } else {
                                        Some(
                                            result.error.map_or("Unknown error".to_string(), |e| e),
                                        )
                                    }
                                }
                                None => Some("Failed to receive file result".to_string()),
                            };

                            data_channel
                                .send_text(serde_json::to_string(&RTCSendFileResponse {
                                    id: last_file_id,
                                    success: error.is_none(),
                                    error,
                                })?)
                                .await?;
                        }

                        if is_delimiter(&msg) {
                            // End of all files. The sender closes the connection
                            // once it has read the last response.
                            wait_closed(&closed).await;
                            return Ok(());
                        }

                        let header: RTCSendFileHeaderRequest = serde_json::from_slice(&msg.data)?;
                        if file_tokens.remove(&header.id) != Some(header.token) {
                            return Err(anyhow::anyhow!("Invalid file token"));
                        }

                        let (tx, rx) = mpsc::channel::<Bytes>(4);

                        let size = file_list
                            .iter()
                            .find(|f| f.id == header.id)
                            .ok_or_else(|| anyhow::anyhow!("File not found"))?
                            .size;

                        file_state = Some(RTCFileState {
                            file_id: header.id.clone(),
                            size,
                            received: 0,
                            binary_tx: tx,
                        });

                        let _ = receiving_tx
                            .send(RTCFile {
                                file_id: header.id.clone(),
                                binary_rx: rx,
                            })
                            .await;
                    } else {
                        // publish binary data
                        match &mut file_state {
                            Some(state) => {
                                state.received += msg.data.len() as u64;
                                if state.received > state.size {
                                    // Sender transmitted more bytes than declared. Interrupt early
                                    // to avoid writing a corrupt/oversized file.
                                    return Err(anyhow::anyhow!(
                                        "Received more bytes than expected (expected {}, got {})",
                                        state.size,
                                        state.received
                                    ));
                                }

                                state.binary_tx.send(msg.data).await?;
                            }
                            None => {
                                return Err(anyhow::anyhow!(
                                    "Received binary data without a header"
                                ));
                            }
                        }
                    }
                }

                Err(anyhow::anyhow!("Connection closed"))
            }))
        };

        let remote_desc_sdp = decode_sdp(&offer_sdp)?;
        let remote_desc = RTCSessionDescription::offer(remote_desc_sdp)?;
        peer_connection.set_remote_description(remote_desc).await?;

        let answer = peer_connection.create_answer(None).await?;

        let mut gather_complete = peer_connection.gathering_complete_promise().await;
        peer_connection.set_local_description(answer).await?;
        let _ = gather_complete.recv().await;

        let local_description = peer_connection
            .local_description()
            .await
            .ok_or_else(|| anyhow::anyhow!("generate local_description failed!"))?;

        answer_tx
            .send(encode_sdp(&local_description.sdp))
            .map_err(|_| anyhow::anyhow!("Failed to send answer"))?;

        status_tx.send(RTCStatus::SdpExchanged).await?;

        finish(receive_task, &closed).await
    };

    let result = run_session(session, &cancel).await;
    if result.is_ok() {
        let _ = status_tx.send(RTCStatus::Finished).await;
    }
    peer_connection.close().await?;

    result
}

/// Runs `session` until it ends or `cancel` is triggered.
async fn run_session(
    session: impl Future<Output = Result<()>>,
    cancel: &CancellationToken,
) -> Result<()> {
    tokio::select! {
        result = session => result,
        _ = cancel.cancelled() => Err(anyhow::anyhow!("Cancelled")),
    }
}

/// Waits for the protocol task, failing if the connection is lost first.
async fn finish(mut task: AbortOnDropHandle<Result<()>>, closed: &CancellationToken) -> Result<()> {
    let result = tokio::select! {
        result = &mut task => result,
        // Messages already received may still complete the protocol.
        _ = closed.cancelled() => tokio::time::timeout(CLOSE_TIMEOUT, &mut task)
            .await
            .map_err(|_| anyhow::anyhow!("Connection lost"))?,
    };

    result.map_err(|e| anyhow::anyhow!("Transfer task failed: {e}"))?
}

/// Gives the other side time to read the last message before closing.
async fn wait_closed(closed: &CancellationToken) {
    let _ = tokio::time::timeout(CLOSE_TIMEOUT, closed.cancelled()).await;
}

fn close_on_channel_close(data_channel: &Arc<RTCDataChannel>, closed: &CancellationToken) {
    let closed = closed.clone();
    data_channel.on_close(Box::new(move || {
        closed.cancel();
        Box::pin(async {})
    }));
}

/// The returned token is cancelled when the connection is gone for good.
async fn create_peer_connection(
    ice_servers: Vec<IceServer>,
) -> Result<(Arc<RTCPeerConnection>, CancellationToken)> {
    let api = APIBuilder::new().build();

    let config = RTCConfiguration {
        ice_servers: ice_servers
            .into_iter()
            .filter(|server| !server.urls.is_empty())
            .map(|server| RTCIceServer {
                urls: server.urls,
                username: server.username,
                credential: server.credential,
            })
            .collect(),
        ..Default::default()
    };

    let peer_connection = api.new_peer_connection(config).await?;

    let closed = CancellationToken::new();
    let on_state = closed.clone();

    let sctp = peer_connection.sctp();

    tracing::debug!("WebRTC: setting up a connection");

    // A "relay" candidate shows that the TURN server answered, a "srflx" one
    // that the STUN server did.
    peer_connection.on_ice_candidate(Box::new(|candidate| {
        if let Some(candidate) = candidate {
            tracing::debug!("WebRTC candidate: {candidate}");
        }
        Box::pin(async {})
    }));

    peer_connection.on_peer_connection_state_change(Box::new(move |s: RTCPeerConnectionState| {
        if matches!(
            s,
            RTCPeerConnectionState::Failed | RTCPeerConnectionState::Closed
        ) {
            on_state.cancel();
        }
        let sctp = Arc::clone(&sctp);
        Box::pin(async move {
            tracing::debug!("WebRTC state: {s}");
            if s != RTCPeerConnectionState::Connected {
                return;
            }
            let transport = sctp.transport();
            if let Some(pair) = transport
                .ice_transport()
                .get_selected_candidate_pair()
                .await
            {
                // "relay" on either side is TURN, "srflx" or "prflx" is a
                // direct connection found through STUN, "host" on both sides
                // needs neither.
                tracing::debug!("WebRTC connected: {pair}");
            }
        })
    }));

    Ok((Arc::new(peer_connection), closed))
}

async fn receive_nonce(receive_rx: &mut mpsc::Receiver<DataChannelMessage>) -> Result<Vec<u8>> {
    let remote_nonce = match receive_rx.recv().await {
        Some(msg) => {
            if !msg.is_string {
                return Err(anyhow::anyhow!("Expected string message"));
            }

            let nonce_msg: RTCNonceMessage = serde_json::from_slice(&msg.data)?;
            let remote_nonce = base64::decode(&nonce_msg.nonce)
                .map_err(|e| anyhow::anyhow!("Failed to decode remote nonce: {e}"))?;

            if !crypto::nonce::validate_nonce(&remote_nonce) {
                return Err(anyhow::anyhow!("Invalid remote nonce"));
            }

            remote_nonce
        }
        None => {
            return Err(anyhow::anyhow!("Failed to receive nonce"));
        }
    };

    Ok(remote_nonce)
}

enum ChallengePinResult<T> {
    Ok(T),
    PinRequired,
    TooManyAttempts,
    ParseError(anyhow::Error),
}

async fn handle_pin<T>(
    data_channel: &Arc<RTCDataChannel>,
    status_tx: &mpsc::Sender<RTCStatus>,
    pin_tx: &mpsc::Sender<oneshot::Sender<String>>,
    receive_rx: &mut mpsc::Receiver<DataChannelMessage>,
    receive_in_chunks: bool,
    parse_response: fn(Bytes) -> ChallengePinResult<T>,
) -> Result<T> {
    loop {
        status_tx.send(RTCStatus::PinRequired).await?;
        let (new_pin_tx, new_pin_rx) = oneshot::channel::<String>();

        if pin_tx.send(new_pin_tx).await.is_err() {
            return Err(anyhow::anyhow!("Failed to send PIN request"));
        }

        let Ok(pin) = new_pin_rx.await else {
            return Err(anyhow::anyhow!("PIN required but not provided"));
        };

        data_channel
            .send_text(&serde_json::to_string(&RTCPinMessage { pin })?)
            .await?;

        let bytes = match receive_in_chunks {
            true => receive_string_from_chunks(receive_rx).await,
            false => {
                let Some(init_status) = receive_rx.recv().await else {
                    return Err(anyhow::anyhow!("Failed to receive initial message"));
                };

                if !init_status.is_string {
                    return Err(anyhow::anyhow!("Expected string message"));
                }

                init_status.data
            }
        };

        let pin_res = parse_response(bytes);
        match pin_res {
            ChallengePinResult::Ok(result) => {
                return Ok(result);
            }
            ChallengePinResult::PinRequired => {
                continue;
            }
            ChallengePinResult::TooManyAttempts => {
                status_tx.send(RTCStatus::TooManyAttempts).await?;
                return Err(anyhow::anyhow!("Too many requests"));
            }
            ChallengePinResult::ParseError(e) => {
                return Err(e);
            }
        }
    }
}

#[derive(Debug)]
enum VerifyPinResult {
    PinRequired,
    TooManyAttempts,
}

async fn verify_pin<F, Fut>(
    pin_config: &PinConfig,
    data_channel: &Arc<RTCDataChannel>,
    status_tx: &mpsc::Sender<RTCStatus>,
    receive_rx: &mut mpsc::Receiver<DataChannelMessage>,
    mut send_initial_notice: bool,
    send_result: F,
) -> Result<()>
where
    F: Fn(&Arc<RTCDataChannel>, VerifyPinResult) -> Fut,
    Fut: Future<Output = Result<()>>,
{
    status_tx.send(RTCStatus::PinRequired).await?;

    let mut remote_pin = "".to_string();
    let mut pin_try = 0u8;

    loop {
        if remote_pin == pin_config.pin {
            return Ok(());
        }

        if pin_try >= pin_config.max_tries {
            let _ = tokio::time::timeout(Duration::from_secs(5), async {
                let _ = send_result(&data_channel, VerifyPinResult::TooManyAttempts).await;

                wait_buffer_empty(&data_channel).await;
            })
            .await;

            status_tx.send(RTCStatus::TooManyAttempts).await?;

            return Err(anyhow::anyhow!("Too many requests"));
        }

        if send_initial_notice || pin_try > 0 {
            send_initial_notice = false;
            send_result(&data_channel, VerifyPinResult::PinRequired).await?;
        }

        remote_pin = match receive_rx.recv().await {
            Some(msg) => {
                let pin_req: RTCPinMessage = serde_json::from_slice(&msg.data)?;
                pin_req.pin
            }
            None => {
                return Err(anyhow::anyhow!("Failed to receive pin"));
            }
        };

        pin_try += 1;
    }
}

fn encode_sdp(s: &str) -> String {
    let mut e = ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    e.write_all(s.as_bytes())
        .map_err(|e| anyhow::anyhow!("Failed to compress SDP: {e}"))
        .unwrap();
    let compressed = e
        .finish()
        .map_err(|e| anyhow::anyhow!("Failed to finish compression of SDP: {e}"))
        .unwrap();
    base64::encode(&compressed)
}

const MAX_DECOMPRESSED_SDP_BYTES: u64 = 256 * 1024;

fn decode_sdp(s: &str) -> Result<String> {
    let decoded_data =
        base64::decode(s).map_err(|e| anyhow::anyhow!("Base64 decode of SDP failed: {e}"))?;
    let mut d = ZlibDecoder::new(&*decoded_data).take(MAX_DECOMPRESSED_SDP_BYTES + 1);
    let mut result = String::new();
    d.read_to_string(&mut result)
        .map_err(|e| anyhow::anyhow!("Failed to decompress SDP: {e}"))?;
    if result.len() as u64 > MAX_DECOMPRESSED_SDP_BYTES {
        return Err(anyhow::anyhow!("Decompressed SDP exceeds size limit"));
    }
    Ok(result)
}

async fn send_delimiter(data_channel: &Arc<RTCDataChannel>) -> Result<()> {
    // Somehow, empty messages are not received by the other peer, so we send a non-empty message
    data_channel.send_text("0".to_string()).await?;
    Ok(())
}

fn is_delimiter(msg: &DataChannelMessage) -> bool {
    msg.is_string && msg.data.len() <= 1
}

async fn wait_buffer_empty(data_channel: &Arc<RTCDataChannel>) {
    while data_channel.buffered_amount().await != 0 {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

const CHUNK_SIZE: usize = 16 * 1024; // 16 KiB

/// Process incoming data in chunks of CHUNK_SIZE
/// The callback returns the same data_channel to avoid re-creating or lifetime issues.
/// Note: You need to send the delimiter (or any other string) after the last chunk.
pub async fn process_in_chunks<T, F, Fut>(
    mut data_channel: T,
    mut rx: mpsc::Receiver<Bytes>,
    mut callback: F,
) -> Result<()>
where
    F: FnMut(T, Bytes) -> Fut,
    Fut: Future<Output = Result<T>>,
{
    let mut buffer = BytesMut::with_capacity(CHUNK_SIZE);

    while let Some(data) = rx.recv().await {
        buffer.extend_from_slice(&data);

        while buffer.len() >= CHUNK_SIZE {
            let chunk = buffer.split_to(CHUNK_SIZE).freeze();

            // Process the chunk, reuse the data_channel
            data_channel = callback(data_channel, chunk).await?;
        }
    }

    // After the channel is closed, if there's leftover data, handle it as needed:
    if !buffer.is_empty() {
        callback(data_channel, buffer.freeze()).await?;
    }

    Ok(())
}

/// Convenience function for `process_in_chunks` that processes a string in chunks.
/// Note: You need to send the delimiter (or any other string) after the last chunk.
pub async fn send_string_in_chunks<T, F, Fut>(
    data_channel: T,
    string: String,
    callback: F,
) -> Result<()>
where
    F: FnMut(T, Bytes) -> Fut,
    Fut: Future<Output = Result<T>>,
{
    let (tx, rx) = mpsc::channel(1);

    tokio::spawn(async move {
        let _ = tx.send(Bytes::from(string)).await;
    });

    process_in_chunks(data_channel, rx, callback).await
}

async fn receive_string_from_chunks(receive_rx: &mut mpsc::Receiver<DataChannelMessage>) -> Bytes {
    let mut buffer = BytesMut::new();
    while let Some(msg) = receive_rx.recv().await {
        if msg.is_string {
            break;
        }

        buffer.extend_from_slice(&msg.data);
    }

    buffer.freeze()
}

fn to_receive_stream(
    data_channel: &Arc<RTCDataChannel>,
    buffer: usize,
) -> mpsc::Receiver<DataChannelMessage> {
    let (tx, rx) = mpsc::channel(buffer);

    data_channel.on_message(Box::new(move |msg: DataChannelMessage| {
        let tx = tx.clone();
        Box::pin(async move {
            let _ = tx.send(msg).await;
        })
    }));

    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_process_in_chunks() {
        let (tx, rx) = mpsc::channel(16);

        tokio::spawn(async move {
            let mut test_vec = vec![0; CHUNK_SIZE * 2 + 5];
            test_vec[CHUNK_SIZE..CHUNK_SIZE * 2]
                .iter_mut()
                .for_each(|x| *x = 1);
            test_vec[CHUNK_SIZE * 2..].iter_mut().for_each(|x| *x = 2);
            tx.send(Bytes::from(test_vec)).await.unwrap();
        });

        let mut chunks = Vec::new();

        let result = process_in_chunks(0, rx, |_, chunk| {
            chunks.push(chunk);
            async { Ok(0) }
        })
        .await;

        assert!(result.is_ok());
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].len(), CHUNK_SIZE);
        assert_eq!(chunks[1].len(), CHUNK_SIZE);
        assert_eq!(chunks[2].len(), 5);

        assert_eq!(chunks[0].iter().all(|x| *x == 0), true);
        assert_eq!(chunks[1].iter().all(|x| *x == 1), true);
        assert_eq!(chunks[2].iter().all(|x| *x == 2), true);
    }

    #[test]
    fn rtc_file_list_response_encoding() {
        let response = RTCFileListResponse::Pair {
            public_key: "123".to_string(),
        };

        let encoded = serde_json::to_string_pretty(&response).unwrap();

        assert_eq!(
            encoded,
            r#"{
  "status": "PAIR",
  "publicKey": "123"
}"#
        );

        let decoded: RTCFileListResponse = serde_json::from_str(&encoded).unwrap();

        assert_eq!(response, decoded);
    }
}
