# Complete WebApp Startup Flow

This document describes the complete flow of code execution when the webapp starts, from initialization to ready state.

## Entry Point

### `main()` function (src/main.rs:384-386)
```rust
fn main() {
    yew::Renderer::<App>::new().render();
}
```
- **Purpose**: Entry point that renders the Yew App component
- **When**: Called when WASM module loads in browser

---

## Phase 1: Component Initialization

### `App` Component Mount (src/main.rs:34-45)

**Step 1.1: Initialize Repositories**
```rust
let message_repo = Rc::new(LocalStorageMessageRepository::new()) as Rc<dyn MessageRepository>;
let user_repo = Rc::new(LocalStorageUserRepository::new()) as Rc<dyn UserRepository>;
```
- Creates LocalStorage-backed repositories for messages and users
- Wraps in `Rc` for shared ownership

**Step 1.2: Initialize Services**
```rust
let message_service = MessageService::new(message_repo.clone());
let user_service = UserService::new(user_repo);
```
- Creates application services that orchestrate repository operations
- `MessageService`: Handles message save/load/merge operations
- `UserService`: Handles user ID management

**Step 1.3: Initialize Use Cases**
```rust
let send_message_use_case = SendMessageUseCase::new(message_repo.clone());
let load_messages_use_case = LoadMessagesUseCase::new(message_repo.clone());
```
- Creates use cases for business workflows
- `SendMessageUseCase`: Handles sending messages
- `LoadMessagesUseCase`: Handles loading message history

**Step 1.4: Initialize State**
```rust
let messages = use_state(|| Vec::<ChatMessage>::new());
let rooms = use_state(|| vec![RoomInfo { id: "general", name: "General", user_count: 0 }]);
let current_room_id = use_state(|| "general".to_string());
let users = use_state(|| Vec::<UserInfo>::new());
let typing_users = use_state(|| Vec::<String>::new());
let ws_write = use_mut_ref(|| None::<SplitSink<WebSocket, Message>>).into();
let connection_status = use_state(|| "Connecting...".to_string());
```
- Initializes all component state using Yew hooks
- `ws_write`: Mutable reference to WebSocket write handle (starts as `None`)

---

## Phase 2: User Identity Setup

### Step 2.1: Generate/Load User ID (src/main.rs:60-63)
```rust
let user_id = use_state(|| {
    user_service.get_or_create_user_id(generate_uuid)
});
```
- **Flow**:
  1. Checks if user ID exists in localStorage
  2. If exists: loads it
  3. If not: generates new UUID and saves it
- **When**: Executes synchronously during component initialization

### Step 2.2: Save User ID to Storage (src/main.rs:65-72)
```rust
use_effect_with((), move |_| {
    user_service_clone.save_user_id(&(*user_id_clone));
});
```
- **Flow**: Saves user ID to localStorage after component mounts
- **When**: Executes once after first render (use_effect_with with empty deps)

### Step 2.3: Generate Username (src/main.rs:74-78)
```rust
let username = use_state(|| {
    let window = web_sys::window().expect("no global `window` exists");
    let performance = window.performance().expect("performance should be available");
    format!("User{}", performance.now() as u32)
});
```
- **Flow**: Generates username based on browser performance timestamp
- **When**: Executes synchronously during component initialization

---

## Phase 3: UI State Initialization

### Step 3.1: Add Current User to Users List (src/main.rs:82-99)
```rust
use_effect_with((), move |_| {
    let mut current = (*users_clone).clone();
    if !current.iter().any(|u| u.id == user_id_str_clone) {
        current.push(UserInfo {
            id: user_id_str_clone.clone(),
            username: username_str_clone.clone(),
            status: UserStatus::Online,
        });
        users_clone.set(current);
    }
});
```
- **Flow**: Adds current user to the users list as a fallback
- **Purpose**: Ensures user appears in list even if server doesn't send user list
- **When**: Executes once after first render

