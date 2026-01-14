use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub enum BadgeVariant {
    Default,
    Online,
    Secondary,
    Destructive,
}

#[derive(Properties, PartialEq)]
pub struct BadgeProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or(BadgeVariant::Default)]
    pub variant: BadgeVariant,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(Badge)]
pub fn badge(props: &BadgeProps) -> Html {
    let mut class = classes!("shadcn-badge");
    
    match props.variant {
        BadgeVariant::Default => class.push("shadcn-badge-default"),
        BadgeVariant::Online => class.push("shadcn-badge-online"),
        BadgeVariant::Secondary => class.push("shadcn-badge-default"),
        BadgeVariant::Destructive => {
            class.push("shadcn-badge-default");
            class.push("bg-red-500");
            class.push("text-white");
        }
    }
    
    class.extend(props.class.clone());
    
    html! {
        <span class={class}>
            {props.children.clone()}
        </span>
    }
}

