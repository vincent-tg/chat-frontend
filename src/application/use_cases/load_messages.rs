use crate::domain::entities::ChatMessage;
use crate::domain::repositories::MessageRepository;
use std::rc::Rc;

// Use case: Load messages for a room
pub struct LoadMessagesUseCase {
    message_repo: Rc<dyn MessageRepository>,
}

impl LoadMessagesUseCase {
    pub fn new(message_repo: Rc<dyn MessageRepository>) -> Self {
        Self { message_repo }
    }

    pub fn execute(&self, room_id: &str) -> Vec<ChatMessage> {
        self.message_repo.load_messages(room_id)
    }
}

impl Clone for LoadMessagesUseCase {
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

    }

    impl MessageRepository for MockMessageRepository {
        fn save_message(&self, room_id: &str, message: &ChatMessage) {
            let mut msgs = self.messages.lock().unwrap();
            let room_messages = msgs.entry(room_id.to_string()).or_insert_with(Vec::new);
            room_messages.push(message.clone());
        }

        fn load_messages(&self, room_id: &str) -> Vec<ChatMessage> {
            let msgs = self.messages.lock().unwrap();
            msgs.get(room_id).cloned().unwrap_or_default()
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
    fn test_load_messages_empty_room() {
        let mock_repo = Rc::new(MockMessageRepository::new()) as Rc<dyn MessageRepository>;
        let use_case = LoadMessagesUseCase::new(mock_repo);
        let room_id = "empty_room";

        let messages = use_case.execute(room_id);

        assert_eq!(messages.len(), 0);
    }

    #[test]
    fn test_load_messages_with_history() {
        let mock_repo = Rc::new(MockMessageRepository::new()) as Rc<dyn MessageRepository>;
        let room_id = "history_room";

        // Pre-populate with chat history
        let msg1 = create_test_message("msg1", "First message", 1000);
        let msg2 = create_test_message("msg2", "Second message", 2000);
        let msg3 = create_test_message("msg3", "Third message", 3000);

        mock_repo.save_message(room_id, &msg1);
        mock_repo.save_message(room_id, &msg2);
        mock_repo.save_message(room_id, &msg3);

        let use_case = LoadMessagesUseCase::new(mock_repo);
        let messages = use_case.execute(room_id);

        assert_eq!(messages.len(), 3);
        assert_eq!(messages[0].id, "msg1");
        assert_eq!(messages[0].content, "First message");
        assert_eq!(messages[1].id, "msg2");
        assert_eq!(messages[1].content, "Second message");
        assert_eq!(messages[2].id, "msg3");
        assert_eq!(messages[2].content, "Third message");
    }

    #[test]
    fn test_load_messages_large_history() {
        let mock_repo = Rc::new(MockMessageRepository::new()) as Rc<dyn MessageRepository>;
        let room_id = "large_history_room";

        // Create a large chat history
        for i in 0..50 {
            let msg = create_test_message(
                &format!("msg{}", i),
                &format!("Message {}", i),
                i as u64 * 1000,
            );
            mock_repo.save_message(room_id, &msg);
        }

        let use_case = LoadMessagesUseCase::new(mock_repo);
        let messages = use_case.execute(room_id);

        assert_eq!(messages.len(), 50);
        assert_eq!(messages[0].id, "msg0");
        assert_eq!(messages[49].id, "msg49");
    }

    #[test]
    fn test_load_messages_different_rooms() {
        let mock_repo = Rc::new(MockMessageRepository::new()) as Rc<dyn MessageRepository>;

        // Add messages to different rooms
        mock_repo.save_message("room1", &create_test_message("msg1", "Room 1", 1000));
        mock_repo.save_message("room2", &create_test_message("msg2", "Room 2", 2000));
        mock_repo.save_message("room2", &create_test_message("msg3", "Room 2 again", 3000));

        let use_case = LoadMessagesUseCase::new(mock_repo);

        let room1_messages = use_case.execute("room1");
        let room2_messages = use_case.execute("room2");

        assert_eq!(room1_messages.len(), 1);
        assert_eq!(room1_messages[0].content, "Room 1");

        assert_eq!(room2_messages.len(), 2);
        assert_eq!(room2_messages[0].content, "Room 2");
        assert_eq!(room2_messages[1].content, "Room 2 again");
    }

    #[test]
    fn test_load_messages_preserves_order() {
        let mock_repo = Rc::new(MockMessageRepository::new()) as Rc<dyn MessageRepository>;
        let room_id = "ordered_room";

        // Add messages in non-sequential order
        mock_repo.save_message(room_id, &create_test_message("msg3", "Third", 3000));
        mock_repo.save_message(room_id, &create_test_message("msg1", "First", 1000));
        mock_repo.save_message(room_id, &create_test_message("msg2", "Second", 2000));

        let use_case = LoadMessagesUseCase::new(mock_repo);
        let messages = use_case.execute(room_id);

        // Messages should be in the order they were added (not sorted by timestamp)
        assert_eq!(messages.len(), 3);
        assert_eq!(messages[0].id, "msg3");
        assert_eq!(messages[1].id, "msg1");
        assert_eq!(messages[2].id, "msg2");
    }
}
