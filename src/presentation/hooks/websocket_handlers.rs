use crate::domain::entities::{ChatMessage, UserInfo, UserStatus};
use crate::infrastructure::websocket::message_types::ServerMessage;
use crate::application::services::MessageService;
use crate::application::use_cases::SendMessageUseCase;
use yew::prelude::*;

// Handler for incoming message from server
pub fn handle_server_message(
    server_msg: ServerMessage,
    current_room_id: &str,
    user_id_str: &str,
    messages: &UseStateHandle<Vec<ChatMessage>>,
    users: &UseStateHandle<Vec<UserInfo>>,
    typing_users: &UseStateHandle<Vec<String>>,
    send_message_use_case: &SendMessageUseCase,
    message_service: &MessageService,
) {
    gloo_console::log!(format!("Received server message: {:?}", std::mem::discriminant(&server_msg)));
    match server_msg {
        ServerMessage::Message {
            room_id,
            message_id,
            user_id,
            username,
            content,
            timestamp,
        } => {
            handle_new_message(
                room_id,
                message_id,
                user_id,
                username,
                content,
                timestamp,
                current_room_id,
                messages,
                send_message_use_case,
            );
        }
        ServerMessage::UserJoined {
            room_id,
            user_id,
            username,
        } => {
            handle_user_joined(room_id, user_id, username, current_room_id, users);
        }
        ServerMessage::UserLeft {
            room_id,
            user_id,
            username: _,
        } => {
            handle_user_left(room_id, user_id, current_room_id, users);
        }
        ServerMessage::Typing {
            room_id,
            user_id,
            username,
            is_typing,
        } => {
            handle_typing(
                room_id,
                user_id,
                username,
                is_typing,
                current_room_id,
                user_id_str,
                typing_users,
            );
        }
        ServerMessage::Presence {
            user_id,
            username: _,
            status,
        } => {
            handle_presence(user_id, status, users);
        }
        ServerMessage::RoomUsers {
            room_id,
            users: server_users,
        } => {
            handle_room_users(room_id, server_users, current_room_id, users);
        }
        ServerMessage::History {
            room_id,
            messages: server_messages,
        } => {
            handle_history(room_id, server_messages, current_room_id, messages, message_service);
        }
    }
}

fn handle_new_message(
    room_id: String,
    message_id: String,
    user_id: String,
    username: String,
    content: String,
    timestamp: u64,
    current_room_id: &str,
    messages: &UseStateHandle<Vec<ChatMessage>>,
    send_message_use_case: &SendMessageUseCase,
) {
    if room_id != current_room_id {
        return;
    }

    let msg = ChatMessage {
        id: message_id.clone(),
        room_id: room_id.clone(),
        user_id,
        username: username.clone(),
        content: content.clone(),
        timestamp,
    };

    let mut current = (**messages).clone();
    let existing_count = current.len();

    if !current.iter().any(|m| m.id == message_id) {
        current.push(msg.clone());
        current.sort_by_key(|m| m.timestamp);

        gloo_console::log!(format!(
            "New message received: {} (total: {} -> {})",
            message_id,
            existing_count,
            current.len()
        ));

        messages.set(current);
        // Use SendMessageUseCase instead of service directly
        send_message_use_case.execute(&room_id, &msg);
    } else {
        gloo_console::log!(format!("Duplicate message ignored: {}", message_id));
    }
}

fn handle_user_joined(
    room_id: String,
    user_id: String,
    username: String,
    current_room_id: &str,
    users: &UseStateHandle<Vec<UserInfo>>,
) {
    if room_id != current_room_id {
        gloo_console::log!(format!("UserJoined ignored: room_id {} != current_room_id {}", room_id, current_room_id));
        return;
    }

    gloo_console::log!(format!("UserJoined: {} ({}) in room {}", username, user_id, room_id));
    let user = UserInfo {
        id: user_id.clone(),
        username: username.clone(),
        status: UserStatus::Online,
    };

    let mut current = (**users).clone();
    if !current.iter().any(|u| u.id == user.id) {
        current.push(user);
        users.set(current);
        gloo_console::log!(format!("User {} added to users list. Total users: {}", username, users.len()));
    } else {
        gloo_console::log!(format!("User {} already in users list", username));
    }
}

fn handle_user_left(
    room_id: String,
    user_id: String,
    current_room_id: &str,
    users: &UseStateHandle<Vec<UserInfo>>,
) {
    if room_id != current_room_id {
        return;
    }

    let mut current = (**users).clone();
    current.retain(|u| u.id != user_id);
    users.set(current);
}

fn handle_typing(
    room_id: String,
    user_id: String,
    username: String,
    is_typing: bool,
    current_room_id: &str,
    user_id_str: &str,
    typing_users: &UseStateHandle<Vec<String>>,
) {
    if room_id != current_room_id || user_id == *user_id_str {
        return;
    }

    let mut current = (**typing_users).clone();
    if is_typing {
        if !current.contains(&username) {
            current.push(username.clone());
            typing_users.set(current);
        }
    } else {
        current.retain(|u| u != &username);
        typing_users.set(current);
    }
}

fn handle_presence(
    user_id: String,
    status: String,
    users: &UseStateHandle<Vec<UserInfo>>,
) {
    let mut current = (**users).clone();
    if let Some(user) = current.iter_mut().find(|u| u.id == user_id) {
        user.status = UserStatus::from(status.as_str());
        users.set(current);
    }
}

fn handle_room_users(
    room_id: String,
    server_users: Vec<crate::infrastructure::websocket::message_types::ServerUserInfo>,
    current_room_id: &str,
    users: &UseStateHandle<Vec<UserInfo>>,
) {
    if room_id != current_room_id {
        gloo_console::log!(format!("RoomUsers ignored: room_id {} != current_room_id {}", room_id, current_room_id));
        return;
    }

    gloo_console::log!(format!("RoomUsers received: {} users for room {}", server_users.len(), room_id));
    let user_list: Vec<UserInfo> = server_users
        .into_iter()
        .map(|u| u.into())
        .collect();
    users.set(user_list);
    gloo_console::log!(format!("Users list updated: {} users", users.len()));
}

fn handle_history(
    room_id: String,
    server_messages: Vec<crate::infrastructure::websocket::message_types::ServerMessageData>,
    current_room_id: &str,
    messages: &UseStateHandle<Vec<ChatMessage>>,
    message_service: &MessageService,
) {
    if room_id != current_room_id {
        return;
    }

    let msg_list: Vec<ChatMessage> = server_messages
        .into_iter()
        .map(|m| m.into())
        .collect();

    let mut current = (**messages).clone();
    let existing_count = current.len();

    gloo_console::log!(format!(
        "History received: {} server messages, {} existing messages",
        msg_list.len(),
        existing_count
    ));

    // Use service to merge messages
    current = message_service.merge_messages(current, msg_list.clone());

    // Save all messages from history to storage
    for msg in &msg_list {
        message_service.save_message(&room_id, msg);
    }

    if current.len() < existing_count && existing_count > 0 {
        gloo_console::log!(format!(
            "ERROR: History merge would reduce message count from {} to {}. Preserving existing messages.",
            existing_count,
            current.len()
        ));
    } else {
        messages.set(current);
    }

    gloo_console::log!(format!(
        "History merge complete: {} total messages",
        messages.len()
    ));
}

// Note: Integration tests for websocket handlers would require Yew context setup
// Unit tests for the core message handling logic are in the services and use cases modules
