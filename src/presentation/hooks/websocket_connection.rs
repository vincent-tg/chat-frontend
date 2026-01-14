use crate::domain::entities::ChatMessage;
use crate::infrastructure::websocket::message_types::{ClientMessage, ServerMessage};
use crate::presentation::hooks::websocket_handlers::handle_server_message;
use crate::application::services::MessageService;
use crate::application::use_cases::SendMessageUseCase;
use crate::shared::WS_URL;
use yew::prelude::*;
use gloo_net::websocket::futures::WebSocket;
use gloo_net::websocket::Message;
use futures_util::{StreamExt, SinkExt};
use wasm_bindgen_futures::spawn_local;
use serde_json;
use std::rc::Rc;
use std::cell::RefCell;

// Type alias for WebSocket write handle (use_mut_ref returns Rc<RefCell<T>>)
type WsWriteHandle = Rc<RefCell<Option<futures_util::stream::SplitSink<WebSocket, Message>>>>;

// Setup WebSocket connection and message handling with retry logic
pub fn setup_websocket_connection(
    messages: UseStateHandle<Vec<ChatMessage>>,
    users: UseStateHandle<Vec<crate::domain::entities::UserInfo>>,
    typing_users: UseStateHandle<Vec<String>>,
    ws_write: WsWriteHandle,
    connection_status: UseStateHandle<String>,
    current_room_id: UseStateHandle<String>,
    user_id_str: String,
    username_str: String,
    send_message_use_case: SendMessageUseCase,
    message_service: MessageService,
) {
    use_effect_with((), move |_| {
        gloo_console::log!("[WebSocket] ===== use_effect_with hook called - setting up connection =====");
        gloo_console::log!(format!("[WebSocket] WebSocket URL: {}", WS_URL));
        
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

        // Set initial status immediately (synchronously) to trigger re-render
        connection_status.set("Connecting...".to_string());
        gloo_console::log!(format!("[WebSocket] Initial status set to 'Connecting...'"));
        gloo_console::log!(format!("[WebSocket] About to spawn async connection block"));

        // Retry connection with exponential backoff
        gloo_console::log!("[WebSocket] Calling spawn_local to start async connection...");
        spawn_local(async move {
            gloo_console::log!("[WebSocket] ===== Async block STARTED ======");
            let mut retry_count = 0;
            const MAX_RETRIES: u32 = 5;
            const INITIAL_DELAY_MS: u64 = 1000;

            loop {
                let attempt_num = retry_count + 1;
                gloo_console::log!(format!("[WebSocket] Attempt {}: Connecting to {}", attempt_num, WS_URL));
                let status_msg = format!("Connecting... (attempt {})", attempt_num);
                connection_status_clone.set(status_msg.clone());
                gloo_console::log!(format!("[WebSocket] Status set to: {}", status_msg));

                gloo_console::log!(format!("[WebSocket] Calling WebSocket::open({})", WS_URL));
                let result = WebSocket::open(WS_URL);
                gloo_console::log!(format!("[WebSocket] WebSocket::open() returned: {:?}", result.is_ok()));
                
                match result {
                    Ok(ws) => {
                        gloo_console::log!("[WebSocket] WebSocket::open() returned Ok - attempting to establish connection");
                        connection_status_clone.set("Connected".to_string());
                        gloo_console::log!("[WebSocket] Status updated to 'Connected'");
                        let (write, mut read) = ws.split();
                        {
                            let mut borrow = ws_write_clone.borrow_mut();
                            *borrow = Some(write);
                            gloo_console::log!("[WebSocket] Write handle stored in RefCell - connection ready for sending");
                        }

                        // Send join_room message on connection
                        send_join_room_on_connect(
                            current_room_id_clone.clone(),
                            user_id_str_clone.clone(),
                            username_str_clone.clone(),
                            ws_write_clone.clone(),
                        );

                        // Handle incoming messages
                        let messages_inner = messages_clone.clone();
                        let users_inner = users_clone.clone();
                        let typing_users_inner = typing_users_clone.clone();
                        let connection_status_inner = connection_status_clone.clone();
                        let current_room_id_inner = current_room_id_clone.clone();
                        let user_id_str_inner = user_id_str_clone.clone();
                        let send_message_use_case_inner = send_message_use_case_clone.clone();
                        let message_service_inner = message_service_clone.clone();

                        spawn_local(async move {
                            gloo_console::log!("Starting to listen for WebSocket messages");
                            while let Some(result) = read.next().await {
                                match result {
                                    Ok(Message::Text(text)) => {
                                        gloo_console::log!(format!("Received WebSocket text message: {}", text));
                                        if let Ok(server_msg) = serde_json::from_str::<ServerMessage>(&text) {
                                            handle_server_message(
                                                server_msg,
                                                &(*current_room_id_inner),
                                                &user_id_str_inner,
                                                &messages_inner,
                                                &users_inner,
                                                &typing_users_inner,
                                                &send_message_use_case_inner,
                                                &message_service_inner,
                                            );
                                        } else {
                                            gloo_console::log!(format!("Failed to parse message as ServerMessage: {}", text));
                                        }
                                    }
                                    Ok(Message::Bytes(bytes)) => {
                                        gloo_console::log!(format!("Received WebSocket binary message: {} bytes", bytes.len()));
                                    }
                                    Err(e) => {
                                        gloo_console::log!(format!("WebSocket error: {:?}", e));
                                        connection_status_inner.set("Disconnected".to_string());
                                    }
                                }
                            }
                            gloo_console::log!("WebSocket stream ended, connection lost");
                            connection_status_inner.set("Disconnected".to_string());
                        });

                        // Connection successful, break retry loop
                        break;
                    }
                    Err(e) => {
                        retry_count += 1;
                        let error_msg = format!("Connection failed: {:?}", e);
                        gloo_console::log!(format!("[WebSocket] ERROR: WebSocket::open() failed: {}", error_msg));
                        gloo_console::log!(format!("[WebSocket] WebSocket URL was: {}", WS_URL));
                        gloo_console::log!(format!("[WebSocket] Error type: {:?}", e));
                        gloo_console::log!(format!("[WebSocket] Error details: {:?}", e));

                        if retry_count >= MAX_RETRIES {
                            let final_error = format!("{} (max retries reached)", error_msg);
                            gloo_console::log!("Max retries reached, stopping connection attempts");
                            connection_status_clone.set(final_error);
                            // Force a small delay to ensure the status update is processed
                            gloo_timers::future::sleep(std::time::Duration::from_millis(100)).await;
                            break;
                        } else {
                            // Fix exponential backoff: 1s, 2s, 4s, 8s, 16s
                            let delay_ms = if retry_count == 1 {
                                INITIAL_DELAY_MS
                            } else {
                                INITIAL_DELAY_MS * (1 << (retry_count - 1))
                            };
                            let retry_status = format!("{} (retrying in {}ms...)", error_msg, delay_ms);
                            connection_status_clone.set(retry_status);
                            gloo_console::log!(format!("Retrying in {}ms... (attempt {}/{})", delay_ms, retry_count, MAX_RETRIES));
                            gloo_timers::future::sleep(std::time::Duration::from_millis(delay_ms)).await;
                        }
                    }
                }
            }
        });

        || ()
    });
}

fn send_join_room_on_connect(
    current_room_id: UseStateHandle<String>,
    user_id: String,
    username: String,
    ws_write: WsWriteHandle,
) {
    spawn_local(async move {
        gloo_console::log!("Waiting before sending join room message...");
        gloo_timers::future::sleep(std::time::Duration::from_millis(100)).await;

        let room_id = (*current_room_id).clone();
        let join_msg = ClientMessage::JoinRoom {
            room_id: room_id.clone(),
            user_id: user_id.clone(),
            username: username.clone(),
        };
        let json = serde_json::to_string(&join_msg).expect("Failed to serialize");
        gloo_console::log!(format!("Prepared join room message: {}", json));

        let mut borrow = ws_write.borrow_mut();
        if let Some(ref mut write) = *borrow {
            gloo_console::log!("Sending join room message...");
            if let Err(e) = write.send(Message::Text(json.clone())).await {
                gloo_console::log!(format!("Failed to send join message: {:?}", e));
            } else {
                gloo_console::log!(format!("Join room message sent successfully for room: {}, user: {}", room_id, username));
            }
        } else {
            gloo_console::log!("WebSocket write handle not available - connection may not be ready yet");
        }
    });
}
