mod domain;
mod application;
mod infrastructure;
mod presentation;
mod components;
mod styles;
mod shared;

use yew::prelude::*;
use gloo_net::websocket::futures::WebSocket;
use gloo_net::websocket::Message;
use futures_util::SinkExt;
use wasm_bindgen_futures::spawn_local;
use serde_json;
use std::rc::Rc;

// Import domain entities
use domain::entities::{ChatMessage, RoomInfo, UserInfo};
// Import infrastructure WebSocket types
use infrastructure::websocket::message_types::ClientMessage;
// Import infrastructure repositories
use infrastructure::storage::{LocalStorageMessageRepository, LocalStorageUserRepository};
// Import application services
use application::services::{MessageService, UserService};
// Import application use cases
use application::use_cases::{SendMessageUseCase, LoadMessagesUseCase};
// Import shared utilities
use shared::{DEFAULT_ROOM_ID, generate_uuid};
// Import components
use components::chat::*;
// Import presentation hooks
use presentation::hooks::{setup_websocket_connection, use_message_history};

#[function_component(App)]
fn app() -> Html {
    // Initialize repositories and services
    let message_repo = Rc::new(LocalStorageMessageRepository::new()) as Rc<dyn domain::repositories::MessageRepository>;
    let user_repo = Rc::new(LocalStorageUserRepository::new()) as Rc<dyn domain::repositories::UserRepository>;
    let message_service = MessageService::new(message_repo.clone());
    let user_service = UserService::new(user_repo);
    
    // Initialize use cases
    let send_message_use_case = SendMessageUseCase::new(message_repo.clone());
    let load_messages_use_case = LoadMessagesUseCase::new(message_repo.clone());
    
    // State management
    let messages = use_state(|| Vec::<ChatMessage>::new());
    let rooms = use_state(|| vec![RoomInfo {
        id: DEFAULT_ROOM_ID.to_string(),
        name: "General".to_string(),
        user_count: 0,
    }]);
    let current_room_id = use_state(|| DEFAULT_ROOM_ID.to_string());
    let users = use_state(|| Vec::<UserInfo>::new());
    let typing_users = use_state(|| Vec::<String>::new());
    let ws_write: std::rc::Rc<std::cell::RefCell<Option<futures_util::stream::SplitSink<WebSocket, Message>>>> = 
        use_mut_ref(|| None::<futures_util::stream::SplitSink<WebSocket, Message>>).into();
    let connection_status = use_state(|| "Connecting...".to_string());
    
    // Generate user_id using service
    let user_id = use_state(|| {
        user_service.get_or_create_user_id(generate_uuid)
    });
    
    // Save user_id to storage
    {
        let user_id_clone = user_id.clone();
        let user_service_clone = user_service.clone();
        use_effect_with((), move |_| {
            user_service_clone.save_user_id(&(*user_id_clone));
        });
    }
    
    let username = use_state(|| {
        let window = web_sys::window().expect("no global `window` exists");
        let performance = window.performance().expect("performance should be available");
        format!("User{}", performance.now() as u32)
    });
    let username_str = (*username).clone();
    let user_id_str = (*user_id).clone();
    
    // Add current user to users list on mount (fallback if server doesn't send user list)
    {
        let users_clone = users.clone();
        let user_id_str_clone = user_id_str.clone();
        let username_str_clone = username_str.clone();
        use_effect_with((), move |_| {
            let mut current = (*users_clone).clone();
            if !current.iter().any(|u| u.id == user_id_str_clone) {
                current.push(UserInfo {
                    id: user_id_str_clone.clone(),
                    username: username_str_clone.clone(),
                    status: domain::entities::UserStatus::Online,
                });
                users_clone.set(current);
                gloo_console::log!(format!("Added current user {} to users list", username_str_clone));
            }
        });
    }
    
    // Load message history for current room from storage (only on initial room load)
    {
        let messages_clone = messages.clone();
        let current_room_id_clone = current_room_id.clone();
        let load_use_case_clone = load_messages_use_case.clone();
        let messages_inner = messages_clone.clone();
        let load_use_case_inner = load_use_case_clone.clone();
        use_effect_with((*current_room_id_clone).clone(), move |room_id| {
            let current = (*messages_inner).clone();
            if current.is_empty() {
                let history = load_use_case_inner.execute(&room_id);
                if !history.is_empty() {
                    messages_inner.set(history);
                }
            }
        });
    }
    
    // WebSocket connection
    {
        let messages_clone = messages.clone();
        let users_clone = users.clone();
        let typing_users_clone = typing_users.clone();
        let ws_write_clone = ws_write.clone();
        let connection_status_clone = connection_status.clone();
        let current_room_id_clone = current_room_id.clone();
        let user_id_str_clone = user_id_str.clone();
        let username_str_clone = username_str.clone();
        let send_message_use_case_clone = send_message_use_case.clone();
        let message_service_clone = message_service.clone();
        
        setup_websocket_connection(
            messages_clone,
            users_clone,
            typing_users_clone,
            ws_write_clone,
            connection_status_clone,
            current_room_id_clone,
            user_id_str_clone,
            username_str_clone,
            send_message_use_case_clone,
            message_service_clone,
        );
    }
    
    // Send message handler
    let on_send_message = {
        let ws_write = ws_write.clone();
        let user_id_str = user_id_str.clone();
        let current_room_id = current_room_id.clone();
        let connection_status_clone = connection_status.clone();
        
        Callback::from(move |content: String| {
            let room_id = (*current_room_id).clone();
            let user_id = user_id_str.clone();
            
            gloo_console::log!(format!("[SendMessage] Attempting to send message: {}", content));
            
            let client_msg = ClientMessage::SendMessage {
                room_id: room_id.clone(),
                user_id: user_id.clone(),
                content: content.clone(),
            };
            let json = match serde_json::to_string(&client_msg) {
                Ok(j) => {
                    gloo_console::log!(format!("[SendMessage] Serialized message: {}", j));
                    j
                }
                Err(e) => {
                    gloo_console::log!(format!("[SendMessage] Failed to serialize message: {:?}", e));
                    return;
                }
            };
            let ws_write_clone = ws_write.clone();
            let connection_status_inner = connection_status_clone.clone();
            
            spawn_local(async move {
                gloo_console::log!("[SendMessage] Checking WebSocket write handle...");
                let mut borrow = ws_write_clone.borrow_mut();
                if let Some(ref mut write) = *borrow {
                    gloo_console::log!("[SendMessage] WebSocket write handle found, sending message...");
                    match write.send(Message::Text(json.clone())).await {
                        Ok(_) => {
                            gloo_console::log!(format!("[SendMessage] Message sent successfully: {}", json));
                        }
                        Err(e) => {
                            gloo_console::log!(format!("[SendMessage] Failed to send message: {:?}", e));
                            connection_status_inner.set("Disconnected".to_string());
                        }
                    }
                } else {
                    gloo_console::log!("[SendMessage] ERROR: WebSocket write handle is None - connection not established!");
                    gloo_console::log!(format!("[SendMessage] Connection status: {}", (*connection_status_inner).clone()));
                }
            });
        })
    };
    
    // Typing indicators
    let on_typing_start = {
        let ws_write = ws_write.clone();
        let current_room_id = current_room_id.clone();
        let user_id_str = user_id_str.clone();
        
        Callback::from(move |()| {
            let client_msg = ClientMessage::TypingStart {
                room_id: (*current_room_id).clone(),
                user_id: user_id_str.clone(),
            };
            let json = serde_json::to_string(&client_msg).expect("Failed to serialize");
            let ws_write_clone = ws_write.clone();
            
            spawn_local(async move {
                let mut borrow = ws_write_clone.borrow_mut();
                if let Some(ref mut write) = *borrow {
                    let _ = write.send(Message::Text(json)).await;
                }
            });
        })
    };
    
    let on_typing_stop = {
        let ws_write = ws_write.clone();
        let current_room_id = current_room_id.clone();
        let user_id_str = user_id_str.clone();
        
        Callback::from(move |()| {
            let client_msg = ClientMessage::TypingStop {
                room_id: (*current_room_id).clone(),
                user_id: user_id_str.clone(),
            };
            let json = serde_json::to_string(&client_msg).expect("Failed to serialize");
            let ws_write_clone = ws_write.clone();
            
            spawn_local(async move {
                let mut borrow = ws_write_clone.borrow_mut();
                if let Some(ref mut write) = *borrow {
                    let _ = write.send(Message::Text(json)).await;
                }
            });
        })
    };
    
    // Room selection
    let on_room_select = {
        let current_room_id = current_room_id.clone();
        let messages = messages.clone();
        let ws_write = ws_write.clone();
        let user_id_str = user_id_str.clone();
        let username_str = username_str.clone();
        
        Callback::from(move |room_id: String| {
            let old_room_id = (*current_room_id).clone();
            current_room_id.set(room_id.clone());
            
            if !old_room_id.is_empty() && old_room_id != room_id {
                let leave_msg = ClientMessage::LeaveRoom {
                    room_id: old_room_id.clone(),
                    user_id: user_id_str.clone(),
                };
                let leave_json = serde_json::to_string(&leave_msg).expect("Failed to serialize");
                let ws_write_leave = ws_write.clone();
                
                spawn_local(async move {
                    let mut borrow = ws_write_leave.borrow_mut();
                    if let Some(ref mut write) = *borrow {
                        let _ = write.send(Message::Text(leave_json)).await;
                    }
                });
            }
            
            let join_msg = ClientMessage::JoinRoom {
                room_id: room_id.clone(),
                user_id: user_id_str.clone(),
                username: username_str.clone(),
            };
            let join_json = serde_json::to_string(&join_msg).expect("Failed to serialize");
            let ws_write_join = ws_write.clone();
            
            spawn_local(async move {
                let mut borrow = ws_write_join.borrow_mut();
                if let Some(ref mut write) = *borrow {
                    let _ = write.send(Message::Text(join_json)).await;
                }
            });
            
            messages.set(Vec::new());
        })
    };
    
    // Room creation
    let on_room_create = {
        let rooms = rooms.clone();
        let current_room_id = current_room_id.clone();
        let on_room_select = on_room_select.clone();
        
        Callback::from(move |name: String| {
            let room = RoomInfo {
                id: name.to_lowercase().replace(" ", "-"),
                name: name.clone(),
                user_count: 0,
            };
            
            let mut current = (*rooms).clone();
            if !current.iter().any(|r| r.id == room.id) {
                current.push(room.clone());
                rooms.set(current);
            }
            
            on_room_select.emit(room.id);
        })
    };
    
    // Inject styles
    let styles = styles::get_shadcn_styles();
    
    html! {
        <>
            { Html::from_html_unchecked(AttrValue::from(styles)) }
            <div style="display: flex; height: 100vh; width: 100vw; font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif; background-color: hsl(0, 0%, 100%); overflow: hidden;">
                <div style="display: flex; flex-direction: column; width: 280px; min-width: 200px; border-right: 1px solid hsl(214.3, 31.8%, 91.4%); background-color: hsl(0, 0%, 100%); overflow: hidden;">
                    <div style="padding: 1.25rem; border-bottom: 1px solid hsl(214.3, 31.8%, 91.4%); background-color: hsl(0, 0%, 100%);">
                        <h1 style="font-size: 1.5rem; font-weight: 600; margin: 0 0 0.75rem 0; color: hsl(222.2, 47.4%, 11.2%);">
                            {"Chat App"}
                        </h1>
                        <div style="display: flex; align-items: center; gap: 0.5rem; font-size: 0.875rem; color: hsl(215.4, 16.3%, 46.9%); margin-bottom: 0.5rem;">
                            <div style={format!(
                                "width: 8px; height: 8px; border-radius: 50%; background-color: {}; flex-shrink: 0;",
                                if connection_status.contains("Connected") { "hsl(142.1, 76.2%, 36.3%)" } else { "hsl(0, 84.2%, 60.2%)" }
                            )}></div>
                            <span style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">{ (*connection_status).clone() }</span>
                        </div>
                        <div style="font-size: 0.75rem; color: hsl(215.4, 16.3%, 46.9%); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">
                            { format!("Logged in as: {}", username_str) }
                        </div>
                    </div>
                    <div style="flex: 1; overflow-y: auto; overflow-x: hidden;">
                        <RoomSelector
                            rooms={(*rooms).clone()}
                            current_room_id={(*current_room_id).clone()}
                            on_room_select={on_room_select}
                            on_room_create={Some(on_room_create)}
                        />
                    </div>
                    <div style="border-top: 1px solid hsl(214.3, 31.8%, 91.4%); max-height: 40%; min-height: 200px;">
                        <UserList
                            users={(*users).clone()}
                            typing_users={(*typing_users).clone()}
                        />
                    </div>
                </div>
                
                <div style="display: flex; flex-direction: column; flex: 1; min-width: 0; background-color: hsl(0, 0%, 100%); overflow: hidden;">
                    <div style="padding: 1rem 1.25rem; border-bottom: 1px solid hsl(214.3, 31.8%, 91.4%); background-color: hsl(0, 0%, 100%); flex-shrink: 0;">
                        <h2 style="font-size: 1.125rem; font-weight: 600; margin: 0; color: hsl(222.2, 47.4%, 11.2%); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">
                            { 
                                rooms.iter()
                                    .find(|r| r.id == *current_room_id)
                                    .map(|r| r.name.clone())
                                    .unwrap_or_else(|| "Unknown Room".to_string())
                            }
                        </h2>
                    </div>
                    <div style="flex: 1; display: flex; flex-direction: column; overflow: hidden; min-height: 0;">
                        <div style="flex: 1; overflow: hidden; min-height: 0;">
                            <MessageList
                                messages={(*messages).clone()}
                                current_username={username_str.clone()}
                            />
                        </div>
                        <TypingIndicator users={(*typing_users).clone()} />
                        <MessageInput
                            on_send={on_send_message}
                            on_typing_start={Some(on_typing_start)}
                            on_typing_stop={Some(on_typing_stop)}
                        />
                    </div>
                </div>
            </div>
        </>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
