use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SeparatorProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub orientation: String, // "horizontal" or "vertical"
}

#[function_component(Separator)]
pub fn separator(props: &SeparatorProps) -> Html {
    let mut class = classes!("shadcn-separator");
    
    if props.orientation == "vertical" {
        class.push("w-px");
        class.push("h-full");
        class.push("mx-2");
    }
    
    class.extend(props.class.clone());
    
    html! {
        <div class={class}></div>
    }
}