### Step 3.2: Load Message History (src/main.rs:101-117)
```rust
use_effect_with((*current_room_id_clone).clone(), move |room_id| {
    let current = (*messages_inner).clone();
    if current.is_empty() {
        let history = load_use_case_inner.execute(&room_id);
        if !history.is_empty() {
            messages_inner.set(history);
        }
    }
});
```
- **Flow**:
  1. Checks if messages list is empty
  2. If empty: Uses `LoadMessagesUseCase` to load from localStorage
  3. Sets loaded messages to state
- **When**: Executes when `current_room_id` changes (initially on mount)
- **Use Case**: `LoadMessagesUseCase.execute(room_id)` → `message_repo.load_messages(room_id)`

---

## Phase 4: WebSocket Connection Setup

### Step 4.1: Call setup_websocket_connection (src/main.rs:119-144)
```rust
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
```
- **When**: Executes during component initialization
- **Purpose**: Sets up WebSocket connection and message handling

### Step 4.2: use_effect_with Hook (src/presentation/hooks/websocket_connection.rs:32-51)
```rust
use_effect_with((), move |_| {
    gloo_console::log!("[WebSocket] ===== use_effect_with hook called =====");
    connection_status.set("Connecting...".to_string());
    // ... clone all dependencies
    spawn_local(async move { /* connection logic */ });
});
```
- **When**: Executes once after first render
- **Logs**: `[WebSocket] ===== use_effect_with hook called =====`
- **Sets**: Connection status to "Connecting..."

### Step 4.3: Async Connection Block Starts (src/presentation/hooks/websocket_connection.rs:54-55)
```rust
spawn_local(async move {
    gloo_console::log!("[WebSocket] ===== Async block STARTED ======");
    // ... connection retry loop
});
```
- **When**: Executes immediately after spawn_local is called
- **Logs**: `[WebSocket] ===== Async block STARTED ======`

### Step 4.4: Connection Retry Loop (src/presentation/hooks/websocket_connection.rs:60-167)

**Attempt 1:**
```rust
loop {
    let attempt_num = retry_count + 1; // 1
    gloo_console::log!(format!("[WebSocket] Attempt {}: Connecting to {}", attempt_num, WS_URL));
    connection_status_clone.set(format!("Connecting... (attempt {})", attempt_num));
    
    let result = WebSocket::open(WS_URL);
    gloo_console::log!(format!("[WebSocket] WebSocket::open() returned: {:?}", result.is_ok()));
```
- **Logs**: 
  - `[WebSocket] Attempt 1: Connecting to ws://127.0.0.1:3000/ws`
  - `[WebSocket] Status set to: Connecting... (attempt 1)`
  - `[WebSocket] Calling WebSocket::open(ws://127.0.0.1:3000/ws)`
  - `[WebSocket] WebSocket::open() returned: true/false`

**If Success (Ok(ws)):**
```rust
Ok(ws) => {
    gloo_console::log!("[WebSocket] WebSocket::open() returned Ok");
    connection_status_clone.set("Connected".to_string());
    let (write, mut read) = ws.split();
    {
        let mut borrow = ws_write_clone.borrow_mut();
        *borrow = Some(write); // Store write handle
        gloo_console::log!("[WebSocket] Write handle stored in RefCell");
    }
    // Send join_room message
    // Start message listener
    break; // Exit retry loop
}
```
- **Logs**: 
  - `[WebSocket] WebSocket::open() returned Ok`
  - `[WebSocket] Status updated to 'Connected'`
  - `[WebSocket] Write handle stored in RefCell - connection ready for sending`
- **Actions**:
  1. Updates status to "Connected"
  2. Splits WebSocket into read/write streams
  3. Stores write handle in `ws_write` RefCell
  4. Sends join_room message
  5. Starts message listener loop
  6. Breaks out of retry loop

