// Integration tests for message sending, receiving, and history loading
// These tests verify the complete flow through multiple layers

use test_wasm::domain::entities::ChatMessage;
use test_wasm::application::services::MessageService;
use test_wasm::application::use_cases::send_message::SendMessageUseCase;
use test_wasm::application::use_cases::load_messages::LoadMessagesUseCase;
use test_wasm::domain::repositories::MessageRepository;
use std::sync::{Mutex, Arc};
use std::collections::HashMap;
use std::rc::Rc;

// Mock repository for integration testing
#[derive(Clone)]
struct MockMessageRepository {
    messages: Arc<Mutex<HashMap<String, Vec<ChatMessage>>>>,
}

impl MockMessageRepository {
    fn new() -> Self {
        Self {
            messages: Arc::new(Mutex::new(HashMap::new())),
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

fn create_test_message(id: &str, content: &str, timestamp: u64, room_id: &str) -> ChatMessage {
    ChatMessage {
        id: id.to_string(),
        room_id: room_id.to_string(),
        user_id: "user1".to_string(),
        username: "TestUser".to_string(),
        content: content.to_string(),
        timestamp,
    }
}

#[test]
fn test_send_and_receive_message_flow() {
    let mock_repo = MockMessageRepository::new();
    let message_service = MessageService::new(Rc::new(mock_repo.clone()));
    let send_use_case = SendMessageUseCase::new(mock_repo.clone());
    let load_use_case = LoadMessagesUseCase::new(mock_repo.clone());
    let room_id = "test_room";

    // Step 1: Send a message
    let message = create_test_message("msg1", "Hello, world!", 1000, room_id);
    send_use_case.execute(room_id, &message);

    // Step 2: Receive/load the message
    let loaded_messages = load_use_case.execute(room_id);

    // Step 3: Verify message was saved and can be loaded
    assert_eq!(loaded_messages.len(), 1);
    assert_eq!(loaded_messages[0].id, "msg1");
    assert_eq!(loaded_messages[0].content, "Hello, world!");

    // Step 4: Verify message is also accessible via service
    let service_messages = message_service.load_messages(room_id);
    assert_eq!(service_messages.len(), 1);
    assert_eq!(service_messages[0].id, "msg1");
}

#[test]
fn test_send_multiple_messages_and_load_history() {
    let mock_repo = MockMessageRepository::new();
    let message_service = MessageService::new(Rc::new(mock_repo.clone()));
    let send_use_case = SendMessageUseCase::new(mock_repo.clone());
    let load_use_case = LoadMessagesUseCase::new(mock_repo.clone());
    let room_id = "history_room";

    // Send multiple messages
    let messages = vec![
        create_test_message("msg1", "First message", 1000, room_id),
        create_test_message("msg2", "Second message", 2000, room_id),
        create_test_message("msg3", "Third message", 3000, room_id),
        create_test_message("msg4", "Fourth message", 4000, room_id),
        create_test_message("msg5", "Fifth message", 5000, room_id),
    ];

    for msg in &messages {
        send_use_case.execute(room_id, msg);
    }

    // Load chat history
    let history = load_use_case.execute(room_id);

    assert_eq!(history.len(), 5);
    assert_eq!(history[0].content, "First message");
    assert_eq!(history[4].content, "Fifth message");

    // Verify via service as well
    let service_history = message_service.load_messages(room_id);
    assert_eq!(service_history.len(), 5);
}

#[test]
fn test_receive_message_and_merge_with_history() {
    let mock_repo = MockMessageRepository::new();
    let message_service = MessageService::new(Rc::new(mock_repo.clone()));
    let room_id = "merge_room";

    // Simulate existing chat history
    let existing_messages = vec![
        create_test_message("msg1", "Old message 1", 1000, room_id),
        create_test_message("msg2", "Old message 2", 2000, room_id),
    ];

    for msg in &existing_messages {
        message_service.save_message(room_id, msg);
    }

    // Simulate receiving new messages from server
    let new_messages = vec![
        create_test_message("msg2", "Old message 2", 2000, room_id), // Duplicate
        create_test_message("msg3", "New message 3", 3000, room_id),  // New
        create_test_message("msg4", "New message 4", 4000, room_id),  // New
    ];

    // Merge new messages with existing
    let existing = message_service.load_messages(room_id);
    let existing_ids: std::collections::HashSet<String> = existing.iter().map(|m| m.id.clone()).collect();
    let merged = message_service.merge_messages(existing, new_messages.clone());

    // Save only the new messages (not duplicates)
    for msg in &new_messages {
        // Only save if it's not a duplicate
        if !existing_ids.contains(&msg.id) {
            message_service.save_message(room_id, msg);
        }
    }

    // Verify final state
    let final_messages = message_service.load_messages(room_id);
    assert_eq!(final_messages.len(), 4); // 2 existing + 2 new (duplicate ignored)
    assert_eq!(final_messages[0].id, "msg1");
    assert_eq!(final_messages[1].id, "msg2");
    assert_eq!(final_messages[2].id, "msg3");
    assert_eq!(final_messages[3].id, "msg4");
}

#[test]
fn test_receive_message_after_history_load() {
    let mock_repo = MockMessageRepository::new();
    let message_service = MessageService::new(Rc::new(mock_repo.clone()));
    let send_use_case = SendMessageUseCase::new(mock_repo.clone());
    let load_use_case = LoadMessagesUseCase::new(mock_repo.clone());
    let room_id = "receive_room";

    // Step 1: Load initial history (empty)
    let initial_history = load_use_case.execute(room_id);
    assert_eq!(initial_history.len(), 0);

    // Step 2: Simulate receiving history from server
    let history_messages = vec![
        create_test_message("msg1", "History 1", 1000, room_id),
        create_test_message("msg2", "History 2", 2000, room_id),
    ];

    let merged = message_service.merge_messages(initial_history, history_messages.clone());
    for msg in &merged {
        message_service.save_message(room_id, msg);
    }

    // Step 3: Receive a new message
    let new_message = create_test_message("msg3", "New message", 3000, room_id);
    send_use_case.execute(room_id, &new_message);

    // Step 4: Verify final state has both history and new message
    let final_messages = load_use_case.execute(room_id);
    assert_eq!(final_messages.len(), 3);
    assert_eq!(final_messages[0].id, "msg1");
    assert_eq!(final_messages[1].id, "msg2");
    assert_eq!(final_messages[2].id, "msg3");
}

#[test]
fn test_message_ordering_preserved() {
    let mock_repo = MockMessageRepository::new();
    let message_service = MessageService::new(Rc::new(mock_repo.clone()));
    let room_id = "ordered_room";

    // Send messages in non-sequential timestamp order
    let messages = vec![
        create_test_message("msg3", "Third", 3000, room_id),
        create_test_message("msg1", "First", 1000, room_id),
        create_test_message("msg4", "Fourth", 4000, room_id),
        create_test_message("msg2", "Second", 2000, room_id),
    ];

    for msg in &messages {
        message_service.save_message(room_id, msg);
    }

    // Load and verify they're sorted by timestamp after merge
    let existing = message_service.load_messages(room_id);
    let sorted = message_service.merge_messages(Vec::new(), existing);

    assert_eq!(sorted.len(), 4);
    assert_eq!(sorted[0].id, "msg1");
    assert_eq!(sorted[1].id, "msg2");
    assert_eq!(sorted[2].id, "msg3");
    assert_eq!(sorted[3].id, "msg4");
}
