use yew::prelude::*;
use crate::domain::entities::{UserInfo, UserStatus};
use crate::components::{Avatar, Badge, BadgeVariant, ScrollArea};

#[derive(Properties, PartialEq)]
pub struct UserListProps {
    pub users: Vec<UserInfo>,
    #[prop_or_default]
    pub typing_users: Vec<String>,
}

#[function_component(UserList)]
pub fn user_list(props: &UserListProps) -> Html {
    html! {
        <div style="display: flex; flex-direction: column; height: 100%;">
            <div style="padding: 1rem; border-bottom: 1px solid hsl(214.3, 31.8%, 91.4%); flex-shrink: 0;">
                <h3 style="font-size: 0.875rem; font-weight: 600; margin: 0; color: hsl(222.2, 47.4%, 11.2%);">
                    { format!("Users ({})", props.users.len()) }
                </h3>
            </div>
            <ScrollArea style="flex: 1; overflow-y: auto; overflow-x: hidden;">
                <div style="padding: 0.5rem; display: flex; flex-direction: column; gap: 0.25rem;">
                    { for props.users.iter().map(|user| {
                        let is_typing = props.typing_users.contains(&user.username);
                        html! {
                            <div style="display: flex; align-items: center; gap: 0.75rem; padding: 0.5rem 0.75rem; border-radius: 0.375rem; transition: background-color 0.2s;">
                                <Avatar size={32}>
                                    <span style="font-size: 0.875rem;">{ user.username.chars().next().unwrap_or('?').to_uppercase().to_string() }</span>
                                </Avatar>
                                <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 0.25rem;">
                                    <div style="display: flex; align-items: center; gap: 0.5rem;">
                                        <span style="font-size: 0.875rem; font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: hsl(222.2, 47.4%, 11.2%);">
                                            { &user.username }
                                        </span>
                                    </div>
                                    <div style="display: flex; align-items: center; gap: 0.5rem;">
                                        { if is_typing {
                                            html! {
                                                <Badge variant={BadgeVariant::Secondary}>
                                                    {"typing..."}
                                                </Badge>
                                            }
                                        } else {
                                            html! {
                                                <Badge variant={
                                                    match user.status {
                                                        UserStatus::Online => BadgeVariant::Online,
                                                        _ => BadgeVariant::Default,
                                                    }
                                                }>
                                                    { format!("{:?}", user.status) }
                                                </Badge>
                                            }
                                        }}
                                    </div>
                                </div>
                            </div>
                        }
                    }) }
                </div>
            </ScrollArea>
        </div>
    }
}

