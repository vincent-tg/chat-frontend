use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub enum ButtonVariant {
    Default,
    Outline,
    Ghost,
    Link,
}

#[derive(Properties, PartialEq)]
pub struct ButtonProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or(ButtonVariant::Default)]
    pub variant: ButtonVariant,
    #[prop_or_default]
    pub onclick: Option<Callback<MouseEvent>>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub r#type: String,
}

#[function_component(Button)]
pub fn button(props: &ButtonProps) -> Html {
    let mut class = classes!("shadcn-button");
    
    match props.variant {
        ButtonVariant::Default => class.push("shadcn-button-default"),
        ButtonVariant::Outline => class.push("shadcn-button-outline"),
        ButtonVariant::Ghost => class.push("shadcn-button-ghost"),
        ButtonVariant::Link => {
            class.push("shadcn-button-ghost");
            class.push("underline");
        }
    }
    
    class.extend(props.class.clone());
    
    html! {
        <button
            class={class}
            onclick={props.onclick.clone()}
            disabled={props.disabled}
            type={props.r#type.clone()}
        >
            {props.children.clone()}
        </button>
    }
}

