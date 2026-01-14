use crate::application::services::UserService;
use yew::prelude::*;

// Save user_id to storage when it changes
pub fn use_user_storage(
    user_id: UseStateHandle<String>,
    user_service: UserService,
) {
    let user_id_clone = user_id.clone();
    let user_service_clone = user_service.clone();
    use_effect_with((), move |_| {
        user_service_clone.save_user_id(&(*user_id_clone));
    });
}
