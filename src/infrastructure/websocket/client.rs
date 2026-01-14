use gloo_net::websocket::futures::WebSocket;
use gloo_net::websocket::Message;
use futures_util::{StreamExt, SinkExt};
use wasm_bindgen_futures::spawn_local;
use serde_json;
use crate::infrastructure::websocket::message_types::ClientMessage;

pub type WebSocketSink = futures_util::stream::SplitSink<WebSocket, Message>;

pub struct WebSocketClient {
    url: String,
}

impl WebSocketClient {
    pub fn new(url: String) -> Self {
        Self { url }
    }

    pub fn connect<F>(&self, on_message: F) -> Result<WebSocketSink, String>
    where
        F: Fn(crate::infrastructure::websocket::message_types::ServerMessage) + 'static,
    {
        let ws = WebSocket::open(&self.url)
            .map_err(|e| format!("Failed to open WebSocket: {:?}", e))?;

        let (write, mut read) = ws.split();

        spawn_local(async move {
            while let Some(result) = read.next().await {
                match result {
                    Ok(Message::Text(text)) => {
                        if let Ok(server_msg) = serde_json::from_str::<crate::infrastructure::websocket::message_types::ServerMessage>(&text) {
                            on_message(server_msg);
                        } else {
                            gloo_console::log!(format!("Failed to parse message: {}", text));
                        }
                    }
                    Ok(Message::Bytes(_)) => {
                        // Handle binary messages if needed
                    }
                    Err(e) => {
                        gloo_console::log!(format!("WebSocket error: {:?}", e));
                    }
                }
            }
        });

        Ok(write)
    }

    pub async fn send_message(
        sink: &mut WebSocketSink,
        message: &ClientMessage,
    ) -> Result<(), String> {
        let json = serde_json::to_string(message)
            .map_err(|e| format!("Failed to serialize message: {:?}", e))?;
        sink.send(Message::Text(json))
            .await
            .map_err(|e| format!("Failed to send message: {:?}", e))?;
        Ok(())
    }
}

