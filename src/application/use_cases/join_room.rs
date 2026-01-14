// Use case: Join a room
// This is more of a WebSocket operation, so it might be handled at the infrastructure layer
// Keeping it here for consistency with clean architecture

pub struct JoinRoomUseCase;

impl JoinRoomUseCase {
    pub fn new() -> Self {
        Self {}
    }

    pub fn execute(&self, room_id: &str) -> Result<(), String> {
        // Validate room_id if needed
        if room_id.is_empty() {
            return Err("Room ID cannot be empty".to_string());
        }
        Ok(())
    }
}

