use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ScrollAreaProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub style: String,
}

#[function_component(ScrollArea)]
pub fn scroll_area(props: &ScrollAreaProps) -> Html {
    let mut class = classes!("shadcn-scroll-area");
    class.extend(props.class.clone());
    
    html! {
        <div class={class} style={props.style.clone()}>
            {props.children.clone()}
        </div>
    }
}

