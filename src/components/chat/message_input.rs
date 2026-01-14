use yew::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlTextAreaElement;

#[derive(Properties, PartialEq)]
pub struct MessageInputProps {
    pub on_send: Callback<String>,
    pub on_typing_start: Option<Callback<()>>,
    pub on_typing_stop: Option<Callback<()>>,
    #[prop_or_default]
    pub disabled: bool,
}

#[function_component(MessageInput)]
pub fn message_input(props: &MessageInputProps) -> Html {
    let input_ref = use_node_ref();
    let typing_timeout_id = use_mut_ref(|| None::<i32>);
    let is_typing = use_state(|| false);
    
    let on_input = {
        let on_typing_start = props.on_typing_start.clone();
        let on_typing_stop = props.on_typing_stop.clone();
        let typing_timeout_id = typing_timeout_id.clone();
        let is_typing = is_typing.clone();
        
        Callback::from(move |_| {
            // Start typing indicator if not already typing
            if !*is_typing {
                if let Some(ref callback) = on_typing_start {
                    callback.emit(());
                }
                is_typing.set(true);
            }
            
            // Clear existing timeout
            if let Some(timeout_id) = typing_timeout_id.borrow_mut().take() {
                let window = web_sys::window().unwrap();
                window.clear_timeout_with_handle(timeout_id);
            }
            
            // Set new timeout to stop typing indicator
            let window = web_sys::window().unwrap();
            let closure = wasm_bindgen::closure::Closure::wrap(Box::new({
                let on_typing_stop = on_typing_stop.clone();
                let is_typing = is_typing.clone();
                move || {
                    if let Some(ref callback) = on_typing_stop {
                        callback.emit(());
                    }
                    is_typing.set(false);
                }
            }) as Box<dyn FnMut()>);
            
            let timeout_id = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                closure.as_ref().unchecked_ref(),
                3000,
            ).unwrap();
            
            closure.forget();
            *typing_timeout_id.borrow_mut() = Some(timeout_id);
        })
    };
    
    let on_keydown = {
        let input_ref = input_ref.clone();
        let on_send = props.on_send.clone();
        let on_typing_stop = props.on_typing_stop.clone();
        let typing_timeout_id = typing_timeout_id.clone();
        let is_typing = is_typing.clone();
        
        Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Enter" && !e.shift_key() {
                e.prevent_default();
                
                if let Some(input) = input_ref.cast::<HtmlTextAreaElement>() {
                    let value = input.value().trim().to_string();
                    if !value.is_empty() {
                        input.set_value("");
                        
                        // Stop typing indicator
                        if *is_typing {
                            if let Some(ref callback) = on_typing_stop {
                                callback.emit(());
                            }
                            is_typing.set(false);
                        }
                        
                        if let Some(timeout_id) = typing_timeout_id.borrow_mut().take() {
                            let window = web_sys::window().unwrap();
                            window.clear_timeout_with_handle(timeout_id);
                        }
                        
                        on_send.emit(value);
                    }
                }
            }
        })
    };
    
    let on_send_click = {
        let input_ref = input_ref.clone();
        let on_send = props.on_send.clone();
        let on_typing_stop = props.on_typing_stop.clone();
        let typing_timeout_id = typing_timeout_id.clone();
        let is_typing = is_typing.clone();
        
        Callback::from(move |_| {
            if let Some(input) = input_ref.cast::<HtmlTextAreaElement>() {
                let value = input.value().trim().to_string();
                if !value.is_empty() {
                    input.set_value("");
                    
                    // Stop typing indicator
                    if *is_typing {
                        if let Some(ref callback) = on_typing_stop {
                            callback.emit(());
                        }
                        is_typing.set(false);
                    }
                    
                    if let Some(timeout_id) = typing_timeout_id.borrow_mut().take() {
                        let window = web_sys::window().unwrap();
                        window.clear_timeout_with_handle(timeout_id);
                    }
                    
                    on_send.emit(value);
                }
            }
        })
    };
    
    html! {
        <div style="display: flex; gap: 0.5rem; padding: 1rem; border-top: 1px solid hsl(214.3, 31.8%, 91.4%);">
            <textarea
                ref={input_ref}
                class="shadcn-input"
                style="min-height: 2.5rem; max-height: 8rem; resize: none; padding: 0.5rem 0.75rem;"
                placeholder="Type a message... (Enter to send, Shift+Enter for new line)"
                oninput={on_input}
                onkeydown={on_keydown}
                disabled={props.disabled}
            />
            <button
                class="shadcn-button shadcn-button-default"
                onclick={on_send_click}
                disabled={props.disabled}
                style="align-self: flex-end;"
            >
                {"Send"}
            </button>
        </div>
    }
}

