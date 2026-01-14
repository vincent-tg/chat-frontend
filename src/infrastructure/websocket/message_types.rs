use serde::{Deserialize, Serialize};
use crate::domain::entities::{ChatMessage, UserInfo, UserStatus};

// Client to Server Messages
#[derive(Serialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum ClientMessage {
    #[serde(rename = "join_room")]
    JoinRoom {
        room_id: String,
        user_id: String,
        username: String,
    },
    #[serde(rename = "leave_room")]
    LeaveRoom {
        room_id: String,
        user_id: String,
    },
    #[serde(rename = "send_message")]
    SendMessage {
        room_id: String,
        user_id: String,
        content: String,
    },
    #[serde(rename = "typing_start")]
    TypingStart {
        room_id: String,
        user_id: String,
    },
    #[serde(rename = "typing_stop")]
    TypingStop {
        room_id: String,
        user_id: String,
    },
    #[serde(rename = "get_history")]
    GetHistory {
        room_id: String,
    },
}

// Server to Client Messages
#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum ServerMessage {
    #[serde(rename = "message")]
    Message {
        room_id: String,
        message_id: String,
        user_id: String,
        username: String,
        content: String,
        timestamp: u64,
    },
    #[serde(rename = "user_joined")]
    UserJoined {
        room_id: String,
        user_id: String,
        username: String,
    },
    #[serde(rename = "user_left")]
    UserLeft {
        room_id: String,
        user_id: String,
        username: String,
    },
    #[serde(rename = "typing")]
    Typing {
        room_id: String,
        user_id: String,
        username: String,
        is_typing: bool,
    },
    #[serde(rename = "presence")]
    Presence {
        user_id: String,
        username: String,
        status: String,
    },
    #[serde(rename = "room_users")]
    RoomUsers {
        room_id: String,
        users: Vec<ServerUserInfo>,
    },
    #[serde(rename = "history")]
    History {
        room_id: String,
        messages: Vec<ServerMessageData>,
    },
}

// Server message format (from history)
#[derive(Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ServerMessageData {
    pub message_id: String,
    pub room_id: String,
    pub user_id: String,
    pub username: String,
    pub content: String,
    #[serde(rename = "message_type")]
    pub message_type: Option<String>,
    pub timestamp: u64,
}

// Server user info format
#[derive(Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ServerUserInfo {
    pub id: String,
    pub username: String,
    pub status: String,
}

// Helper function to convert ServerUserInfo to UserInfo
impl From<ServerUserInfo> for UserInfo {
    fn from(server_user: ServerUserInfo) -> Self {
        UserInfo {
            id: server_user.id,
            username: server_user.username,
            status: UserStatus::from(server_user.status.as_str()),
        }
    }
}

// Helper function to convert ServerMessageData to ChatMessage
impl From<ServerMessageData> for ChatMessage {
    fn from(server_msg: ServerMessageData) -> Self {
        ChatMessage {
            id: server_msg.message_id,
            room_id: server_msg.room_id,
            user_id: server_msg.user_id,
            username: server_msg.username,
            content: server_msg.content,
            timestamp: server_msg.timestamp,
        }
    }
}

