use super::super::prelude::*;
use super::backend::{allow_action, push_message, Handler, STATE};
use crate::{
    dioxus_ui::common::ChatMessage,
    ui_cm_interface::{self, Client, InvokeUiCM},
};
use dioxus::html::FormValue;

#[component]
pub(super) fn ClientCard(
    client: ReadSignal<Client>,
    messages: Vec<ChatMessage>,
    show_elevation: bool,
) -> Element {
    let mut reset = use_signal(|| false);
    let client = client.read().clone();
    let id = client.id;
    let status = if client.disconnected {
        "Disconnected"
    } else if client.authorized {
        "Connected"
    } else {
        "Waiting for your approval"
    };
    rsx! {
        Card { css_class: "my-3 gap-2 p-4 [overflow-wrap:anywhere]",
            h3 { class: "text-base font-semibold tracking-tight", "{client.name} ({client.peer_id})" }
            p { class: "text-sm text-muted-foreground", role: "status", "{status}" }
            if client.is_file_transfer { p { "File transfer" } }
            if client.is_terminal { p { "Terminal" } }
            div { class: "flex flex-wrap gap-2",
                if !client.disconnected
                    && !client.authorized
                    && crate::ui_interface::get_option(base::config::keys::OPTION_APPROVE_MODE) != "password"
                {
                    Button { onclick: move |_| { spawn(async move {
                        if !allow_action(id).await { return; }
                        ui_cm_interface::authorize(id);
                        STATE.send_modify(|state| if let Some(client) = state.clients.get_mut(&id) { client.authorized = true; });
                    }); }, "Accept" }
                }
                if !client.disconnected {
                    Button { variant: ButtonVariant::Destructive, onclick: move |_| {
                        spawn(async move { if allow_action(id).await { ui_cm_interface::close(id); } });
                    }, if client.authorized { "Disconnect" } else { "Reject" } }
                } else {
                    Button { onclick: move |_| { ui_cm_interface::remove(id); Handler.remove_connection(id, true); }, "Dismiss" }
                }
                if show_elevation && ui_cm_interface::can_elevate() && client.authorized && !client.disconnected {
                    Button { onclick: move |_| { spawn(async move { if allow_action(id).await { ui_cm_interface::elevate_portable(id); } }); }, "Elevate" }
                }
                VoiceCallActions { client: client.clone() }
            }
            if !messages.is_empty() {
                div { class: "flex max-h-[200px] flex-col gap-2 overflow-y-auto", role: "log",
                    for message in messages {
                        p {
                            class: "chat-message",
                            class: if message.outgoing { "self-end bg-primary text-primary-foreground" } else { "self-start bg-muted" },
                            "{message.text}"
                        }
                    }
                }
            }
            if client.authorized && !client.disconnected {
                form { class: "flex gap-2", onsubmit: move |event| {
                    event.prevent_default();
                    let Some(FormValue::Text(value)) = event.get_first("message") else { return; };
                    let text = value.trim().to_owned();
                    if !text.is_empty() {
                        ui_cm_interface::send_chat(id, text.clone());
                        push_message(id, ChatMessage { outgoing: true, text: format!("You: {text}") });
                        reset.set(!reset());
                    }
                },
                    Input { key: "{reset()}", name: "message", placeholder: "Message" }
                    Button { button_type: "submit", "Send" }
                }
            }
        }
    }
}

#[component]
pub(super) fn VoiceCallActions(client: ReadSignal<Client>) -> Element {
    let client = client.read();
    let id = client.id;
    rsx! {
        if client.incoming_voice_call && !client.disconnected {
            Button { onclick: move |_| { spawn(async move { if allow_action(id).await { ui_cm_interface::handle_incoming_voice_call(id, true); } }); }, {tr("Accept voice call")} }
            Button { variant: ButtonVariant::Outline, onclick: move |_| { spawn(async move { if allow_action(id).await { ui_cm_interface::handle_incoming_voice_call(id, false); } }); }, {tr("Reject voice call")} }
        }
        if client.in_voice_call && !client.disconnected {
            Button { onclick: move |_| { spawn(async move { if allow_action(id).await { ui_cm_interface::close_voice_call(id); } }); }, {tr("End voice call")} }
        }
    }
}
