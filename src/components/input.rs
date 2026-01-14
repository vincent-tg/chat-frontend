use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct InputProps {
    #[prop_or_default]
    pub value: String,
    #[prop_or_default]
    pub placeholder: String,
    #[prop_or_default]
    pub oninput: Option<Callback<InputEvent>>,
    #[prop_or_default]
    pub onkeydown: Option<Callback<KeyboardEvent>>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub r#type: String,
    #[prop_or_default]
    pub disabled: bool,
}

#[function_component(Input)]
pub fn input(props: &InputProps) -> Html {
    let mut class = classes!("shadcn-input");
    class.extend(props.class.clone());
    
    html! {
        <input
            type={props.r#type.clone()}
            class={class}
            value={props.value.clone()}
            placeholder={props.placeholder.clone()}
            oninput={props.oninput.clone()}
            onkeydown={props.onkeydown.clone()}
            disabled={props.disabled}
        />
    }
}