**If Failure (Err(e)):**
```rust
Err(e) => {
    retry_count += 1;
    gloo_console::log!(format!("[WebSocket] ERROR: WebSocket::open() failed: {}", error_msg));
    // ... retry logic with exponential backoff
    if retry_count >= MAX_RETRIES {
        connection_status_clone.set(final_error);
        break;
    } else {
        // Wait and retry
        gloo_timers::future::sleep(delay_ms).await;
    }
}
```
- **Logs**: 
  - `[WebSocket] ERROR: WebSocket::open() failed: Connection failed: ...`
  - `[WebSocket] Retrying in 1000ms... (attempt 1/5)`
- **Retry Schedule**: 1s, 2s, 4s, 8s, 16s (exponential backoff)
- **Max Retries**: 5 attempts

### Step 4.5: Send Join Room Message (src/presentation/hooks/websocket_connection.rs:174-205)
```rust
fn send_join_room_on_connect(...) {
    spawn_local(async move {
        gloo_timers::future::sleep(Duration::from_millis(100)).await;
        let join_msg = ClientMessage::JoinRoom { room_id, user_id, username };
        let json = serde_json::to_string(&join_msg).expect("Failed to serialize");
        
        let mut borrow = ws_write.borrow_mut();
        if let Some(ref mut write) = *borrow {
            write.send(Message::Text(json)).await;
            gloo_console::log!("Join room message sent successfully");
        }
    });
}
```
- **When**: Called immediately after connection is established
- **Delay**: 100ms wait to ensure connection is ready
- **Message**: `{"type":"join_room","room_id":"general","user_id":"...","username":"User123"}`
- **Logs**: `Join room message sent successfully for room: general, user: User123`

### Step 4.6: Start Message Listener (src/presentation/hooks/websocket_connection.rs:101-133)
```rust
spawn_local(async move {
    gloo_console::log!("Starting to listen for WebSocket messages");
    while let Some(result) = read.next().await {
        match result {
            Ok(Message::Text(text)) => {
                gloo_console::log!(format!("Received WebSocket text message: {}", text));
                if let Ok(server_msg) = serde_json::from_str::<ServerMessage>(&text) {
                    handle_server_message(server_msg, ...);
                }
            }
            Err(e) => {
                gloo_console::log!(format!("WebSocket error: {:?}", e));
                connection_status_inner.set("Disconnected".to_string());
            }
        }
    }
});
```
- **When**: Starts immediately after connection is established
- **Purpose**: Continuously listens for incoming WebSocket messages
- **Logs**: `Starting to listen for WebSocket messages`
- **Handles**: All incoming server messages via `handle_server_message`

---

## Phase 5: Event Handlers Setup

### Step 5.1: Send Message Handler (src/main.rs:146-197)
```rust
let on_send_message = Callback::from(move |content: String| {
    gloo_console::log!(format!("[SendMessage] Attempting to send message: {}", content));
    
    let client_msg = ClientMessage::SendMessage { room_id, user_id, content };
    let json = serde_json::to_string(&client_msg).expect("Failed to serialize");
    
    spawn_local(async move {
        let mut borrow = ws_write_clone.borrow_mut();
        if let Some(ref mut write) = *borrow {
            write.send(Message::Text(json)).await;
            gloo_console::log!(format!("[SendMessage] Message sent successfully"));
        } else {
            gloo_console::log!("[SendMessage] ERROR: WebSocket write handle is None");
        }
    });
});
```
- **When**: User types message and presses Enter or clicks Send
- **Flow**:
  1. Serializes message to JSON
  2. Checks if `ws_write` has a value (connection established)
  3. If yes: Sends message via WebSocket
  4. If no: Logs error (connection not established)
- **Logs**: 
  - `[SendMessage] Attempting to send message: ...`
  - `[SendMessage] Serialized message: {"type":"send_message",...}`
  - `[SendMessage] Checking WebSocket write handle...`
  - `[SendMessage] WebSocket write handle found, sending message...` (if connected)
  - OR `[SendMessage] ERROR: WebSocket write handle is None` (if not connected)

### Step 5.2: Typing Indicators (src/main.rs:199-242)
- `on_typing_start`: Sends `ClientMessage::TypingStart` when user starts typing
- `on_typing_stop`: Sends `ClientMessage::TypingStop` when user stops typing

