use crate::util::proxy::TrustedProxies;
use localsend::webrtc::rooms::RoomServerMessage;
use localsend::webrtc::signaling::{ClientInfoWithoutId, WsServerMessage};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use uuid::Uuid;

/// IP -> Peer ID -> PeerInfo + WebSocket message sender.
pub type TxMap = Arc<Mutex<HashMap<String, HashMap<Uuid, ClientState>>>>;

pub struct ClientState {
    pub client: ClientInfoWithoutId,
    pub tx: mpsc::Sender<WsServerMessage>,
}

/// Room ID -> connection ID -> message sender.
pub type RoomMap = Arc<Mutex<HashMap<String, HashMap<Uuid, mpsc::Sender<RoomServerMessage>>>>>;

/// IP group -> open `/v1/rooms` connections.
pub type ConnectionCountMap = Arc<Mutex<HashMap<String, usize>>>;

pub type IpRequestCountMap = Arc<Mutex<HashMap<String, u32>>>;

#[derive(Clone)]
pub struct AppState {
    /// Map of peer IDs to WebSocket message senders.
    pub tx_map: TxMap,

    /// Map of IP addresses to the number of requests.
    pub request_count_map: IpRequestCountMap,

    /// Rooms of coupled devices.
    pub rooms: RoomMap,

    pub room_connections: ConnectionCountMap,

    /// Reverse proxies whose `X-Forwarded-For` header is believed.
    pub trusted_proxies: Arc<TrustedProxies>,
}

impl AppState {
    pub fn new(trusted_proxies: TrustedProxies) -> Self {
        Self {
            tx_map: Arc::new(Mutex::new(HashMap::new())),
            request_count_map: Arc::new(Mutex::new(HashMap::new())),
            rooms: Arc::new(Mutex::new(HashMap::new())),
            room_connections: Arc::new(Mutex::new(HashMap::new())),
            trusted_proxies: Arc::new(trusted_proxies),
        }
    }
}
