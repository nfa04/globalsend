//! Messages of the rendezvous server (`/v1/rooms`).
//!
//! A room is named by an unguessable ID that only the devices sharing it can
//! derive. The server relays opaque messages between the members of a room and
//! knows nothing about their content.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoomClientMessage {
    Join {
        room: String,
    },
    Leave {
        room: String,
    },
    /// Delivered to every other member of the room.
    Send {
        room: String,
        data: String,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoomServerMessage {
    /// Another connection shares the room. Sent to both sides.
    PeerJoined {
        room: String,
        peer: Uuid,
    },
    PeerLeft {
        room: String,
        peer: Uuid,
    },
    Message {
        room: String,
        from: Uuid,
        data: String,
    },
    Error {
        code: u16,
    },
}
