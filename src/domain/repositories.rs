use crate::domain::entities::{ChatMessage, RoomInfo};

// Repository traits - define the interface for data access
// Implementations will be in the infrastructure layer

pub trait MessageRepository: Send + Sync {
    fn save_message(&self, room_id: &str, message: &ChatMessage);
    fn load_messages(&self, room_id: &str) -> Vec<ChatMessage>;
    fn clear_messages(&self, room_id: &str);
}

pub trait UserRepository: Send + Sync {
    fn save_user_id(&self, user_id: &str);
    fn load_user_id(&self) -> Option<String>;
}

pub trait RoomRepository: Send + Sync {
    fn get_rooms(&self) -> Vec<RoomInfo>;
    fn save_rooms(&self, rooms: &[RoomInfo]);
}

