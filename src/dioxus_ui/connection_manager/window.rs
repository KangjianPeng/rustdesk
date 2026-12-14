use super::super::prelude::*;
use super::{
    backend::{allow_action, close_manager, push_message, Handler, ManagerState, STATE},
    client_card::VoiceCallActions,
};
use crate::{
    dioxus_ui::common::ChatMessage,
    ui_cm_interface::{self, Client, InvokeUiCM},
};
use base::config::keys::OPTION_APPROVE_MODE;
use dioxus::{
    desktop::{window, LogicalSize},
    html::FormValue,
};
use icons::{Clipboard, Folder, Keyboard, MessageSquare, Mouse, RotateCcw, Video, Volume2};
use registry::ui::{
    avatar::{Avatar, AvatarFallback, AvatarSize},
    tabs::{Tabs, TabsContent, TabsList, TabsTrigger},
};

pub(in crate::dioxus_ui) fn window_size(chat_open: bool) -> LogicalSize<f64> {
    LogicalSize::new(if chat_open { 780.0 } else { 420.0 }, 560.0)
}

#[component]
pub(crate) fn Window() -> Element {
    let mut state = use_signal(|| STATE.borrow().clone());
    use_effect(move || {
        if let Some(theme) = state.read().theme.as_deref() {
            if let Some(preference) = theme.strip_prefix("preference:") {
                super::super::runtime::sync_theme_preference(preference);
            } else {
                super::super::runtime::apply_theme_update(theme);
            }
        }
    });
    let chat_open = use_signal(|| false);
    let auto_minimize_client = use_memo(move || state.read().auto_minimize_client);
    use_resource(move || {
        let client = auto_minimize_client();
        async move {
            if let Some(id) = client {
                hbb_common::tokio::time::sleep(Duration::from_secs(3)).await;
                if !*chat_open.peek() && should_auto_minimize(&STATE.borrow(), id) {
                    window().set_minimized(true);
                }
            }
        }
    });
    use_future(move || async move {
        let mut rx = STATE.subscribe();
        loop {
            let snapshot = rx.borrow_and_update().clone();
            let previous = state.peek();
            let new_client = snapshot.clients.values().any(|client| {
                !client.disconnected
                    && !previous
                        .clients
                        .get(&client.id)
                        .is_some_and(|old| !old.disconnected)
            });
            drop(previous);
            if new_client {
                restore_for_new_connection();
            }
            state.set(snapshot);
            if rx.changed().await.is_err() {
                break;
            }
        }
    });
    use_effect(move || {
        if state.read().clients.is_empty() && chat_open() {
            resize_chat(chat_open, false);
        }
    });
    #[cfg(target_os = "linux")]
    let resize_frame = rsx! { super::super::chrome::ResizeFrame {} };
    #[cfg(not(target_os = "linux"))]
    let resize_frame: Option<Element> = None;
    let snapshot = state.read();
    if snapshot.clients.is_empty() {
        return rsx! {
            div { class: "desktop-surface flex h-screen w-full flex-col bg-background",
                {resize_frame}
                header { class: "app-titlebar",
                    div { class: "flex h-full flex-1 items-center px-3 text-sm", onmousedown: move |_| window().drag(), {tr("Incoming connection")} }
                    WindowButtons {}
                }
                div { class: "flex flex-1 flex-col items-center justify-center gap-4 p-4 text-center text-sm text-muted-foreground", role: "status",
                    span { class: "grid size-14 place-items-center rounded-2xl bg-info-light text-info-dark", Radar { class: "size-7" } }
                    {tr("Waiting")}
                }
            }
        };
    }
    let ids = snapshot
        .clients
        .keys()
        .map(i32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let selected = snapshot.clients.keys().next_back().map(i32::to_string);
    rsx! {
        {resize_frame}
        // rust-ui reads default_value on mount. Key the set so a removed tab cannot stay selected.
        for ids in std::iter::once(ids) {
        Tabs { key: "{ids}", default_value: selected.clone(), class: "h-screen min-h-0 gap-0 overflow-hidden bg-background text-foreground",
            header { class: "app-titlebar",
                TabsList { class: "ml-2 min-w-0 justify-start gap-1 overflow-x-auto bg-transparent p-0 [scrollbar-width:none]",
                    for client in snapshot.clients.values() {
                        TabsTrigger { key: "{client.id}", value: client.id.to_string(), class: "max-w-28 flex-none px-2",
                            span { class: "truncate", title: "{client.name} ({client.peer_id})", {peer_name(client)} }
                        }
                    }
                }
                div { class: "h-full min-w-4 flex-1", onmousedown: move |_| window().drag() }
                WindowButtons {}
            }
            for client in snapshot.clients.values() {
                TabsContent { key: "{client.id}", value: client.id.to_string(), class: "mt-0! min-h-0 overflow-hidden",
                    div { class: "desktop-surface flex h-full min-h-0 bg-background",
                        Connection { client: client.clone(), chat_open, show_elevation: snapshot.show_elevation }
                        if chat_open() {
                            super::super::remote_block::RemoteBlock { manager_chat: true,
                                Chat {
                                    client: client.clone(), open: chat_open,
                                    messages: snapshot.messages.iter().filter(|(id, _)| *id == client.id).map(|(_, message)| message.clone()).collect::<Vec<_>>(),
                                }
                            }
                        }
                    }
                }
            }
        }
        }
    }
}

fn restore_for_new_connection() {
    let window = window();
    #[cfg(target_os = "linux")]
    {
        use dioxus::desktop::tao::platform::unix::WindowExtUnix;
        use gtk::prelude::*;

        let gtk_window = window.gtk_window();
        if gtk_window.display().type_().name() == "GdkWaylandDisplay" {
            // Wayland does not report minimization or support programmatic deiconify.
            if !window.is_focused() {
                gtk_window.hide();
                gtk_window.show();
            }
            return;
        }
    }
    if window.is_minimized() {
        window.set_minimized(false);
        window.set_focus();
    }
}

fn should_auto_minimize(state: &ManagerState, id: i32) -> bool {
    state.auto_minimize_client == Some(id)
        && state
            .clients
            .get(&id)
            .is_some_and(|client| client.authorized && !client.disconnected)
        && !state
            .clients
            .values()
            .any(|client| !client.authorized && !client.disconnected)
}

#[component]
fn WindowButtons() -> Element {
    rsx! {
        div { class: "app-window-controls",
            button { class: "app-window-button", r#type: "button", aria_label: tr("Minimize"), title: tr("Minimize"), onclick: move |_| window().set_minimized(true),
                Minus {}
            }
            button { class: "app-window-button app-window-close", r#type: "button", aria_label: tr("Close"), title: tr("Close"), onclick: move |_| { spawn(close_manager(true)); },
                X {}
            }
        }
    }
}

fn peer_name(client: &Client) -> &str {
    if client.name.trim().is_empty() {
        &client.peer_id
    } else {
        &client.name
    }
}

#[component]
fn Connection(
    client: ReadSignal<Client>,
    chat_open: Signal<bool>,
    show_elevation: bool,
) -> Element {
    let current = client.read();
    let id = current.id;
    let name = peer_name(&current);
    let initial = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_owned());
    let (status, tone) = if current.disconnected {
        ("Disconnected", "text-muted-foreground")
    } else if current.authorized {
        ("Connected", "text-success")
    } else {
        ("Request access to your device", "text-info-dark")
    };
    let kind = if current.is_terminal {
        Some(tr("Terminal beta"))
    } else if current.is_file_transfer {
        Some(tr("Transfer file"))
    } else if current.is_view_camera {
        Some(tr("View camera"))
    } else if !current.port_forward.is_empty() {
        Some(format!("{}: {}", tr("TCP tunneling"), current.port_forward))
    } else {
        None
    };
    let desktop =
        !current.is_file_transfer && !current.is_terminal && current.port_forward.is_empty();
    let action_class = "h-10 min-w-0 flex-1";
    rsx! {
        section { class: "flex h-full min-w-0 flex-1 flex-col",
            div { class: "min-h-0 flex-1 overflow-y-auto p-3",
                section { class: "cm-identity mb-4 flex min-w-0 items-start gap-3 rounded-xl border bg-card p-4 [overflow-wrap:anywhere]",
                    Avatar { size: AvatarSize::Lg, class: "rounded-xl after:hidden",
                        AvatarFallback { class: "rounded-none bg-info-light text-xl font-semibold text-info-dark", "{initial}" }
                    }
                    div { class: "min-w-0 flex-1",
                        div { class: "flex min-w-0 items-start gap-1",
                            h2 { class: "min-w-0 flex-1 text-lg font-semibold", "{name}" }
                            if current.authorized && !current.disconnected && desktop {
                                Button { css_class: "-mt-1 -mr-1 shrink-0", size: ButtonSize::IconSm, variant: ButtonVariant::Ghost, title: "Chat", aria_label: "Chat", onclick: move |_| { spawn(async move {
                                    if allow_action(id).await { resize_chat(chat_open, !chat_open()); }
                                }); }, MessageSquare { class: "size-4" } }
                            }
                        }
                        if !current.peer_id.is_empty() && name != current.peer_id {
                            p { class: "text-sm text-muted-foreground tabular-nums", "{current.peer_id}" }
                        }
                        if let Some(kind) = kind {
                            p { class: "mt-2 flex w-fit items-center gap-1 rounded-md bg-info-light px-2 py-1 text-xs font-medium text-info-dark",
                                if current.is_file_transfer { Folder { class: "size-3.5 shrink-0" } }
                                "{kind}"
                            }
                        }
                        p { class: "mt-2 flex items-center gap-2 text-sm {tone}", role: "status",
                            span { class: "size-2 shrink-0 rounded-full bg-current", aria_hidden: "true" }
                            {tr(status)}
                        }
                    }
                }
                if !current.disconnected && desktop {
                    Permissions { client }
                }
            }
            footer { class: "grid shrink-0 gap-2 border-t bg-card p-3",
                if current.authorized && !current.disconnected {
                    VoiceCallActions { client }
                    if show_elevation && desktop && !current.is_view_camera && ui_cm_interface::can_elevate() {
                        Button { css_class: action_class, variant: ButtonVariant::Outline, onclick: move |_| { spawn(async move { if allow_action(id).await { ui_cm_interface::elevate_portable(id); } }); }, {tr("Elevate")} }
                    }
                }
                div { class: "flex gap-2",
                    if current.disconnected {
                        Button { css_class: action_class, onclick: move |_| {
                            ui_cm_interface::remove(id);
                            Handler.remove_connection(id, true);
                            if STATE.borrow().clients.is_empty() { window().close(); }
                        }, {tr("Close")} }
                    } else {
                        if !current.authorized && crate::ui_interface::get_option(OPTION_APPROVE_MODE) != "password" {
                            Button { css_class: action_class, onclick: move |_| { spawn(async move {
                                if !allow_action(id).await { return; }
                                ui_cm_interface::authorize(id);
                                STATE.send_modify(|state| if let Some(client) = state.clients.get_mut(&id) { client.authorized = true; });
                                window().set_minimized(true);
                            }); }, {tr("Accept")} }
                        }
                        Button { css_class: action_class, variant: if current.authorized { ButtonVariant::Destructive } else { ButtonVariant::Outline }, onclick: move |_| { spawn(async move {
                            if allow_action(id).await { ui_cm_interface::close(id); }
                        }); }, {tr(if current.authorized { "Disconnect" } else { "Cancel" })} }
                    }
                }
            }
        }
    }
}