### Step 5.3: Room Selection (src/main.rs:244-289)
- Handles room switching
- Sends `LeaveRoom` for old room
- Sends `JoinRoom` for new room
- Clears messages list

---

## Phase 6: Render UI

### Step 6.1: Component Render (src/main.rs:317-381)
```rust
html! {
    <>
        { Html::from_html_unchecked(AttrValue::from(styles)) }
        <div style="...">
            {/* Sidebar with rooms and users */}
            {/* Main chat area with messages */}
            <MessageInput on_send={on_send_message} ... />
        </div>
    </>
}
```
- **When**: After all hooks and effects are set up
- **Displays**: 
  - Connection status (green if "Connected", red otherwise)
  - User list
  - Room list
  - Message list
  - Message input

---

## Complete Flow Summary

### Timeline:

1. **T=0ms**: `main()` called → `App` component starts mounting
2. **T=0ms**: Repositories, services, use cases initialized
3. **T=0ms**: State hooks initialized (messages, rooms, users, etc.)
4. **T=0ms**: User ID generated/loaded from localStorage
5. **T=0ms**: Username generated
6. **T=0ms**: `setup_websocket_connection()` called
7. **T=0ms**: First render happens (UI displayed with "Connecting..." status)
8. **T=1ms**: `use_effect_with` hooks execute:
   - User ID saved to storage
   - Current user added to users list
   - Message history loaded from localStorage
   - WebSocket connection setup starts
9. **T=2ms**: `spawn_local` async block starts
10. **T=3ms**: First WebSocket connection attempt
    - If server running: Connection succeeds → Status = "Connected" → Join room sent
    - If server not running: Connection fails → Retry in 1s
11. **T=4ms**: Message listener starts (if connected)
12. **T=100ms**: Join room message sent (if connected)
13. **Ready**: App is ready to send/receive messages

---

## Key Dependencies

### For Sending Messages:
1. ✅ WebSocket connection established (`ws_write` is `Some`)
2. ✅ Connection status is "Connected"
3. ✅ User has typed a message
4. ✅ User presses Enter or clicks Send

### For Receiving Messages:
1. ✅ WebSocket connection established
2. ✅ Message listener loop running
3. ✅ Server sends message
4. ✅ `handle_server_message` processes it

---

## Common Issues

### Issue: "WebSocket write handle is None"
**Cause**: Connection not established yet
**Solution**: 
- Check if WebSocket server is running
- Check browser console for `[WebSocket]` error logs
- Verify connection status shows "Connected"

### Issue: Stuck at "Connecting..."
**Cause**: 
- WebSocket server not running
- Wrong URL/port
- Network/firewall blocking connection
**Solution**:
- Start WebSocket server on `127.0.0.1:3000`
- Check `[WebSocket] ERROR` logs in console
- Verify server is accessible

### Issue: Messages not appearing
**Cause**: 
- Connection not established
- Server not sending messages
- Message handler not processing correctly
**Solution**:
- Check connection status
- Check `[WebSocket]` logs for received messages
- Verify server is sending correct message format

---

## Logging Reference

### Connection Logs:
- `[WebSocket] ===== use_effect_with hook called =====`
- `[WebSocket] ===== Async block STARTED ======`
- `[WebSocket] Attempt 1: Connecting to ws://127.0.0.1:3000/ws`
- `[WebSocket] WebSocket::open() returned: true/false`
- `[WebSocket] Write handle stored in RefCell`
- `[WebSocket] Status updated to 'Connected'`

### Message Logs:
- `[SendMessage] Attempting to send message: ...`
- `[SendMessage] Serialized message: {...}`
- `[SendMessage] WebSocket write handle found, sending message...`
- `[SendMessage] Message sent successfully`

### Error Logs:
- `[WebSocket] ERROR: WebSocket::open() failed: ...`
- `[SendMessage] ERROR: WebSocket write handle is None`
