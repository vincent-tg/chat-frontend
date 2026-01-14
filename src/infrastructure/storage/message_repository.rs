use crate::domain::entities::ChatMessage;
use crate::domain::repositories::MessageRepository;
use gloo_storage::{LocalStorage, Storage};

const MAX_MESSAGES_PER_ROOM: usize = 100;
const STORAGE_PREFIX: &str = "chat_messages_";

pub struct LocalStorageMessageRepository;

impl LocalStorageMessageRepository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for LocalStorageMessageRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl MessageRepository for LocalStorageMessageRepository {
    fn save_message(&self, room_id: &str, message: &ChatMessage) {
        let key = format!("{}{}", STORAGE_PREFIX, room_id);
        
        let mut messages: Vec<ChatMessage> = match LocalStorage::get(&key) {
            Ok(msgs) => msgs,
            Err(_) => Vec::new(),
        };
        
        messages.push(message.clone());
        
        // Keep only the last MAX_MESSAGES_PER_ROOM messages
        if messages.len() > MAX_MESSAGES_PER_ROOM {
            messages.drain(0..messages.len() - MAX_MESSAGES_PER_ROOM);
        }
        
        let _ = LocalStorage::set(&key, &messages);
    }

    fn load_messages(&self, room_id: &str) -> Vec<ChatMessage> {
        let key = format!("{}{}", STORAGE_PREFIX, room_id);
        
        match LocalStorage::get(&key) {
            Ok(msgs) => msgs,
            Err(_) => Vec::new(),
        }
    }

    fn clear_messages(&self, room_id: &str) {
        let key = format!("{}{}", STORAGE_PREFIX, room_id);
        let _ = LocalStorage::delete(&key);
    }
}

// Note: LocalStorage tests require WASM environment
// Integration tests should be run with wasm-bindgen-test
// Unit tests for message logic are in the application layer