#[component]
fn Permissions(client: ReadSignal<Client>) -> Element {
    let client = client.read();
    let can_modify = ui_cm_interface::can_modify_permission("audio");
    rsx! {
        section { aria_label: tr("Permissions"),
            h2 { class: "mb-2 text-sm font-semibold", {tr("Permissions")} }
            ul { class: "cm-permission-grid grid gap-2",
                if client.is_view_camera {
                    Permission { client_id: client.id, name: "audio", label: "Enable audio", enabled: client.audio, can_modify, Volume2 { class: "size-4" } }
                    Permission { client_id: client.id, name: "recording", label: "Enable recording session", enabled: client.recording, can_modify, Video { class: "size-4" } }
                } else {
                    Permission { client_id: client.id, name: "keyboard", label: "Enable keyboard/mouse", enabled: client.keyboard, can_modify: true, Keyboard { class: "size-4" } }
                    Permission { client_id: client.id, name: "clipboard", label: "Enable clipboard", enabled: client.clipboard, can_modify, Clipboard { class: "size-4" } }
                    Permission { client_id: client.id, name: "audio", label: "Enable audio", enabled: client.audio, can_modify, Volume2 { class: "size-4" } }
                    Permission { client_id: client.id, name: "file", label: "Enable file transfer", enabled: client.file, can_modify, Folder { class: "size-4" } }
                    Permission { client_id: client.id, name: "restart", label: "Enable remote restart", enabled: client.restart, can_modify, RotateCcw { class: "size-4" } }
                    Permission { client_id: client.id, name: "recording", label: "Enable recording session", enabled: client.recording, can_modify, Video { class: "size-4" } }
                    if cfg!(target_os = "windows") {
                        Permission { client_id: client.id, name: "block_input", label: "Enable blocking user input", enabled: client.block_input, can_modify, Mouse { class: "size-4" } }
                    }
                    if !crate::privacy_mode::get_supported_privacy_mode_impl().is_empty() {
                        Permission { client_id: client.id, name: "privacy_mode", label: "Enable privacy mode", enabled: client.privacy_mode, can_modify, Shield { class: "size-4" } }
                    }
                }
            }
        }
    }
}

