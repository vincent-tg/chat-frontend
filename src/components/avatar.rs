use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct AvatarProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub size: usize, // in pixels
}

#[function_component(Avatar)]
pub fn avatar(props: &AvatarProps) -> Html {
    let size = if props.size == 0 { 40 } else { props.size };
    let mut class = classes!("shadcn-avatar");
    class.extend(props.class.clone());
    
    let style = format!("width: {}px; height: {}px;", size, size);
    
    html! {
        <div class={class} style={style}>
            {props.children.clone()}
        </div>
    }
}

