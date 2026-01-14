use crate::domain::entities::ChatMessage;
use crate::domain::repositories::MessageRepository;
use std::rc::Rc;

// Use case: Send a message
pub struct SendMessageUseCase {
    message_repo: Rc<dyn MessageRepository>,
}

impl SendMessageUseCase {
    pub fn new(message_repo: Rc<dyn MessageRepository>) -> Self {
        Self { message_repo }
    }

    pub fn execute(&self, room_id: &str, message: &ChatMessage) {
        self.message_repo.save_message(room_id, message);
    }
}

impl Clone for SendMessageUseCase {
    fn clone(&self) -> Self {
        Self {
            message_repo: self.message_repo.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::entities::ChatMessage;
    use std::sync::Mutex;
    use std::collections::HashMap;
    use std::rc::Rc;

    // Mock repository for testing
    struct MockMessageRepository {
        messages: Mutex<HashMap<String, Vec<ChatMessage>>>,
    }

    impl MockMessageRepository {
        fn new() -> Self {
            Self {
                messages: Mutex::new(HashMap::new()),
            }
        }

        fn get_messages(&self, room_id: &str) -> Vec<ChatMessage> {
            let msgs = self.messages.lock().unwrap();
            msgs.get(room_id).cloned().unwrap_or_default()
        }
    }

    impl MessageRepository for MockMessageRepository {
        fn save_message(&self, room_id: &str, message: &ChatMessage) {
            let mut msgs = self.messages.lock().unwrap();
            let room_messages = msgs.entry(room_id.to_string()).or_insert_with(Vec::new);
            room_messages.push(message.clone());
        }

        fn load_messages(&self, room_id: &str) -> Vec<ChatMessage> {
            self.get_messages(room_id)
        }

        fn clear_messages(&self, room_id: &str) {
            let mut msgs = self.messages.lock().unwrap();
            msgs.remove(room_id);
        }
    }

    fn create_test_message(id: &str, content: &str, timestamp: u64) -> ChatMessage {
        ChatMessage {
            id: id.to_string(),
            room_id: "test_room".to_string(),
            user_id: "user1".to_string(),
            username: "TestUser".to_string(),
            content: content.to_string(),
            timestamp,
        }
    }

    #[test]
    fn test_send_message_use_case() {
        let mock_repo = Rc::new(MockMessageRepository::new()) as Rc<dyn MessageRepository>;
        let use_case = SendMessageUseCase::new(mock_repo.clone());
        let room_id = "test_room";

        let message = create_test_message("msg1", "Hello, world!", 1000);

        // Execute send message use case
        use_case.execute(room_id, &message);

        // Verify message was saved
        let saved_messages = mock_repo.load_messages(room_id);

        assert_eq!(saved_messages.len(), 1);
        assert_eq!(saved_messages[0].id, "msg1");
        assert_eq!(saved_messages[0].content, "Hello, world!");
    }

    #[test]
    fn test_send_multiple_messages() {
        let mock_repo = Rc::new(MockMessageRepository::new()) as Rc<dyn MessageRepository>;
        let use_case = SendMessageUseCase::new(mock_repo.clone());
        let room_id = "test_room";

        let msg1 = create_test_message("msg1", "First message", 1000);
        let msg2 = create_test_message("msg2", "Second message", 2000);
        let msg3 = create_test_message("msg3", "Third message", 3000);

        use_case.execute(room_id, &msg1);
        use_case.execute(room_id, &msg2);
        use_case.execute(room_id, &msg3);

        let saved_messages = mock_repo.load_messages(room_id);

        assert_eq!(saved_messages.len(), 3);
        assert_eq!(saved_messages[0].content, "First message");
        assert_eq!(saved_messages[1].content, "Second message");
        assert_eq!(saved_messages[2].content, "Third message");
    }

    #[test]
    fn test_send_message_different_rooms() {
        let mock_repo = Rc::new(MockMessageRepository::new()) as Rc<dyn MessageRepository>;
        let use_case = SendMessageUseCase::new(mock_repo.clone());

        let msg1 = create_test_message("msg1", "Room 1 message", 1000);
        let msg2 = create_test_message("msg2", "Room 2 message", 2000);

        use_case.execute("room1", &msg1);
        use_case.execute("room2", &msg2);

        let room1_messages = mock_repo.load_messages("room1");
        let room2_messages = mock_repo.load_messages("room2");

        assert_eq!(room1_messages.len(), 1);
        assert_eq!(room1_messages[0].content, "Room 1 message");
        assert_eq!(room2_messages.len(), 1);
        assert_eq!(room2_messages[0].content, "Room 2 message");
    }
}
