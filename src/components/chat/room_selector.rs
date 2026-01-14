use yew::prelude::*;
use wasm_bindgen::JsCast;
use crate::domain::entities::RoomInfo;
use crate::components::{Button, ButtonVariant, ScrollArea, Input};

#[derive(Properties, PartialEq)]
pub struct RoomSelectorProps {
    pub rooms: Vec<RoomInfo>,
    pub current_room_id: String,
    pub on_room_select: Callback<String>,
    pub on_room_create: Option<Callback<String>>,
}

#[function_component(RoomSelector)]
pub fn room_selector(props: &RoomSelectorProps) -> Html {
    let new_room_name = use_state(|| String::new());
    let show_create_input = use_state(|| false);
    
    let on_create_click = {
        let show_create_input = show_create_input.clone();
        Callback::from(move |_| {
            show_create_input.set(!*show_create_input);
        })
    };
    
    let on_create_submit = {
        let new_room_name = new_room_name.clone();
        let show_create_input = show_create_input.clone();
        let on_room_create = props.on_room_create.clone();
        
        Callback::from(move |_: MouseEvent| {
            let name = (*new_room_name).trim().to_string();
            if !name.is_empty() {
                if let Some(ref callback) = on_room_create {
                    callback.emit(name.clone());
                }
                new_room_name.set(String::new());
                show_create_input.set(false);
            }
        })
    };
    
    let on_new_room_input = {
        let new_room_name = new_room_name.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(target) = e.target() {
                if let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() {
                    new_room_name.set(input.value());
                }
            }
        })
    };
    
    html! {
        <div style="display: flex; flex-direction: column; height: 100%;">
            <div style="padding: 1rem; border-bottom: 1px solid hsl(214.3, 31.8%, 91.4%); flex-shrink: 0;">
                <div style="display: flex; justify-content: space-between; align-items: center;">
                    <h3 style="font-size: 0.875rem; font-weight: 600; margin: 0; color: hsl(222.2, 47.4%, 11.2%);">
                        {"Rooms"}
                    </h3>
                    <Button
                        variant={ButtonVariant::Ghost}
                        onclick={on_create_click}
                        class={classes!("h-8", "w-8", "p-0", "min-w-8")}
                    >
                        {"+"}
                    </Button>
                </div>
            </div>
            <div style="flex: 1; overflow-y: auto; overflow-x: hidden;">
                { if *show_create_input {
                    let on_create_submit_key = {
                        let new_room_name = new_room_name.clone();
                        let show_create_input = show_create_input.clone();
                        let on_room_create = props.on_room_create.clone();
                        Callback::from(move |e: KeyboardEvent| {
                            if e.key() == "Enter" {
                                let name = (*new_room_name).trim().to_string();
                                if !name.is_empty() {
                                    if let Some(ref callback) = on_room_create {
                                        callback.emit(name.clone());
                                    }
                                    new_room_name.set(String::new());
                                    show_create_input.set(false);
                                }
                            }
                        })
                    };
                    let on_cancel = {
                        let show_create_input = show_create_input.clone();
                        let new_room_name = new_room_name.clone();
                        Callback::from(move |_| {
                            show_create_input.set(false);
                            new_room_name.set(String::new());
                        })
                    };
                    html! {
                        <div style="display: flex; flex-direction: column; gap: 0.5rem; margin-bottom: 1rem;">
                            <Input
                                value={(*new_room_name).clone()}
                                placeholder="Room name"
                                oninput={on_new_room_input}
                                onkeydown={on_create_submit_key}
                            />
                            <div style="display: flex; gap: 0.5rem;">
                                <Button
                                    variant={ButtonVariant::Default}
                                    onclick={on_create_submit.clone()}
                                    class={classes!("flex-1")}
                                >
                                    {"Create"}
                                </Button>
                                <Button
                                    variant={ButtonVariant::Outline}
                                    onclick={on_cancel}
                                >
                                    {"Cancel"}
                                </Button>
                            </div>
                        </div>
                    }
                } else {
                    html! {}
                }}
                <ScrollArea style="height: 100%;">
                    <div style="display: flex; flex-direction: column; gap: 0.25rem;">
                        { for props.rooms.iter().map(|room| {
                            let is_active = room.id == props.current_room_id;
                            let room_id = room.id.clone();
                            let on_room_select = props.on_room_select.clone();
                            
                            html! {
                                <button
                                    onclick={Callback::from(move |_| {
                                        on_room_select.emit(room_id.clone());
                                    })}
                                    style={format!(
                                        "display: flex; justify-content: space-between; align-items: center; padding: 0.75rem; border-radius: 0.375rem; text-align: left; border: none; cursor: pointer; transition: all 0.2s; {} {}",
                                        if is_active {
                                            "background-color: hsl(222.2, 47.4%, 11.2%); color: hsl(210, 40%, 98%);"
                                        } else {
                                            "background-color: transparent; color: hsl(222.2, 47.4%, 11.2%);"
                                        },
                                        if !is_active {
                                            "hover:background-color: hsl(210, 40%, 96.1%);"
                                        } else {
                                            ""
                                        }
                                    )}
                                >
                                    <span style="font-size: 0.875rem; font-weight: 500;">
                                        { &room.name }
                                    </span>
                                    <span style="font-size: 0.75rem; opacity: 0.7;">
                                        { room.user_count }
                                    </span>
                                </button>
                            }
                        }) }
                    </div>
                </ScrollArea>
            </div>
        </div>
    }
}

