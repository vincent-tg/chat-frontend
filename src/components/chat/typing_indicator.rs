use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct TypingIndicatorProps {
    pub users: Vec<String>,
}

#[function_component(TypingIndicator)]
pub fn typing_indicator(props: &TypingIndicatorProps) -> Html {
    if props.users.is_empty() {
        return html! {};
    }
    
    let text = if props.users.len() == 1 {
        format!("{} is typing...", props.users[0])
    } else if props.users.len() == 2 {
        format!("{} and {} are typing...", props.users[0], props.users[1])
    } else {
        format!("{} and {} others are typing...", props.users[0], props.users.len() - 1)
    };
    
    html! {
        <div style="padding: 0.5rem 1rem; font-size: 0.875rem; color: hsl(215.4, 16.3%, 46.9%); font-style: italic;">
            { text }
        </div>
    }
}

