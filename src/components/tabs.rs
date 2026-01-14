use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct TabsProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(Tabs)]
pub fn tabs(props: &TabsProps) -> Html {
    let mut class = classes!("w-full");
    class.extend(props.class.clone());
    
    html! {
        <div class={class}>
            {props.children.clone()}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct TabsListProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(TabsList)]
pub fn tabs_list(props: &TabsListProps) -> Html {
    let mut class = classes!("inline-flex", "h-10", "items-center", "justify-center", "rounded-md", "bg-slate-100", "p-1", "text-slate-500");
    class.extend(props.class.clone());
    
    html! {
        <div class={class}>
            {props.children.clone()}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct TabsTriggerProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub value: String,
    #[prop_or_default]
    pub onclick: Option<Callback<MouseEvent>>,
    #[prop_or_default]
    pub active: bool,
}

#[function_component(TabsTrigger)]
pub fn tabs_trigger(props: &TabsTriggerProps) -> Html {
    let mut class = classes!(
        "inline-flex",
        "items-center",
        "justify-center",
        "whitespace-nowrap",
        "rounded-sm",
        "px-3",
        "py-1.5",
        "text-sm",
        "font-medium",
        "ring-offset-white",
        "transition-all",
        "focus-visible:outline-none",
        "focus-visible:ring-2",
        "focus-visible:ring-slate-950",
        "disabled:pointer-events-none",
        "disabled:opacity-50"
    );
    
    if props.active {
        class.push("bg-white");
        class.push("text-slate-950");
        class.push("shadow-sm");
    } else {
        class.push("text-slate-500");
    }
    
    class.extend(props.class.clone());
    
    html! {
        <button
            class={class}
            onclick={props.onclick.clone()}
        >
            {props.children.clone()}
        </button>
    }
}

#[derive(Properties, PartialEq)]
pub struct TabsContentProps {
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub value: String,
}

#[function_component(TabsContent)]
pub fn tabs_content(props: &TabsContentProps) -> Html {
    let mut class = classes!(
        "mt-2",
        "ring-offset-white",
        "focus-visible:outline-none",
        "focus-visible:ring-2",
        "focus-visible:ring-slate-950"
    );
    class.extend(props.class.clone());
    
    html! {
        <div class={class}>
            {props.children.clone()}
        </div>
    }
}

