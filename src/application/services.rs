use crate::domain::entities::ChatMessage;
use crate::domain::repositories::{MessageRepository, UserRepository};
use std::collections::HashSet;
use std::rc::Rc;

// Application services - orchestrate domain logic

pub struct MessageService {
    message_repo: Rc<dyn MessageRepository>,
}

impl MessageService {
    pub fn new(message_repo: Rc<dyn MessageRepository>) -> Self {
        Self { message_repo }
    }

    pub fn save_message(&self, room_id: &str, message: &ChatMessage) {
        self.message_repo.save_message(room_id, message);
    }

    pub fn load_messages(&self, room_id: &str) -> Vec<ChatMessage> {
        self.message_repo.load_messages(room_id)
    }

    pub fn merge_messages(
        &self,
        existing: Vec<ChatMessage>,
        new_messages: Vec<ChatMessage>,
    ) -> Vec<ChatMessage> {
        let mut current = existing;
        let mut existing_ids: HashSet<String> = current
            .iter()
            .map(|m| m.id.clone())
            .collect();

        for msg in new_messages {
            if !existing_ids.contains(&msg.id) {
                current.push(msg.clone());
                existing_ids.insert(msg.id.clone());
            }
        }

        current.sort_by_key(|m| m.timestamp);
        current
    }
}

impl Clone for MessageService {
    fn clone(&self) -> Self {
        Self {
            message_repo: self.message_repo.clone(),
        }
    }
}

pub struct UserService {
    user_repo: Rc<dyn UserRepository>,
}

impl UserService {
    pub fn new(user_repo: Rc<dyn UserRepository>) -> Self {
        Self { user_repo }
    }

    pub fn get_or_create_user_id(&self, generate_fn: fn() -> String) -> String {
        if let Some(id) = self.user_repo.load_user_id() {
            id
        } else {
            let new_id = generate_fn();
            self.user_repo.save_user_id(&new_id);
            new_id
        }
    }

    pub fn save_user_id(&self, user_id: &str) {
        self.user_repo.save_user_id(user_id);
    }
}

impl Clone for UserService {
    fn clone(&self) -> Self {
        Self {
            user_repo: self.user_repo.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::entities::ChatMessage;
    use std::sync::Mutex;
    use std::rc::Rc;
    use std::collections::HashMap;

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
    fn test_message_service_save_and_load() {
        let mock_repo = Rc::new(MockMessageRepository::new());
        let service = MessageService::new(mock_repo);
        let room_id = "test_room";

        let message = create_test_message("msg1", "Hello, world!", 1000);

        // Save message
        service.save_message(room_id, &message);

        // Load messages
        let loaded = service.load_messages(room_id);

        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, "msg1");
        assert_eq!(loaded[0].content, "Hello, world!");
    }

    #[test]
    fn test_message_service_merge_messages() {
        let mock_repo = Rc::new(MockMessageRepository::new());
        let service = MessageService::new(mock_repo);

        // Existing messages
        let existing = vec![
            create_test_message("msg1", "First", 1000),
            create_test_message("msg2", "Second", 2000),
        ];

        // New messages (one duplicate, one new)
        let new_messages = vec![
            create_test_message("msg2", "Second", 2000), // Duplicate
            create_test_message("msg3", "Third", 3000),  // New
        ];

        let merged = service.merge_messages(existing, new_messages);

        assert_eq!(merged.len(), 3);
        assert_eq!(merged[0].id, "msg1");
        assert_eq!(merged[1].id, "msg2");
        assert_eq!(merged[2].id, "msg3");
    }

    #[test]
    fn test_message_service_merge_preserves_order() {
        let mock_repo = Rc::new(MockMessageRepository::new());
        let service = MessageService::new(mock_repo);

        // Existing messages
        let existing = vec![
            create_test_message("msg1", "First", 1000),
            create_test_message("msg3", "Third", 3000),
        ];

        // New messages with different timestamps
        let new_messages = vec![
            create_test_message("msg2", "Second", 2000),
            create_test_message("msg4", "Fourth", 4000),
        ];

        let merged = service.merge_messages(existing, new_messages);

        assert_eq!(merged.len(), 4);
        // Should be sorted by timestamp
        assert_eq!(merged[0].id, "msg1");
        assert_eq!(merged[1].id, "msg2");
        assert_eq!(merged[2].id, "msg3");
        assert_eq!(merged[3].id, "msg4");
    }

    #[test]
    fn test_message_service_merge_empty_existing() {
        let mock_repo = Rc::new(MockMessageRepository::new());
        let service = MessageService::new(mock_repo);

        let existing = vec![];
        let new_messages = vec![
            create_test_message("msg1", "First", 1000),
            create_test_message("msg2", "Second", 2000),
        ];

        let merged = service.merge_messages(existing, new_messages);

        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].id, "msg1");
        assert_eq!(merged[1].id, "msg2");
    }

    #[test]
    fn test_message_service_merge_empty_new() {
        let mock_repo = Rc::new(MockMessageRepository::new());
        let service = MessageService::new(mock_repo);

        let existing = vec![
            create_test_message("msg1", "First", 1000),
            create_test_message("msg2", "Second", 2000),
        ];
        let new_messages = vec![];

        let merged = service.merge_messages(existing, new_messages);

        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].id, "msg1");
        assert_eq!(merged[1].id, "msg2");
    }

    #[test]
    fn test_message_service_chat_history_loading() {
        let mock_repo = Rc::new(MockMessageRepository::new());
        let service = MessageService::new(mock_repo);
        let room_id = "history_room";

        // Save multiple messages to simulate chat history
        let messages = vec![
            create_test_message("msg1", "Message 1", 1000),
            create_test_message("msg2", "Message 2", 2000),
            create_test_message("msg3", "Message 3", 3000),
            create_test_message("msg4", "Message 4", 4000),
            create_test_message("msg5", "Message 5", 5000),
        ];

        for msg in &messages {
            service.save_message(room_id, msg);
        }

        // Load chat history
        let history = service.load_messages(room_id);

        assert_eq!(history.len(), 5);
        assert_eq!(history[0].content, "Message 1");
        assert_eq!(history[4].content, "Message 5");
    }
}
