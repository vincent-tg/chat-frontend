use crate::domain::repositories::UserRepository;

const USER_ID_STORAGE_KEY: &str = "user_id";

pub struct LocalStorageUserRepository;

impl LocalStorageUserRepository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for LocalStorageUserRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl UserRepository for LocalStorageUserRepository {
    fn save_user_id(&self, user_id: &str) {
        let window = web_sys::window().expect("no global `window` exists");
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(USER_ID_STORAGE_KEY, user_id);
        }
    }

    fn load_user_id(&self) -> Option<String> {
        let window = web_sys::window().expect("no global `window` exists");
        if let Ok(Some(storage)) = window.local_storage() {
            if let Ok(Some(stored_id)) = storage.get_item(USER_ID_STORAGE_KEY) {
                return Some(stored_id);
            }
        }
        None
    }
}