#[component]
fn Permission(
    client_id: i32,
    name: &'static str,
    label: &'static str,
    enabled: bool,
    can_modify: bool,
    children: Element,
) -> Element {
    let label = tr(label);
    let status = tr(if enabled { "On" } else { "Off" });
    rsx! {
        li { class: "flex min-w-0 items-center gap-2 rounded-lg border bg-card px-3 py-2",
            div { class: if enabled { "text-info-dark" } else { "text-muted-foreground" },
                {children}
            }
            div { class: "min-w-0 flex-1",
                p { class: "text-xs font-medium [overflow-wrap:anywhere]", "{label}" }
                p { class: "text-[11px] text-muted-foreground", "{status}" }
            }
            Checkbox {
                checked: enabled,
                disabled: !can_modify,
                aria_label: "{label}: {status}",
                on_checked_change: move |value| update_permission(client_id, name, value),
            }
        }
    }
}

fn update_permission(id: i32, name: &'static str, enabled: bool) {
    spawn(async move {
        if !allow_action(id).await {
            return;
        }
        ui_cm_interface::switch_permission(id, name.to_owned(), enabled);
        STATE.send_modify(|state| {
            if let Some(client) = state.clients.get_mut(&id) {
                match name {
                    "keyboard" => client.keyboard = enabled,
                    "clipboard" => client.clipboard = enabled,
                    "audio" => client.audio = enabled,
                    "file" => client.file = enabled,
                    "restart" => client.restart = enabled,
                    "recording" => client.recording = enabled,
                    "block_input" => client.block_input = enabled,
                    "privacy_mode" => client.privacy_mode = enabled,
                    _ => {}
                }
            }
        });
    });
}

