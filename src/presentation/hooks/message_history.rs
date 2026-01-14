use crate::domain::entities::ChatMessage;
use crate::application::use_cases::LoadMessagesUseCase;
use yew::prelude::*;

// Load message history when room changes
pub fn use_message_history(
    messages: UseStateHandle<Vec<ChatMessage>>,
    current_room_id: UseStateHandle<String>,
    load_messages_use_case: LoadMessagesUseCase,
) {
    let messages_clone = messages.clone();
    let load_use_case_clone = load_messages_use_case.clone();
    use_effect_with((*current_room_id).clone(), move |room_id| {
        let current = (*messages_clone).clone();
        if current.is_empty() {
            let history = load_use_case_clone.execute(&room_id);
            if !history.is_empty() {
                messages_clone.set(history);
            }
        }
    });
}
