use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct CardProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(Card)]
pub fn card(props: &CardProps) -> Html {
    let mut class = classes!("shadcn-card", "p-6");
    class.extend(props.class.clone());
    
    html! {
        <div class={class}>
            {props.children.clone()}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct CardHeaderProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(CardHeader)]
pub fn card_header(props: &CardHeaderProps) -> Html {
    let mut class = classes!("flex", "flex-col", "space-y-1.5", "p-6");
    class.extend(props.class.clone());
    
    html! {
        <div class={class}>
            {props.children.clone()}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct CardTitleProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(CardTitle)]
pub fn card_title(props: &CardTitleProps) -> Html {
    let mut class = classes!("text-2xl", "font-semibold", "leading-none", "tracking-tight");
    class.extend(props.class.clone());
    
    html! {
        <h3 class={class}>
            {props.children.clone()}
        </h3>
    }
}

#[derive(Properties, PartialEq)]
pub struct CardContentProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(CardContent)]
pub fn card_content(props: &CardContentProps) -> Html {
    let mut class = classes!("p-6", "pt-0");
    class.extend(props.class.clone());
    
    html! {
        <div class={class}>
            {props.children.clone()}
        </div>
    }
}