fn resize_chat(mut open: Signal<bool>, value: bool) {
    let window = window();
    window.set_inner_size(window_size(value));
    super::super::desktop::position_connection_manager(&window, value);
    open.set(value);
}

#[component]
fn Chat(client: ReadSignal<Client>, open: Signal<bool>, messages: Vec<ChatMessage>) -> Element {
    let mut draft = use_signal(String::new);
    let mut reset = use_signal(|| false);
    let current = client.read();
    let id = current.id;
    rsx! {
        aside { class: "desktop-chat flex-1 border-l",
            header {
                MessageSquare { class: "size-4 text-primary" }
                h2 { {tr("Chat")} }
                Button { size: ButtonSize::IconSm, variant: ButtonVariant::Ghost, title: "Close chat", aria_label: "Close chat", onclick: move |_| resize_chat(open, false), X { class: "size-4" } }
            }
            div { role: "log",
                if messages.is_empty() { p { class: "m-auto text-xs text-muted-foreground", {tr("No messages")} } }
                for message in messages {
                    p {
                        class: "chat-message",
                        class: if message.outgoing { "self-end bg-primary text-primary-foreground" } else { "self-start bg-card" },
                        "{message.text}"
                    }
                }
            }
            if current.authorized && !current.disconnected {
                form { onsubmit: move |event| {
                    event.prevent_default();
                    let Some(FormValue::Text(draft_text)) = event.get_first("message") else { return; };
                    let text = draft_text.trim().to_owned();
                    if !text.is_empty() {
                        let you = tr("You");
                        spawn(async move {
                            if allow_action(id).await {
                                ui_cm_interface::send_chat(id, text.clone());
                                push_message(id, ChatMessage { outgoing: true, text: format!("{you}: {text}") });
                                if draft() == draft_text {
                                    draft.set(String::new());
                                    reset.set(!reset());
                                }
                            }
                        });
                    }
                },
                    Input { key: "{reset()}", name: "message", placeholder: "Write a message", oninput: move |event: FormEvent| draft.set(event.value()) }
                    Button { button_type: "submit", disabled: draft().trim().is_empty(), {tr("Send")} }
                }
            }
        }
    }
}
