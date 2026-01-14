use yew::prelude::*;
use crate::domain::entities::ChatMessage;
use crate::components::{Avatar, ScrollArea};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

#[derive(Properties, PartialEq)]
pub struct MessageListProps {
    pub messages: Vec<ChatMessage>,
    #[prop_or_default]
    pub current_username: String,
}

#[function_component(MessageList)]
pub fn message_list(props: &MessageListProps) -> Html {
    let messages_end_ref = use_node_ref();
    
    // Auto-scroll to bottom when messages change
    {
        let messages_end_ref = messages_end_ref.clone();
        use_effect_with(props.messages.clone(), move |_| {
            if let Some(element) = messages_end_ref.get() {
                let html_element: &HtmlElement = element.dyn_ref().unwrap();
                html_element.scroll_into_view();
            }
        });
    }
    
    html! {
        <ScrollArea class={classes!("h-full")} style="height: 100%; overflow-y: auto;">
            <div style="padding: 1rem; display: flex; flex-direction: column; gap: 0.75rem; min-height: 100%;">
                { for props.messages.iter().map(|msg| {
                    let is_own = msg.username == props.current_username;
                    html! {
                        <div style={format!(
                            "display: flex; gap: 0.75rem; align-items: flex-start; {}",
                            if is_own { "flex-direction: row-reverse;" } else { "" }
                        )}>
                            <Avatar size={32}>
                                <span>{ msg.username.chars().next().unwrap_or('?').to_uppercase().to_string() }</span>
                            </Avatar>
                            <div style={format!(
                                "display: flex; flex-direction: column; gap: 0.25rem; max-width: 70%; {}",
                                if is_own { "align-items: flex-end;" } else { "align-items: flex-start;" }
                            )}>
                                <div style="display: flex; gap: 0.5rem; align-items: center; margin-bottom: 0.25rem;">
                                    <span style="font-size: 0.875rem; font-weight: 500; color: hsl(222.2, 47.4%, 11.2%);">
                                        { &msg.username }
                                    </span>
                                    <span style="font-size: 0.75rem; color: hsl(215.4, 16.3%, 46.9%);">
                                        { format_timestamp(msg.timestamp) }
                                    </span>
                                </div>
                                <div style={format!(
                                    "padding: 0.625rem 0.875rem; border-radius: 0.5rem; word-wrap: break-word; white-space: pre-wrap; {}",
                                    if is_own {
                                        "background-color: hsl(222.2, 47.4%, 11.2%); color: hsl(210, 40%, 98%);"
                                    } else {
                                        "background-color: hsl(210, 40%, 96.1%); color: hsl(222.2, 47.4%, 11.2%);"
                                    }
                                )}>
                                    { &msg.content }
                                </div>
                            </div>
                        </div>
                    }
                }) }
                <div ref={messages_end_ref}></div>
            </div>
        </ScrollArea>
    }
}

fn format_timestamp(timestamp: u64) -> String {
    // Backend sends timestamps in seconds, JavaScript Date expects milliseconds
    let timestamp_ms = timestamp * 1000;
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(timestamp_ms as f64));
    let hours = date.get_hours();
    let minutes = date.get_minutes();
    format!("{:02}:{:02}", hours, minutes)
}

