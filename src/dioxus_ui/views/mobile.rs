use super::super::prelude::*;
use super::super::session::{ChatMessage, InputGeometry};
use dioxus::html::FormValue;
use icons::{
    ArrowLeft, ChevronDown, ChevronRight, ChevronUp, Ellipsis, Hand, Keyboard, MessageSquare,
    MonitorUp, MousePointer2, Send, Smartphone,
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};
#[cfg(target_os = "android")]
use crate::input::{
    MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT, MOUSE_TYPE_DOWN, MOUSE_TYPE_MOVE, MOUSE_TYPE_UP,
};

#[cfg(target_os = "android")]
mod connection_dialog;
#[cfg(target_os = "android")]
mod keyboard;

#[cfg(target_os = "android")]
use super::super::android_modal::AndroidModal;
#[cfg(target_os = "android")]
use super::super::session::send_positioned_mouse_down;
#[cfg(target_os = "android")]
use icons::{
    Check, Command, LockKeyhole, MonitorCog, PanelsTopLeft, Phone, Plus, Power, Video, Volume1,
    Volume2,
};

#[derive(Clone, Copy)]
struct MobileTab {
    id: &'static str,
    label: &'static str,
    icon: UiIconName,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MobileTouchGesture {
    Idle,
    MouseTap,
    MouseMove,
    #[cfg(target_os = "android")]
    TrackpadMove,
    #[cfg(target_os = "android")]
    TrackpadDrag,
    AndroidHold,
    TwoFingerTap,
    Scroll,
}

#[component]
pub fn MobileHome() -> Element {
    let mut state = use_context::<super::super::state::AppState>();
    let tabs = mobile_tabs(state.incoming_only, state.outgoing_only);
    let tab_count = tabs.len();
    let initial_tab = tabs
        .first()
        .map(|tab| tab.id.to_owned())
        .unwrap_or_else(|| "settings".to_owned());
    let home_tab = initial_tab.clone();
    let mut selected_tab = use_signal(|| initial_tab);
    let connected = state.ui_state.read().connected;
    let android = cfg!(target_os = "android");
    let current_tab = selected_tab();
    let settings_detail = if android && current_tab == "settings" {
        let page = state.active_page.read();
        super::SETTINGS_SECTIONS
            .iter()
            .find(|(id, _, _)| *id == page.as_str())
    } else {
        None
    };
    let title = settings_detail
        .map(|(_, label, _)| *label)
        .or_else(|| {
            tabs.iter()
                .find(|tab| tab.id == current_tab)
                .map(|tab| tab.label)
        })
        .unwrap_or("RustDesk");
    let page_key = if android {
        settings_detail.map_or(current_tab.as_str(), |(id, _, _)| *id)
    } else {
        "mobile-page"
    };
    rsx! {
        document::Stylesheet { href: asset!("/assets/styles/mobile.css") }
        div {
            class: "mobile-shell flex min-h-0 w-full flex-col overflow-hidden bg-background text-foreground",
            class: if android && !connected && settings_detail.is_none() { "mobile-android android-top-level" } else if android && !connected { "mobile-android" } else { "" },
            tabindex: "0",
            onkeydown: move |event: KeyboardEvent| {
                if event.key() != Key::Escape {
                    return;
                }
                if connected {
                    if !android {
                        event.prevent_default();
                        close_mobile_session(state);
                    }
                } else if settings_detail.is_some() {
                    event.prevent_default();
                    state.active_page.set("home".to_owned());
                } else if selected_tab() != home_tab {
                    event.prevent_default();
                    selected_tab.set(home_tab.clone());
                }
            },
            {
                #[cfg(target_os = "android")]
                let connection_dialog = rsx! { connection_dialog::AndroidConnectionDialog {} };
                #[cfg(not(target_os = "android"))]
                let connection_dialog = rsx! {};
                connection_dialog
            }
            if connected {
                MobileRemotePage {}
            } else {
                if current_tab == "chat" {
                    MobileChatPage {}
                } else {
                    if android {
                        header { class: "mobile-header android-app-bar", class: if settings_detail.is_some() { "android-settings-detail" } else { "" },
                            div { class: "android-app-bar-inner",
                                if settings_detail.is_some() {
                                    Button {
                                        css_class: "mobile-icon-button android-back", variant: ButtonVariant::Ghost,
                                        title: "Back", aria_label: "Back",
                                        onclick: move |_| state.active_page.set("home".to_owned()),
                                        ArrowLeft { class: "size-5" }
                                    }
                                } else if current_tab == "connection" {
                                    img { class: "android-brand-icon", src: asset!("/res/dioxus/icon.svg"), alt: "" }
                                }
                                h1 { class: "min-w-0 flex-1 truncate", {tr(if current_tab == "connection" { "RustDesk" } else { title })} }
                                {
                                    #[cfg(target_os = "android")]
                                    let new_connection = if current_tab == "connection" { rsx! { AndroidNewConnection {} } } else { rsx! {} };
                                    #[cfg(not(target_os = "android"))]
                                    let new_connection = rsx! {};
                                    new_connection
                                }
                            }
                        }
                    } else {
                        header { class: "mobile-header flex shrink-0 items-center justify-center border-b border-border bg-card px-4",
                            h1 { class: "max-w-full truncate text-base font-semibold", {tr("RustDesk")} }
                        }
                    }
                    for page_key in std::iter::once(page_key) {
                        main {
                            key: "{page_key}",
                            class: if android { "android-main" } else { "" },
                            class: if !android && current_tab == "settings" { "flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden" } else { "min-h-0 min-w-0 flex-1 overflow-y-auto overscroll-contain" },
                            match current_tab.as_str() {
                                "connection" => rsx! { MobileConnectionPage {} },
                                "share" => rsx! { MobileSharePage {} },
                                "settings" if android => rsx! { AndroidSettingsPage { page: settings_detail.map(|(id, _, _)| *id) } },
                                _ => rsx! { MobileSettingsPage {} },
                            }
                        }
                    }
                }
                if settings_detail.is_none() {
                    nav { class: "mobile-nav grid shrink-0 border-t border-border bg-card", style: "--mobile-tab-count: {tab_count}", aria_label: tr("Main navigation"),
                        for tab in tabs.iter().copied() {
                            if android {
                                button {
                                    key: "mobile-tab-{tab.id}",
                                    r#type: "button",
                                    class: "android-nav-item",
                                    aria_current: if current_tab == tab.id { "page" } else { "false" },
                                    onclick: move |_| selected_tab.set(tab.id.to_owned()),
                                    span { class: "android-nav-icon", aria_hidden: "true",
                                        match tab.id {
                                            "chat" => rsx! { MessageSquare { class: "size-5" } },
                                            "share" => rsx! { MonitorUp { class: "size-5" } },
                                            _ => rsx! { UiIcon { icon: tab.icon } },
                                        }
                                    }
                                    span { class: "android-nav-label", {tr(tab.label)} }
                                }
                            } else {
                                Button {
                                    key: "mobile-tab-{tab.id}",
                                    css_class: if current_tab == tab.id { "mobile-nav-button bg-accent text-accent-foreground" } else { "mobile-nav-button text-muted-foreground" },
                                    variant: ButtonVariant::Ghost,
                                    aria_label: tab.label,
                                    onclick: move |_| {
                                        selected_tab.set(tab.id.to_owned());
                                        if tab.id == "settings" && !state.active_page.peek().starts_with("settings:") {
                                            state.active_page.set("settings:general".to_owned());
                                        }
                                    },
                                    UiIcon { icon: tab.icon }
                                    span { {tr(tab.label)} }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn mobile_tabs(incoming_only: bool, outgoing_only: bool) -> Vec<MobileTab> {
    #[cfg(not(target_os = "android"))]
    let _ = outgoing_only;
    let mut tabs = Vec::new();
    if !incoming_only {
        tabs.push(MobileTab {
            id: "connection",
            label: if cfg!(target_os = "android") { "Devices" } else { "Connection" },
            icon: if cfg!(target_os = "android") {
                UiIconName::Monitor
            } else {
                UiIconName::History
            },
        });
    }
    #[cfg(target_os = "android")]
    if !outgoing_only {
        tabs.push(MobileTab {
            id: "share",
            label: "Share screen",
            icon: UiIconName::Monitor,
        });
        tabs.push(MobileTab {
            id: "chat",
            label: "Chat",
            icon: UiIconName::Users,
        });
    }
    tabs.push(MobileTab {
        id: "settings",
        label: "Settings",
        icon: UiIconName::Settings,
    });
    tabs
}

#[cfg(target_os = "android")]
#[component]
fn AndroidNewConnection() -> Element {
    let state = use_context::<super::super::state::AppState>();
    let mut open = use_signal(|| false);
    let mut peer_id = state.peer_id;
    let session_active = state.session.read().is_some();
    rsx! {
        Button {
            css_class: "android-new-connection",
            title: "New connection", aria_label: "New connection", disabled: session_active,
            onclick: move |_| open.set(true),
            Plus { class: "size-5 shrink-0" }
            span { {tr("New connection")} }
        }
        if open() && !session_active {
            AndroidModal { id: "android-new-connection", title: "New connection", sheet: true, dismiss_on_backdrop: true, on_dismiss: move |_| open.set(false),
                form { class: "android-modal-content android-connect-form", onsubmit: move |event| {
                    event.prevent_default();
                    let id = peer_id();
                    if !id.trim().is_empty() && state.session.peek().is_none() {
                        open.set(false);
                        start_session(state.session, id, (state.password)(), Vec::new(), state.ui_state);
                    }
                },
                    label { r#for: "android-remote-id", {tr("Remote ID")} }
                    input {
                        id: "android-remote-id", name: "remote-id", autofocus: true,
                        autocomplete: "off", autocapitalize: "none", spellcheck: "false",
                        value: format_remote_id(&peer_id()), placeholder: tr("Enter remote ID"),
                        oninput: move |event: FormEvent| peer_id.set(format_remote_id(&event.value())),
                    }
                    Button {
                        css_class: "android-connect-button", button_type: "submit", disabled: peer_id().trim().is_empty(),
                        span { {tr("Connect")} }
                        ArrowRight { class: "size-5 shrink-0" }
                    }
                }
            }
        }
    }
}

#[component]
fn MobileConnectionPage() -> Element {
    let state = use_context::<super::super::state::AppState>();
    let mut peer_id = state.peer_id;
    let mut password = state.password;
    let mut two_factor_code = state.two_factor_code;
    let status = state.ui_state.read().clone();
    let mut peer_tab = state.peer_tab;
    let mut peers = (state.peer_cards)();
    if *peer_tab.read() == "favorites" {
        peers.retain(|peer| peer.favorite);
    }
    sort_peer_cards(&mut peers, &peer_tab.read(), &state.peer_sort.read());
    let android = cfg!(target_os = "android");
    let session_active = android && state.session.read().is_some();

    rsx! {
        div { class: "mobile-page flex flex-col gap-4", class: if android { "android-devices" } else { "" },
            if android {
                h2 { class: "android-screen-heading", {tr("Devices")} }
            } else {
                div { class: "flex items-center gap-2",
                    Input {
                        css_class: "h-12 min-w-0 flex-1 text-center text-base tabular-nums",
                        name: "remote-id",
                        value: format_remote_id(&peer_id()),
                        placeholder: "Enter remote ID",
                        oninput: move |event: FormEvent| peer_id.set(format_remote_id(&event.value())),
                    }
                    Button {
                        css_class: "h-12 w-12 shrink-0 p-0",
                        title: "Connect",
                        aria_label: "Connect",
                        disabled: peer_id().trim().is_empty() || state.session.read().is_some(),
                        onclick: move |_| start_session(state.session, peer_id(), password(), Vec::new(), state.ui_state),
                        ArrowRight { class: "block h-5 w-5 [&_svg]:block [&_svg]:size-full" }
                    }
                }
            }
            if !android && (!status.status.is_empty() || !status.message.is_empty()) {
                Card { css_class: "mobile-status w-full gap-2 px-4 py-3",
                    if !status.status.is_empty() { p { class: "text-sm font-medium", {tr(&status.status)} } }
                    if !status.message.is_empty() { p { class: "mt-1 text-xs text-muted-foreground [overflow-wrap:anywhere]", {tr(&status.message)} } }
                    if status.password_required {
                        div { class: "mobile-form flex gap-2",
                            Input { css_class: "min-w-0 flex-1", r#type: InputType::Password, value: password(), placeholder: "Password", oninput: move |event: FormEvent| password.set(event.value()) }
                            Button { onclick: move |_| if let Some(active) = state.session.read().as_ref() {
                                active.login(String::new(), String::new(), password(), (state.remember_password)());
                                update_ui_state(state.ui_state, |ui| { ui.password_required = false; ui.status = "Authenticating".to_owned(); });
                            }, {tr("Continue")} }
                        }
                    } else if status.two_factor_required {
                        div { class: "mobile-form flex gap-2",
                            Input { css_class: "min-w-0 flex-1", value: two_factor_code(), placeholder: "Two-factor code", oninput: move |event: FormEvent| two_factor_code.set(event.value()) }
                            Button { onclick: move |_| if let Some(active) = state.session.read().as_ref() {
                                active.send2fa(two_factor_code(), false);
                                update_ui_state(state.ui_state, |ui| { ui.two_factor_required = false; ui.status = "Verifying".to_owned(); });
                            }, {tr("Verify")} }
                        }
                    } else if status.retry_available {
                        Button { css_class: "mt-3", onclick: move |_| if let Some(active) = state.session.read().as_ref() {
                            active.reconnect(false);
                            update_ui_state(state.ui_state, |ui| { ui.status = "Connecting".to_owned(); ui.retry_available = false; });
                        }, {tr("Retry")} }
                    } else if state.session.read().is_some() {
                        Button { css_class: "mt-3", variant: ButtonVariant::Destructive, onclick: move |_| close_mobile_session(state), {tr("Cancel connection")} }
                    }
                }
            }
            div { class: "flex min-w-0 flex-col gap-3",
                div { class: "mobile-peer-tabs grid grid-cols-2 gap-1 rounded-lg bg-muted p-1",
                    for (id, label) in [("recent", "Recent sessions"), ("favorites", "Favorites")] {
                        if android {
                            button {
                                r#type: "button",
                                class: "android-peer-segment",
                                aria_pressed: peer_tab() == id,
                                onclick: move |_| peer_tab.set(id.to_owned()),
                                if id == "favorites" { Star { class: "size-4 shrink-0" } }
                                else { History { class: "size-4 shrink-0" } }
                                span { {tr(label)} }
                            }
                        } else {
                            Button {
                                css_class: if peer_tab() == id { "bg-card text-foreground shadow-sm" } else { "text-muted-foreground" },
                                variant: ButtonVariant::Ghost,
                                onclick: move |_| peer_tab.set(id.to_owned()),
                                {tr(label)}
                            }
                        }
                    }
                }
                if peers.is_empty() {
                    div { class: "android-empty-state flex flex-col items-center gap-2 py-8 text-center text-sm text-muted-foreground",
                        if peer_tab() == "favorites" { Star { class: "size-6" } } else { History { class: "size-6" } }
                        p { {tr(if peer_tab() == "favorites" { "No favorites" } else { "No recent sessions" })} }
                    }
                } else {
                    div { class: if android { "android-peer-list" } else { "divide-y divide-border overflow-hidden rounded-lg border border-border bg-card" },
                        for peer in peers {
                            {
                                let name = peer_display_name(&peer);
                                let subtitle = peer_subtitle(&peer);
                                let id = peer.id;
                                let online = peer.online;
                                let mobile = peer.platform.eq_ignore_ascii_case("android") || peer.platform.eq_ignore_ascii_case("ios");
                                rsx! {
                                    button {
                                        key: "mobile-peer-{id}",
                                        r#type: "button",
                                        class: "flex min-h-16 w-full items-center gap-3 px-4 py-2 text-left active:bg-accent",
                                        class: if android { "android-peer-row" } else { "" },
                                        disabled: session_active,
                                        onclick: move |_| {
                                            peer_id.set(format_remote_id(&id));
                                            start_session(state.session, id.clone(), String::new(), Vec::new(), state.ui_state);
                                        },
                                        if android {
                                            span { class: "android-device-icon",
                                                aria_hidden: "true",
                                                if mobile { Smartphone { class: "size-5" } } else { Monitor { class: "size-5" } }
                                                if online { span { class: "android-online-dot" } }
                                            }
                                        } else {
                                            span { class: if online { "h-2.5 w-2.5 shrink-0 rounded-full bg-success" } else { "h-2.5 w-2.5 shrink-0 rounded-full bg-muted-foreground" } }
                                        }
                                        span { class: "min-w-0 flex-1",
                                            span { class: "block truncate text-sm font-medium", "{name}" }
                                            if !subtitle.is_empty() { span { class: "block truncate text-xs text-muted-foreground", "{subtitle}" } }
                                        }
                                        if android { ChevronRight { class: "size-4 shrink-0 text-muted-foreground" } }
                                        else { ArrowRight { class: "h-4 w-4 shrink-0 text-muted-foreground" } }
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

#[cfg(target_os = "android")]
#[component]
fn MobileChatPage() -> Element {
    let state = use_context::<super::super::state::AppState>();
    let mut updates = use_hook(super::super::connection_manager::subscribe_mobile_chat);
    let mut snapshot = use_signal(|| updates.borrow_and_update().clone());
    use_future(move || {
        let mut updates = updates.clone();
        async move {
            loop {
                snapshot.set(updates.borrow_and_update().clone());
                if updates.changed().await.is_err() {
                    break;
                }
            }
        }
    });
    let mut selected_id = state.mobile_chat_id;
    let data = snapshot.read();
    let clients = data.clients.values().filter(|client| !client.disconnected);
    let selected = selected_id();
    let active = clients
        .clone()
        .find(|client| client.id == selected)
        .or_else(|| clients.clone().next());
    let active_id = active.map(|client| client.id);
    let title = active.map_or_else(|| tr("Chat"), |client| mobile_chat_label(client).to_owned());
    let messages: Vec<_> = data
        .messages
        .iter()
        .filter(|(id, _)| Some(*id) == active_id)
        .collect();

    rsx! {
        header { class: "mobile-header android-app-bar",
            div { class: "android-app-bar-inner",
                h1 { class: "min-w-0 truncate", "{title}" }
                if active.is_some() {
                    span { class: "h-2.5 w-2.5 shrink-0 rounded-full bg-success", role: "img", aria_label: tr("Connected") }
                }
            }
        }
        main { class: "android-main mobile-page flex min-h-0 flex-1 flex-col overflow-hidden overscroll-contain",
            if let Some(active) = active {
                if clients.clone().count() > 1 {
                    div { class: "mb-3 flex shrink-0 gap-2 overflow-x-auto pb-1",
                        for client in clients {
                            {
                                let id = client.id;
                                let label = mobile_chat_label(client);
                                rsx! {
                                    Button {
                                        key: "mobile-chat-client-{id}",
                                        css_class: if active_id == Some(id) { "android-chat-client bg-accent text-accent-foreground" } else { "android-chat-client" },
                                        variant: ButtonVariant::Outline,
                                        onclick: move |_| selected_id.set(id),
                                        span { class: "truncate", "{label}" }
                                    }
                                }
                            }
                        }
                    }
                }
                for active in std::iter::once(active) {
                    div { key: "{active.id}", class: "flex min-h-0 flex-1 flex-col",
                        div { class: "android-chat-log min-h-0 flex flex-1 flex-col gap-2 overflow-y-auto", role: "log", aria_live: "polite",
                            if messages.is_empty() { p { class: "text-sm text-muted-foreground", {tr("No messages")} } }
                            for (index, (_, message)) in messages.iter().enumerate() {
                                p {
                                    key: "mobile-message-{index}",
                                    class: "android-message whitespace-pre-wrap text-sm [overflow-wrap:anywhere]",
                                    class: if message.outgoing { "ml-auto bg-primary/10" } else { "mr-auto" },
                                    "{message.text}"
                                }
                            }
                        }
                        MobileChatComposer { id: active.id, enabled: active.authorized }
                    }
                }
            } else {
                div { class: "flex flex-1 flex-col items-center justify-center gap-3 text-center text-muted-foreground",
                    span { class: "android-device-icon", MessageSquare { class: "size-5" } }
                    p { {tr("No active connections")} }
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
fn mobile_chat_label(client: &crate::ui_cm_interface::Client) -> &str {
    if client.name.is_empty() {
        &client.peer_id
    } else {
        &client.name
    }
}

#[cfg(target_os = "android")]
#[component]
fn MobileChatComposer(id: i32, enabled: bool) -> Element {
    let mut reset = use_signal(|| false);
    rsx! {
        form { class: "mobile-form android-chat-composer flex shrink-0 gap-2", onsubmit: move |event| {
            event.prevent_default();
            let Some(FormValue::Text(value)) = event.get_first("message") else { return; };
            let text = value.trim().to_owned();
            if enabled && !text.is_empty() && super::super::connection_manager::send_mobile_chat(id, text) {
                reset.set(!reset());
            }
        },
            Input { key: "{reset()}", css_class: "min-w-0 flex-1", name: "message", placeholder: tr("Write a message"), disabled: !enabled }
            Button {
                css_class: "mobile-icon-button", button_type: "submit", title: "Send", aria_label: "Send",
                disabled: !enabled,
                Send { class: "size-5" }
            }
        }
    }
}

#[cfg(not(target_os = "android"))]
#[component]
fn MobileChatPage() -> Element {
    rsx! {}
}

#[cfg(target_os = "android")]
#[component]
fn MobileSharePage() -> Element {
    let mut state = use_context::<super::super::state::AppState>();
    rsx! {
        div { class: "mobile-page flex flex-col gap-4",
            section { class: "android-share",
                div { class: "android-share-heading",
                    span { class: "android-device-icon", aria_hidden: "true", MonitorUp { class: "size-5" } }
                    h2 { class: "android-screen-heading", {tr("Your Device")} }
                }
                div { class: "android-device-section",
                    div { class: "android-credential",
                        div { class: "min-w-0 flex-1",
                            p { class: "text-xs text-muted-foreground", {tr("ID")} }
                            p { class: "android-credential-value", "{(state.local_device_id)()}" }
                        }
                        Button { css_class: "mobile-icon-button", variant: ButtonVariant::Ghost, title: "Copy ID", aria_label: "Copy ID", onclick: move |_| copy_text_to_clipboard((state.local_device_id)()), Copy { class: "size-4" } }
                    }
                    div { class: "android-credential",
                        div { class: "min-w-0 flex-1",
                            p { class: "text-xs text-muted-foreground", {tr("One-time Password")} }
                            p { class: "android-credential-value", "{(state.temporary_password)()}" }
                        }
                        Button { css_class: "mobile-icon-button", variant: ButtonVariant::Ghost, title: "Refresh", aria_label: "Refresh", onclick: move |_| {
                            crate::ui_interface::update_temporary_password();
                            state.temporary_password.set(crate::ui_interface::temporary_password());
                        }, RefreshCw { class: "size-4" } }
                        Button { css_class: "mobile-icon-button", variant: ButtonVariant::Ghost, title: "Copy password", aria_label: "Copy password", onclick: move |_| copy_text_to_clipboard((state.temporary_password)()), Copy { class: "size-4" } }
                    }
                }
                div { class: "android-service-status", ServiceStatus { status: (state.service_status)() } }
            }
            div { class: "mobile-incoming", super::super::connection_manager::Panel {} }
        }
    }
}

#[cfg(not(target_os = "android"))]
#[component]
fn MobileSharePage() -> Element {
    rsx! {}
}

#[component]
fn AndroidSettingsPage(page: Option<&'static str>) -> Element {
    let state = use_context::<super::super::state::AppState>();
    let mut active_page = state.active_page;
    let show_account = !hbb_common::config::is_disable_account();
    rsx! {
        if let Some(page) = page {
            div { class: "mobile-page mobile-settings-content",
                SettingsContent {
                    page: page.to_owned(),
                    codec_state: state.codec_state,
                    has_hardware_codec: state.has_hardware_codec,
                    hardware_codec: state.hardware_codec,
                }
            }
        } else {
            nav { class: "mobile-page android-settings-index", aria_label: tr("Settings sections"),
                for (key, section) in [("connection", &super::SETTINGS_SECTIONS[..3]), ("app", &super::SETTINGS_SECTIONS[3..])] {
                    div { key: "{key}", class: "android-settings-group",
                        for (page, label, icon) in section.iter().copied() {
                            if page != "settings:account" || show_account {
                                button {
                                    key: "android-setting-{page}",
                                    r#type: "button",
                                    class: "android-setting-row",
                                    onclick: move |_| active_page.set(page.to_owned()),
                                    span { class: "android-device-icon", aria_hidden: "true", UiIcon { icon } }
                                    span { class: "min-w-0 flex-1 [overflow-wrap:anywhere]", {tr(label)} }
                                    ChevronRight { class: "size-4 shrink-0 text-muted-foreground" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn MobileSettingsPage() -> Element {
    let state = use_context::<super::super::state::AppState>();
    let mut active_page = state.active_page;
    use_effect(move || {
        if !active_page.peek().starts_with("settings:") {
            active_page.set("settings:general".to_owned());
        }
    });
    let show_account = !hbb_common::config::is_disable_account();
    let tabs = super::SETTINGS_SECTIONS.iter().copied().filter(|(page, _, _)| {
        *page != "settings:account" || show_account
    });
    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col",
            nav { class: "mobile-settings-tabs border-b border-border bg-card", aria_label: tr("Settings sections"),
                div { class: "mobile-page flex gap-1",
                    for (page, label, _) in tabs {
                        Button {
                            key: "mobile-setting-tab-{page}",
                            css_class: if active_page() == page { "shrink-0 bg-accent text-accent-foreground" } else { "shrink-0 text-muted-foreground" },
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| active_page.set(page.to_owned()),
                            {tr(label)}
                        }
                    }
                }
            }
            section { class: "min-h-0 flex-1 overflow-y-auto overscroll-contain",
                div { class: "mobile-page mobile-settings-content",
                    SettingsContent {
                        key: "{active_page()}",
                        page: active_page(),
                        codec_state: state.codec_state,
                        has_hardware_codec: state.has_hardware_codec,
                        hardware_codec: state.hardware_codec,
                    }
                }
            }
        }
    }
}

#[component]
fn MobileRemotePage() -> Element {
    let state = use_context::<super::super::state::AppState>();
    let status = state.ui_state.read().clone();
    let session = state.session;
    let mut toolbar_visible = use_signal(|| true);
    let mut keyboard_open = use_signal(|| false);
    #[cfg(not(target_os = "android"))]
    let mut keyboard_text = use_signal(String::new);
    let mut chat_open = use_signal(|| false);
    #[cfg(not(target_os = "android"))]
    let mut chat_text = use_signal(String::new);
    #[cfg(target_os = "android")]
    let mut chat_reset = use_signal(|| false);
    let mut gesture_help = use_signal(|| false);
    let mut actions_open = use_signal(|| false);
    #[cfg(target_os = "android")]
    let mut confirm_disconnect = use_signal(|| false);
    #[cfg(target_os = "android")]
    let mut confirm_restart = use_signal(|| false);
    #[cfg(target_os = "android")]
    let mut display_options_open = use_signal(|| false);
    #[cfg(target_os = "android")]
    let mut options_revision = use_signal(|| 0u32);
    #[cfg(target_os = "android")]
    let custom_quality = use_signal(|| {
        session
            .peek()
            .as_ref()
            .and_then(|active| active.get_custom_image_quality().first().copied())
            .unwrap_or(50)
            .to_string()
    });
    #[cfg(target_os = "android")]
    let custom_fps = use_signal(|| {
        session
            .peek()
            .as_ref()
            .and_then(|active| active.get_option(OPTION_CUSTOM_FPS.to_owned()).parse::<i32>().ok())
            .unwrap_or(30)
            .to_string()
    });
    #[cfg(target_os = "android")]
    let mut custom_quality_error = use_signal(String::new);
    let session_info = session.read();
    let peer_is_android = session_info.as_ref().is_some_and(|active| {
        active
            .get_platform(true)
            .to_ascii_lowercase()
            .contains("android")
    });
    #[cfg(target_os = "android")]
    let peer_supports_restart = session_info.as_ref().is_some_and(|active| {
        matches!(
            active.get_platform(true).to_ascii_lowercase().as_str(),
            "windows" | "linux" | "macos"
        )
    });
    let local_touch_mode = crate::ui_interface::get_local_option(OPTION_TOUCH_MODE.to_owned());
    let initial_touch_mode = if peer_is_android {
        true
    } else if local_touch_mode.is_empty() {
        session_info
            .as_ref()
            .is_some_and(|active| !active.get_option(OPTION_TOUCH_MODE.to_owned()).is_empty())
    } else {
        local_touch_mode == "Y"
    };
    drop(session_info);
    let mut touch_mode = use_signal(|| initial_touch_mode);
    let can_control = session
        .read()
        .as_ref()
        .is_some_and(mobile_session_can_control);
    #[cfg(target_os = "android")]
    let show_quality_monitor = session
        .peek()
        .as_ref()
        .is_some_and(|active| active.get_toggle_option("show-quality-monitor".to_owned()));
    #[cfg(not(target_os = "android"))]
    let show_quality_monitor = false;
    #[cfg(target_os = "android")]
    let keyboard_permission = session
        .read()
        .as_ref()
        .is_some_and(|active| active.server_keyboard_enabled.read().is_ok_and(|enabled| *enabled));
    let display_count = status.displays.len();
    let current_display = status.current_display;
    let android = cfg!(target_os = "android");
    let trackpad = android && !touch_mode() && !peer_is_android;
    let mode_label = if touch_mode() {
        "Touch mode"
    } else {
        "Mouse mode"
    };
    #[cfg(target_os = "android")]
    let chat_input = rsx! { Input { key: "{chat_reset()}", css_class: "min-w-0 flex-1", name: "mobile-remote-chat-text", placeholder: tr("Write a message") } };
    #[cfg(not(target_os = "android"))]
    let chat_input = rsx! { Input { css_class: "min-w-0 flex-1", name: "mobile-remote-chat-text", value: chat_text(), placeholder: tr("Write a message"), oninput: move |event: FormEvent| chat_text.set(event.value()) } };
    #[cfg(not(target_os = "android"))]
    let keyboard_input = rsx! { Input { css_class: "min-w-0 flex-1", name: "mobile-keyboard-text", value: keyboard_text(), placeholder: "Type text for the remote device", oninput: move |event: FormEvent| keyboard_text.set(event.value()) } };
    #[cfg(target_os = "android")]
    let chat_submit_disabled = false;
    #[cfg(not(target_os = "android"))]
    let chat_submit_disabled = chat_text().trim().is_empty();
    #[cfg(not(target_os = "android"))]
    let keyboard_submit_disabled = keyboard_text().is_empty();

    let toggle_touch_mode = move |_| {
        let next = !touch_mode();
        touch_mode.set(next);
        crate::ui_interface::set_local_option(OPTION_TOUCH_MODE.to_owned(), if next { "Y" } else { "N" }.to_owned());
    };

    rsx! {
        div { class: "relative flex min-h-0 flex-1 flex-col overflow-hidden bg-[#090a0b]",
            class: if android { "android-remote" } else { "" },
            onkeydown: move |event| {
                #[cfg(target_os = "android")]
                if event.key() == Key::Escape {
                    event.prevent_default();
                    confirm_disconnect.set(true);
                }
                #[cfg(not(target_os = "android"))]
                let _ = event;
            },
            main { class: "relative flex min-h-0 flex-1 items-center justify-center overflow-hidden",
                class: if !toolbar_visible() { "mobile-toolbar-collapsed" } else { "" },
                MobileRemoteSurface { touch_mode: touch_mode(), peer_is_android, show_quality_monitor }
                if gesture_help() {
                    MobileRemoteOverlay { id: "android-gesture-dialog", title: "Touch gestures", legacy_aside: true, on_dismiss: move |_| gesture_help.set(false),
                        legacy_class: "mobile-overlay z-20 overflow-y-auto overscroll-contain rounded-xl border border-border bg-card p-4 text-sm text-card-foreground shadow-lg",
                        if !android { h2 { class: "mb-2 font-semibold", {tr("Touch gestures")} } }
                        ul { class: if android { "android-modal-content text-muted-foreground" } else { "space-y-1 text-muted-foreground" },
                            li { {tr(if trackpad { "Tap to click at the pointer" } else { "Tap to click" })} }
                            li { {tr(if trackpad { "Swipe to move the pointer" } else { "Drag to move or select" })} }
                            li { {tr(if trackpad { "Tap with two fingers to right-click" } else { "Long press for right-click" })} }
                            if trackpad { li { {tr("Hold, then move to drag")} } }
                            li { {tr("Use two fingers to scroll")} }
                            li { {tr("Use the keyboard button to type on the remote device")} }
                        }
                    }
                }
                {
                    #[cfg(target_os = "android")]
                    let actions = if actions_open() {
                        rsx! {
                            AndroidModal { id: "android-actions-dialog", title: "More actions", sheet: true, dismiss_on_backdrop: true, on_dismiss: move |_| actions_open.set(false),
                                div { class: "android-session-actions",
                                    Button { variant: ButtonVariant::Ghost, onclick: move |_| { actions_open.set(false); chat_open.set(true); },
                                        MessageSquare { class: "size-5 shrink-0" }
                                        span { {tr("Text chat")} }
                                    }
                                    if status.remote_permissions.get("audio") != Some(&false) {
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| if let Some(active) = session.read().as_ref() {
                                            if state.ui_state.read().voice_call.is_empty() { active.request_voice_call(); } else { active.close_voice_call(); }
                                            actions_open.set(false);
                                        },
                                            Phone { class: "size-5 shrink-0" }
                                            span { {tr(if status.voice_call.is_empty() { "Voice call" } else { "End voice call" })} }
                                        }
                                    }
                                    if status.remote_permissions.get("recording") != Some(&false) || status.recording {
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| if let Some(active) = session.read().as_ref() {
                                            active.record_screen(!state.ui_state.read().recording);
                                            actions_open.set(false);
                                        },
                                            Video { class: "size-5 shrink-0" }
                                            span { {tr(if status.recording { "Stop session recording" } else { "Start session recording" })} }
                                        }
                                    }
                                    if !status.fingerprint.is_empty() {
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                                            copy_text_to_clipboard(state.ui_state.read().fingerprint.clone());
                                            actions_open.set(false);
                                        },
                                            Copy { class: "size-5 shrink-0" }
                                            span { {tr("Copy Fingerprint")} }
                                        }
                                    }
                                    if peer_supports_restart && can_control && status.remote_permissions.get("restart") != Some(&false) {
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                                            actions_open.set(false);
                                            confirm_restart.set(true);
                                        },
                                            icons::RotateCcw { class: "size-5 shrink-0" }
                                            span { {tr("Restart remote device")} }
                                        }
                                    }
                                    if display_count > 1 {
                                        Button { variant: ButtonVariant::Ghost,
                                            onclick: move |_| if let Some(active) = session.read().as_ref() {
                                                active.switch_display((current_display + 1).rem_euclid(display_count as i32));
                                            },
                                            Monitor { class: "size-5 shrink-0" }
                                            span { {tr("Switch display")} }
                                            span { class: "android-display-count", "{current_display + 1}/{display_count}" }
                                        }
                                    }
                                    if can_control && !peer_is_android {
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                                            if let Some(active) = session.peek().as_ref().filter(|active| mobile_session_can_control(active)) {
                                                let geometry = InputGeometry::from_state(&state.ui_state.read());
                                                send_trackpad_click(active, Default::default(), MOUSE_BUTTON_RIGHT, geometry);
                                            }
                                            actions_open.set(false);
                                        },
                                            MousePointer2 { class: "size-5 shrink-0" }
                                            span { {tr("Right click")} }
                                        }
                                    }
                                    Button { variant: ButtonVariant::Ghost, onclick: move |_| { actions_open.set(false); gesture_help.set(true); },
                                        CircleHelp { class: "size-5 shrink-0" }
                                        span { {tr("Touch gestures")} }
                                    }
                                    if peer_is_android && can_control {
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                                            if let Some(active) = session.read().as_ref() { send_mobile_apps(active.clone()); }
                                            actions_open.set(false);
                                        },
                                            PanelsTopLeft { class: "size-5 shrink-0" }
                                            span { {tr("Apps")} }
                                        }
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                                            if let Some(active) = session.read().as_ref() { send_mobile_control_key(active.clone(), ControlKey::VolumeUp); }
                                            actions_open.set(false);
                                        },
                                            Volume2 { class: "size-5 shrink-0" }
                                            span { {tr("Volume up")} }
                                        }
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                                            if let Some(active) = session.read().as_ref() { send_mobile_control_key(active.clone(), ControlKey::VolumeDown); }
                                            actions_open.set(false);
                                        },
                                            Volume1 { class: "size-5 shrink-0" }
                                            span { {tr("Volume down")} }
                                        }
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                                            if let Some(active) = session.read().as_ref() { send_mobile_control_key(active.clone(), ControlKey::Power); }
                                            actions_open.set(false);
                                        },
                                            Power { class: "size-5 shrink-0" }
                                            span { {tr("Power")} }
                                        }
                                    }
                                    if can_control {
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                                            if let Some(active) = session.read().as_ref() { active.ctrl_alt_del(); }
                                            actions_open.set(false);
                                        },
                                            Command { class: "size-5 shrink-0" }
                                            span { {tr("Insert Ctrl + Alt + Del")} }
                                        }
                                        Button { variant: ButtonVariant::Ghost, onclick: move |_| {
                                            if let Some(active) = session.read().as_ref() { active.lock_screen(); }
                                            actions_open.set(false);
                                        },
                                            LockKeyhole { class: "size-5 shrink-0" }
                                            span { {tr("Insert Lock")} }
                                        }
                                    }
                                    Button { variant: ButtonVariant::Ghost, disabled: display_count == 0, onclick: move |_| {
                                        if let Some(active) = session.read().as_ref() { active.refresh_video(current_display); }
                                        actions_open.set(false);
                                    },
                                        RefreshCw { class: "size-5 shrink-0" }
                                        span { {tr("Refresh")} }
                                    }
                                    Button { css_class: "android-session-end text-destructive hover:text-destructive", variant: ButtonVariant::Ghost, onclick: move |_| {
                                        actions_open.set(false);
                                        confirm_disconnect.set(true);
                                    },
                                        X { class: "size-5 shrink-0" }
                                        span { {tr("Disconnect")} }
                                    }
                                }
                            }
                        }
                    } else { rsx! {} };
                    #[cfg(not(target_os = "android"))]
                    let actions = rsx! {};
                    actions
                }
                {
                    #[cfg(target_os = "android")]
                    let display_options = if display_options_open() {
                        let _ = options_revision();
                        let quality = session.peek().as_ref().map(|active| active.get_image_quality()).unwrap_or_default();
                        let quality = if quality.is_empty() { "balanced" } else { quality.as_str() };
                        let codec = session.peek().as_ref().map(|active| active.get_option(OPTION_CODEC_PREFERENCE.to_owned())).unwrap_or_default();
                        let codec = if codec.is_empty() { "auto" } else { codec.as_str() };
                        let codecs = session.peek().as_ref().map(|active| active.alternative_codecs()).unwrap_or_default();
                        let current_resolution = usize::try_from(current_display).ok().and_then(|index| status.displays.get(index)).map(|display| {
                            let scale = if display.scale.is_finite() && display.scale > 0.0 { display.scale } else { 1.0 };
                            ((display.width as f64 / scale) as i32, (display.height as f64 / scale) as i32)
                        });
                        let resolutions = status.resolutions.clone();
                        let resolution_supported = session.peek().as_ref().is_some_and(|active| {
                            active.get_peer_version() >= hbb_common::get_version_number("1.2.0")
                        });
                        rsx! {
                            AndroidModal { id: "android-display-options-dialog", title: "Display options", sheet: true, dismiss_on_backdrop: true, on_dismiss: move |_| display_options_open.set(false),
                                div { class: "android-display-options",
                                    if status.displays.len() > 1 {
                                        section {
                                            h3 { {tr("Select Monitor")} }
                                            for (index, display) in status.displays.iter().enumerate() {
                                                MobileSessionOption {
                                                    label: format!("{} · {} × {}", index + 1, display.width, display.height),
                                                    checked: current_display == index as i32,
                                                    radio: true,
                                                    disabled: !display.online,
                                                    onclick: move |_| {
                                                        if let Some(active) = session.peek().as_ref() { active.switch_display(index as i32); }
                                                        display_options_open.set(false);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    section {
                                        h3 { {tr("Image Quality")} }
                                        for (value, label) in [("best", "Good image quality"), ("balanced", "Balanced"), ("low", "Optimize reaction time"), ("custom", "Custom")] {
                                            MobileSessionOption {
                                                label: tr(label), checked: quality == value, radio: true,
                                                onclick: move |_| {
                                                    if let Some(active) = session.peek().as_ref() { active.save_image_quality(value.to_owned()); }
                                                    options_revision += 1;
                                                }
                                            }
                                        }
                                        if quality == "custom" {
                                            form { class: "android-custom-quality grid grid-cols-[minmax(0,1fr)_5rem] items-center gap-2 px-2", onsubmit: move |event| {
                                                event.prevent_default();
                                                let bitrate = event.get_first("android-custom-quality").and_then(|value| match value {
                                                    FormValue::Text(value) if !value.trim().is_empty() => Some(value),
                                                    _ => None,
                                                }).unwrap_or_else(|| custom_quality()).trim().parse::<i32>().ok();
                                                let fps = event.get_first("android-custom-fps").and_then(|value| match value {
                                                    FormValue::Text(value) if !value.trim().is_empty() => Some(value),
                                                    _ => None,
                                                }).unwrap_or_else(|| custom_fps()).trim().parse::<i32>().ok();
                                                let Some((bitrate, fps)) = bitrate.zip(fps).filter(|(bitrate, fps)| (1..=100).contains(bitrate) && (5..=120).contains(fps)) else {
                                                    custom_quality_error.set("Enter a bitrate between 1 and 100 and an FPS between 5 and 120.".to_owned());
                                                    return;
                                                };
                                                if let Some(active) = session.peek().as_ref() {
                                                    active.save_custom_image_quality(bitrate);
                                                    active.set_custom_fps(fps);
                                                    custom_quality_error.set(String::new());
                                                }
                                            },
                                                label { r#for: "android-custom-quality", {tr("Bitrate (%)")} }
                                                input { id: "android-custom-quality", name: "android-custom-quality", r#type: "number", min: "1", max: "100", class: "h-10 rounded-md border border-input bg-background px-2 text-foreground", placeholder: "{custom_quality()}" }
                                                label { r#for: "android-custom-fps", "FPS" }
                                                input { id: "android-custom-fps", name: "android-custom-fps", r#type: "number", min: "5", max: "120", class: "h-10 rounded-md border border-input bg-background px-2 text-foreground", placeholder: "{custom_fps()}" }
                                                if !custom_quality_error().is_empty() { p { class: "col-span-2 text-xs text-destructive", role: "alert", {tr(&custom_quality_error())} } }
                                                Button { css_class: "col-span-2", button_type: "submit", {tr("Save")} }
                                            }
                                        }
                                    }
                                    section {
                                        h3 { {tr("Codec")} }
                                        for (value, label, supported) in [("auto", "Auto", true), ("vp8", "VP8", codecs.0), ("vp9", "VP9", true), ("av1", "AV1", codecs.1), ("h264", "H264", codecs.2), ("h265", "H265", codecs.3)] {
                                            if supported {
                                                MobileSessionOption {
                                                    label: label.to_owned(), checked: codec == value, radio: true,
                                                    onclick: move |_| if let Some(active) = session.peek().as_ref() {
                                                        active.set_option(OPTION_CODEC_PREFERENCE.to_owned(), value.to_owned());
                                                        active.update_supported_decodings();
                                                        options_revision += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if status.current_display >= 0 && status.resolutions.len() > 1 {
                                        section {
                                            h3 { {tr("Resolution")} }
                                            for resolution in resolutions.into_iter().filter(|resolution| resolution.width > 0 && resolution.height > 0) {
                                                MobileSessionOption {
                                                    label: format!("{} × {}", resolution.width, resolution.height),
                                                    checked: current_resolution == Some((resolution.width, resolution.height)),
                                                    radio: true,
                                                    disabled: !can_control || !resolution_supported,
                                                    onclick: move |_| if let Some(active) = session.peek().as_ref() {
                                                        active.change_resolution(current_display, resolution.width, resolution.height);
                                                        display_options_open.set(false);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    section {
                                        h3 { {tr("Options")} }
                                        MobileSessionOption {
                                            label: tr("Show quality monitor"),
                                            checked: session.peek().as_ref().is_some_and(|active| active.get_toggle_option("show-quality-monitor".to_owned())),
                                            onclick: move |_| { if let Some(active) = session.peek().as_ref() { active.toggle_option("show-quality-monitor".to_owned()); } options_revision += 1; }
                                        }
                                        MobileSessionOption {
                                            label: tr("Show remote cursor"),
                                            checked: session.peek().as_ref().is_some_and(|active| active.get_toggle_option("show-remote-cursor".to_owned())),
                                            onclick: move |_| { if let Some(active) = session.peek().as_ref() { active.toggle_option("show-remote-cursor".to_owned()); } options_revision += 1; }
                                        }
                                        MobileSessionOption {
                                            label: tr("Zoom cursor"),
                                            checked: session.peek().as_ref().is_some_and(|active| active.get_toggle_option("zoom-cursor".to_owned())),
                                            onclick: move |_| { if let Some(active) = session.peek().as_ref() { active.toggle_option("zoom-cursor".to_owned()); } options_revision += 1; }
                                        }
                                        if status.remote_permissions.get("audio") != Some(&false) {
                                            MobileSessionOption {
                                                label: tr("Mute"), checked: session.peek().as_ref().is_some_and(|active| active.get_toggle_option("disable-audio".to_owned())),
                                                onclick: move |_| { if let Some(active) = session.peek().as_ref() { active.toggle_option("disable-audio".to_owned()); } options_revision += 1; }
                                            }
                                        }
                                        if status.remote_permissions.get("clipboard") != Some(&false) {
                                            MobileSessionOption {
                                                label: tr("Disable clipboard"), checked: session.peek().as_ref().is_some_and(|active| active.get_toggle_option("disable-clipboard".to_owned())), disabled: !can_control,
                                                onclick: move |_| { if let Some(active) = session.peek().as_ref() { active.toggle_option("disable-clipboard".to_owned()); } options_revision += 1; }
                                            }
                                        }
                                        if keyboard_permission {
                                            MobileSessionOption {
                                                label: tr("View only"), checked: !can_control,
                                                onclick: move |_| { if let Some(active) = session.peek().as_ref() { active.toggle_option("view-only".to_owned()); } options_revision += 1; }
                                            }
                                            if !peer_is_android {
                                                MobileSessionOption {
                                                    label: tr("Lock after session end"), checked: session.peek().as_ref().is_some_and(|active| active.get_toggle_option("lock-after-session-end".to_owned())), disabled: !can_control,
                                                    onclick: move |_| { if let Some(active) = session.peek().as_ref() { active.toggle_option("lock-after-session-end".to_owned()); } options_revision += 1; }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else { rsx! {} };
                    #[cfg(not(target_os = "android"))]
                    let display_options = rsx! {};
                    display_options
                }
                if !android && actions_open() {
                    MobileRemoteOverlay { id: "android-actions-dialog", title: "More actions", content_class: "android-modal-content mobile-actions", on_dismiss: move |_| actions_open.set(false),
                        legacy_class: "mobile-overlay mobile-actions z-30 grid grid-cols-2 gap-2 overflow-y-auto overscroll-contain rounded-xl border border-border bg-card p-3 text-card-foreground shadow-lg",
                        Button { variant: ButtonVariant::Outline, disabled: !can_control, onclick: move |_| {
                            if let Some(active) = session.read().as_ref() { active.ctrl_alt_del(); }
                            actions_open.set(false);
                        }, {tr("Insert Ctrl + Alt + Del")} }
                        Button { variant: ButtonVariant::Outline, disabled: !can_control, onclick: move |_| {
                            if let Some(active) = session.read().as_ref() { active.lock_screen(); }
                            actions_open.set(false);
                        }, {tr("Insert Lock")} }
                        Button { variant: ButtonVariant::Outline, disabled: display_count == 0, onclick: move |_| {
                            if let Some(active) = session.read().as_ref() { active.refresh_video(current_display); }
                            actions_open.set(false);
                        }, {tr("Refresh")} }
                        if !android { Button { variant: ButtonVariant::Ghost, onclick: move |_| actions_open.set(false), {tr("Close")} } }
                    }
                }
                if chat_open() {
                    MobileRemoteOverlay { id: "android-chat-dialog", title: "Text chat", legacy_aside: true, on_dismiss: move |_| chat_open.set(false),
                        legacy_class: "mobile-overlay mobile-chat-overlay z-40 flex min-h-0 flex-col overflow-hidden rounded-xl border border-border bg-card text-card-foreground shadow-xl",
                        if !android { div { class: "flex shrink-0 items-center justify-between gap-2 border-b border-border px-3",
                            h2 { class: "font-semibold", {tr("Text chat")} }
                            Button { css_class: "mobile-icon-button", variant: ButtonVariant::Ghost, title: "Close", aria_label: "Close", onclick: move |_| chat_open.set(false), X { class: "size-4" } }
                        } }
                        div { class: "min-h-0 flex flex-1 flex-col gap-2 overflow-y-auto p-3", class: if android { "android-modal-chat-log" } else { "" }, role: "log", aria_live: "polite",
                            if status.chat.is_empty() {
                                p { class: "text-sm text-muted-foreground", {tr("No messages")} }
                            }
                            for (index, message) in status.chat.iter().enumerate() {
                                p {
                                    key: "mobile-remote-chat-{index}",
                                    class: if message.outgoing { "ml-auto max-w-[90%] rounded-lg bg-primary/10 px-3 py-2 text-right text-sm whitespace-pre-wrap [overflow-wrap:anywhere]" } else { "mr-auto max-w-[90%] rounded-lg bg-muted px-3 py-2 text-sm whitespace-pre-wrap [overflow-wrap:anywhere]" },
                                    "{message.text}"
                                }
                            }
                        }
                        form { class: "mobile-form flex shrink-0 gap-2 border-t border-border p-2", onsubmit: move |event| {
                            event.prevent_default();
                            let Some(FormValue::Text(value)) = event.get_first("mobile-remote-chat-text") else { return; };
                            let text = value.trim().to_owned();
                            if text.is_empty() { return; }
                            let current = session.peek();
                            let Some(active) = current.as_ref() else { return; };
                            active.send_chat(text.clone());
                            update_ui_state(state.ui_state, |ui| {
                                let chat = Arc::make_mut(&mut ui.chat);
                                if chat.len() >= 100 {
                                    chat.remove(0);
                                }
                                chat.push(ChatMessage { outgoing: true, text });
                            });
                            #[cfg(target_os = "android")]
                            chat_reset.set(!chat_reset());
                            #[cfg(not(target_os = "android"))]
                            chat_text.set(String::new());
                        },
                            {chat_input}
                            Button { button_type: "submit", disabled: chat_submit_disabled, {tr("Send")} }
                        }
                    }
                }
                if !toolbar_visible() {
                    Button {
                        css_class: "mobile-show-toolbar mobile-icon-button rounded-full shadow-lg",
                        title: "Show Toolbar",
                        aria_label: "Show Toolbar",
                        onclick: move |_| toolbar_visible.set(true),
                        ChevronUp { class: "size-5" }
                    }
                }
            }
            {
                #[cfg(target_os = "android")]
                let keyboard = rsx! {
                    if keyboard_open() && can_control {
                        keyboard::AndroidRemoteKeyboard { session, on_dismiss: move |_| keyboard_open.set(false) }
                    }
                };
                #[cfg(not(target_os = "android"))]
                let keyboard = rsx! {
                    if keyboard_open() && can_control {
                        MobileRemoteOverlay { id: "android-keyboard-dialog", title: "Keyboard", on_dismiss: move |_| keyboard_open.set(false),
                            form { class: "mobile-form flex shrink-0 gap-2 border-t border-border bg-card p-2", onsubmit: move |event| {
                                event.prevent_default();
                                let Some(FormValue::Text(text)) = event.get_first("mobile-keyboard-text") else { return; };
                                if !text.is_empty() {
                                    if let Some(active) = session.read().as_ref() { active.input_string(&text); }
                                    keyboard_text.set(String::new());
                                }
                            },
                                {keyboard_input}
                                Button { button_type: "submit", disabled: keyboard_submit_disabled, {tr("Send")} }
                                Button { css_class: "mobile-icon-button", variant: ButtonVariant::Ghost, title: "Close", aria_label: "Close", onclick: move |_| keyboard_open.set(false), X { class: "size-4" } }
                            }
                        }
                    }
                };
                keyboard
            }
            {
                #[cfg(target_os = "android")]
                let confirmation = rsx! {
                    if confirm_restart() {
                        AndroidModal { id: "android-restart-dialog", title: "Restart remote device", dismiss_on_backdrop: true, on_dismiss: move |_| confirm_restart.set(false),
                            div { class: "android-modal-content",
                                p { class: "text-muted-foreground", {tr("Are you sure you want to restart the remote device?")} }
                                div { class: "android-modal-footer",
                                    Button { variant: ButtonVariant::Outline, onclick: move |_| confirm_restart.set(false), {tr("Cancel")} }
                                    Button { onclick: move |_| {
                                        if let Some(active) = session.peek().as_ref() { active.restart_remote_device(); }
                                        confirm_restart.set(false);
                                    }, {tr("Restart remote device")} }
                                }
                            }
                        }
                    }
                    if confirm_disconnect() {
                        AndroidModal { id: "android-disconnect-dialog", title: "Disconnect", dismiss_on_backdrop: true, on_dismiss: move |_| confirm_disconnect.set(false),
                            div { class: "android-modal-content",
                                p { class: "text-muted-foreground", {tr("End this remote session?")} }
                                div { class: "android-modal-footer",
                                    Button { variant: ButtonVariant::Outline, onclick: move |_| confirm_disconnect.set(false), {tr("Cancel")} }
                                    Button { variant: ButtonVariant::Destructive, onclick: move |_| close_mobile_session(state), {tr("Disconnect")} }
                                }
                            }
                        }
                    }
                };
                #[cfg(not(target_os = "android"))]
                let confirmation = rsx! {};
                confirmation
            }
            if toolbar_visible() && android {
                nav { class: "android-remote-toolbar", aria_label: tr("Remote controls"),
                    Button { css_class: "mobile-icon-button android-toolbar-icon text-destructive hover:bg-destructive/10 hover:text-destructive", variant: ButtonVariant::Ghost, title: "Disconnect", aria_label: "Disconnect", onclick: move |_| {
                        #[cfg(target_os = "android")]
                        confirm_disconnect.set(true);
                        #[cfg(not(target_os = "android"))]
                        close_mobile_session(state);
                    }, X { class: "size-5" } }
                    div { class: "android-toolbar-scroll",
                    if peer_is_android && can_control {
                        Button { css_class: "android-remote-tool", variant: ButtonVariant::Ghost, title: "Back", aria_label: "Back",
                            onclick: move |_| if let Some(active) = session.read().as_ref() { send_mobile_back(active); },
                            ArrowLeft { class: "size-5" }
                            span { {tr("Back")} }
                        }
                        Button { css_class: "android-remote-tool", variant: ButtonVariant::Ghost, title: "Home", aria_label: "Home",
                            onclick: move |_| if let Some(active) = session.read().as_ref() { send_mobile_home(active); },
                            House { class: "size-5" }
                            span { {tr("Home")} }
                        }
                    }
                    if can_control {
                        Button { css_class: "android-remote-tool", variant: ButtonVariant::Ghost, title: "Keyboard", aria_label: "Keyboard",
                            onclick: move |_| keyboard_open.set(true),
                            Keyboard { class: "size-5" }
                            span { {tr("Keyboard")} }
                        }
                        if !peer_is_android {
                            Button { css_class: if touch_mode() { "android-remote-tool bg-accent text-accent-foreground" } else { "android-remote-tool" }, variant: ButtonVariant::Ghost, title: mode_label, aria_label: mode_label,
                                onclick: toggle_touch_mode,
                                if touch_mode() { Hand { class: "size-5" } } else { MousePointer2 { class: "size-5" } }
                                span { {tr(mode_label)} }
                            }
                        }
                    }
                    Button { css_class: "android-remote-tool", variant: ButtonVariant::Ghost, title: "Text chat", aria_label: "Text chat",
                        onclick: move |_| { actions_open.set(false); chat_open.set(true); },
                        MessageSquare { class: "size-5" }
                        span { {tr("Text chat")} }
                    }
                    Button { css_class: "android-remote-tool", variant: ButtonVariant::Ghost, title: "More actions", aria_label: "More actions",
                        onclick: move |_| actions_open.set(true),
                        Ellipsis { class: "size-5" }
                        span { {tr("More")} }
                    }
                    Button { css_class: "android-remote-tool", variant: ButtonVariant::Ghost, title: "Display options", aria_label: "Display options",
                        onclick: move |_| display_options_open.set(true),
                        MonitorCog { class: "size-5" }
                        span { {tr("Display options")} }
                    }
                    }
                    Button { css_class: "mobile-icon-button android-hide-toolbar", variant: ButtonVariant::Ghost, title: "Hide Toolbar", aria_label: "Hide Toolbar",
                        onclick: move |_| toolbar_visible.set(false),
                        ChevronDown { class: "size-5" }
                    }
                }
            } else if toolbar_visible() {
                nav { class: "mobile-toolbar flex shrink-0 items-center gap-1 border-t border-border bg-card", aria_label: tr("Remote controls"),
                    Button { css_class: "mobile-icon-button text-destructive hover:bg-destructive/10 hover:text-destructive", variant: ButtonVariant::Ghost, title: "Disconnect", aria_label: "Disconnect", onclick: move |_| {
                        #[cfg(target_os = "android")]
                        confirm_disconnect.set(true);
                        #[cfg(not(target_os = "android"))]
                        close_mobile_session(state);
                    }, X { class: "size-5" } }
                    div { class: "mobile-toolbar-scroll flex min-w-0 flex-1 items-center gap-1 overflow-x-auto",
                        Button { css_class: if chat_open() { "mobile-icon-button bg-accent" } else { "mobile-icon-button" }, variant: ButtonVariant::Ghost, title: "Text chat", aria_label: "Text chat", onclick: move |_| { actions_open.set(false); gesture_help.set(false); chat_open.set(!chat_open()); }, MessageSquare { class: "size-5" } }
                        if can_control {
                            Button { css_class: if keyboard_open() { "mobile-icon-button bg-accent" } else { "mobile-icon-button" }, variant: ButtonVariant::Ghost, title: "Keyboard", aria_label: "Keyboard", onclick: move |_| keyboard_open.set(!keyboard_open()), Keyboard { class: "size-5" } }
                        }
                        if peer_is_android && can_control {
                            Button {
                                css_class: "mobile-icon-button",
                                variant: ButtonVariant::Ghost,
                                title: "Back",
                                aria_label: "Back",
                                onclick: move |_| if let Some(active) = session.read().as_ref() { send_mobile_back(active); },
                                ArrowLeft { class: "size-5" }
                            }
                            Button {
                                css_class: "mobile-icon-button",
                                variant: ButtonVariant::Ghost,
                                title: "Home",
                                aria_label: "Home",
                                onclick: move |_| if let Some(active) = session.read().as_ref() { send_mobile_home(active); },
                                House { class: "size-5" }
                            }
                            Button {
                                css_class: "mobile-icon-button",
                                variant: ButtonVariant::Ghost,
                                title: "Apps",
                                aria_label: "Apps",
                                onclick: move |_| if let Some(active) = session.read().as_ref() { send_mobile_apps(active.clone()); },
                                Ellipsis { class: "size-5" }
                            }
                        }
                        if !peer_is_android && can_control {
                            Button {
                                css_class: if touch_mode() { "mobile-icon-button bg-accent" } else { "mobile-icon-button" },
                                variant: ButtonVariant::Ghost,
                                title: mode_label,
                                aria_label: mode_label,
                                onclick: toggle_touch_mode,
                                if touch_mode() { Hand { class: "size-5" } } else { MousePointer2 { class: "size-5" } }
                            }
                        }
                        Button { css_class: if gesture_help() { "mobile-icon-button bg-accent" } else { "mobile-icon-button" }, variant: ButtonVariant::Ghost, title: "Touch gestures", aria_label: "Touch gestures", onclick: move |_| { actions_open.set(false); gesture_help.set(!gesture_help()); }, CircleHelp { class: "size-5" } }
                        if display_count > 0 {
                            Button {
                                css_class: "mobile-display-button",
                                variant: ButtonVariant::Ghost,
                                title: "Switch display",
                                disabled: display_count < 2,
                                onclick: move |_| if let Some(active) = session.read().as_ref() {
                                    active.switch_display((current_display + 1).rem_euclid(display_count as i32));
                                },
                                Monitor { class: "size-5" }
                                span { class: "text-xs", "{current_display + 1}/{display_count}" }
                            }
                        }
                    }
                    Button { css_class: if actions_open() { "mobile-icon-button bg-accent" } else { "mobile-icon-button" }, variant: ButtonVariant::Ghost, title: "More actions", aria_label: "More actions", onclick: move |_| { gesture_help.set(false); actions_open.set(!actions_open()); }, Ellipsis { class: "size-5" } }
                    Button { css_class: "mobile-icon-button", variant: ButtonVariant::Ghost, title: "Hide Toolbar", aria_label: "Hide Toolbar", onclick: move |_| toolbar_visible.set(false), ChevronDown { class: "size-5" } }
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
#[component]
fn MobileSessionOption(
    label: String,
    checked: bool,
    #[props(default)] radio: bool,
    #[props(default)] disabled: bool,
    onclick: EventHandler<dioxus::prelude::MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: "android-session-option",
            r#type: "button",
            role: if radio { "menuitemradio" } else { "menuitemcheckbox" },
            aria_checked: checked,
            disabled,
            onclick,
            span { class: if radio { "flex size-5 shrink-0 items-center justify-center rounded-full border border-input" } else { "flex size-5 shrink-0 items-center justify-center rounded-sm border border-input" }, if checked { Check { class: "size-3.5" } } }
            span { class: "min-w-0 flex-1", {tr(&label)} }
        }
    }
}

#[component]
fn MobileRemoteOverlay(
    #[allow(unused_variables)] id: &'static str,
    #[props(into)] #[allow(unused_variables)] title: String,
    #[props(default)] #[allow(unused_variables)] content_class: &'static str,
    #[props(default)] #[allow(unused_variables)] legacy_aside: bool,
    #[props(default)] #[allow(unused_variables)] legacy_class: &'static str,
    #[allow(unused_variables)] on_dismiss: EventHandler<()>,
    children: Element,
) -> Element {
    #[cfg(target_os = "android")]
    return rsx! {
        AndroidModal { id, title, sheet: true, dismiss_on_backdrop: true, on_dismiss,
            if content_class.is_empty() {
                {children}
            } else {
                div { class: content_class, {children} }
            }
        }
    };
    #[cfg(not(target_os = "android"))]
    {
        if legacy_aside {
            rsx! { aside { class: legacy_class, {children} } }
        } else if legacy_class.is_empty() {
            children
        } else {
            rsx! { div { class: legacy_class, {children} } }
        }
    }
}

fn mobile_session_can_control(session: &Session<DioxusHandler>) -> bool {
    !session.is_view_camera()
        && !session.get_toggle_option("view-only".to_owned())
        && session
            .server_keyboard_enabled
            .read()
            .is_ok_and(|enabled| *enabled)
}

fn send_mobile_back(session: &Session<DioxusHandler>) {
    let button = if session.get_peer_version() >= hbb_common::get_version_number("1.3.8") {
        crate::common::input::MOUSE_BUTTON_BACK
    } else {
        crate::common::input::MOUSE_BUTTON_RIGHT
    };
    if button == crate::common::input::MOUSE_BUTTON_RIGHT {
        session.send_mouse(
            button << 3 | crate::common::input::MOUSE_TYPE_DOWN,
            0,
            0,
            false,
            false,
            false,
            false,
        );
    }
    session.send_mouse(
        button << 3 | crate::common::input::MOUSE_TYPE_UP,
        0,
        0,
        false,
        false,
        false,
        false,
    );
}

fn send_mobile_home(session: &Session<DioxusHandler>) {
    let button = crate::common::input::MOUSE_BUTTON_WHEEL << 3;
    session.send_mouse(
        button | crate::common::input::MOUSE_TYPE_DOWN,
        0,
        0,
        false,
        false,
        false,
        false,
    );
    session.send_mouse(
        button | crate::common::input::MOUSE_TYPE_UP,
        0,
        0,
        false,
        false,
        false,
        false,
    );
}

fn send_mobile_apps(session: Session<DioxusHandler>) {
    let button = crate::common::input::MOUSE_BUTTON_WHEEL << 3;
    session.send_mouse(
        button | crate::common::input::MOUSE_TYPE_DOWN,
        0,
        0,
        false,
        false,
        false,
        false,
    );
    spawn(async move {
        hbb_common::tokio::time::sleep(Duration::from_millis(500)).await;
        session.send_mouse(
            button | crate::common::input::MOUSE_TYPE_UP,
            0,
            0,
            false,
            false,
            false,
            false,
        );
    });
}

#[cfg(target_os = "android")]
fn send_mobile_control_key(session: Session<DioxusHandler>, key: ControlKey) {
    let mut event = KeyEvent::new();
    event.mode = KeyboardMode::Legacy.into();
    event.down = true;
    event.set_control_key(key);
    session.send_key_event(&event);
    spawn(async move {
        hbb_common::tokio::time::sleep(Duration::from_millis(100)).await;
        event.down = false;
        session.send_key_event(&event);
    });
}

fn touch_client_point(data: &TouchData) -> Option<(f64, f64)> {
    let touch = data
        .touches()
        .into_iter()
        .next()
        .or_else(|| data.touches_changed().into_iter().next())?;
    let point = touch.client_coordinates();
    Some((point.x, point.y))
}

fn touch_centroid(data: &TouchData) -> Option<(f64, f64)> {
    let touches = data.touches();
    if touches.len() < 2 {
        return None;
    }
    let (x, y) = touches.iter().fold((0.0, 0.0), |(x, y), touch| {
        let point = touch.client_coordinates();
        (x + point.x, y + point.y)
    });
    let count = touches.len() as f64;
    Some((x / count, y / count))
}

#[cfg(target_os = "android")]
fn send_trackpad_event(
    session: &Session<DioxusHandler>,
    modifiers: Modifiers,
    mask: i32,
    (x, y): (i32, i32),
) {
    session.send_mouse(
        mask,
        x,
        y,
        modifiers.alt(),
        modifiers.ctrl(),
        modifiers.shift(),
        modifiers.meta(),
    );
}

#[cfg(target_os = "android")]
fn send_trackpad_button(
    session: &Session<DioxusHandler>,
    modifiers: Modifiers,
    button: i32,
    event_type: i32,
    geometry: InputGeometry,
) {
    let point = session
        .ui_handler
        .mobile_cursor_position()
        .unwrap_or_else(|| geometry.center_point());
    if event_type == MOUSE_TYPE_DOWN {
        send_positioned_mouse_down(session, modifiers, button, point);
    } else {
        send_trackpad_event(session, modifiers, button << 3 | event_type, point);
    }
}

#[cfg(target_os = "android")]
fn send_trackpad_click(
    session: &Session<DioxusHandler>,
    modifiers: Modifiers,
    button: i32,
    geometry: InputGeometry,
) {
    send_trackpad_button(session, modifiers, button, MOUSE_TYPE_DOWN, geometry);
    send_trackpad_button(session, modifiers, button, MOUSE_TYPE_UP, geometry);
}

fn release_mobile_drag(
    gesture: MobileTouchGesture,
    data: &TouchData,
    session: &Session<DioxusHandler>,
    geometry: InputGeometry,
) {
    match gesture {
        MobileTouchGesture::MouseMove | MobileTouchGesture::AndroidHold => {
            send_touch_mouse_event(data, 1, 2, session, geometry);
        }
        #[cfg(target_os = "android")]
        MobileTouchGesture::TrackpadDrag => {
            send_trackpad_button(session, data.modifiers(), MOUSE_BUTTON_LEFT, MOUSE_TYPE_UP, geometry);
        }
        _ => {}
    }
}

#[component]
fn MobileRemoteSurface(touch_mode: bool, peer_is_android: bool, show_quality_monitor: bool) -> Element {
    let state = use_context::<super::super::state::AppState>();
    let session = state.session;
    let ui_state = state.ui_state;
    let (geometry, frame_data_uri) = {
        let status = ui_state.read();
        (
            InputGeometry::from_state(&status),
            status.frame_data_uri.clone(),
        )
    };
    #[cfg(target_os = "android")]
    let quality_monitor = {
        let status = ui_state.read();
        if show_quality_monitor {
            let quality = &status.quality;
            let fps = quality
                .fps
                .get(&(status.current_display.max(0) as usize))
                .map(i32::to_string)
                .unwrap_or_else(|| "—".to_owned());
            let speed = if quality.speed.is_empty() {
                "—"
            } else {
                &quality.speed
            };
            let codec = if quality.codec.is_empty() {
                "—"
            } else {
                &quality.codec
            };
            let chroma = if quality.chroma.is_empty() {
                "—"
            } else {
                &quality.chroma
            };
            let delay = quality
                .delay
                .map_or_else(|| "—".to_owned(), |value| format!("{value} ms"));
            let bitrate = quality
                .bitrate
                .map_or_else(|| "—".to_owned(), |value| format!("{value} kb/s"));
            rsx! {
                aside { class: "pointer-events-none absolute right-3 top-3 z-10 max-w-[calc(100%-24px)] rounded-xl border border-border/70 bg-card/90 px-3 py-2 text-xs leading-5 text-foreground shadow-md [overflow-wrap:anywhere]", aria_label: tr("Quality monitor"), role: "status",
                    if !quality.connection.is_empty() {
                        p { class: "font-semibold", "{quality.connection}" }
                    }
                    p { "{status.width} × {status.height} · {fps} FPS" }
                    p { "{codec} · {chroma}" }
                    p { "{tr(\"Speed\")}: {speed} · {tr(\"Delay\")}: {delay}" }
                    p { "{tr(\"Target bitrate\")}: {bitrate}" }
                }
            }
        } else {
            rsx! {}
        }
    };
    #[cfg(not(target_os = "android"))]
    let quality_monitor = rsx! {};
    const LONG_PRESS: Duration = Duration::from_millis(500);
    let gesture = use_hook(|| Rc::new(Cell::new(MobileTouchGesture::Idle)));
    let scroll_center = use_hook(|| Rc::new(Cell::new(None::<(f64, f64)>)));
    let touch_start = use_hook(|| Rc::new(Cell::new(None::<(f64, f64)>)));
    let gesture_started = use_hook(|| Rc::new(Cell::new(None::<Instant>)));
    let touch_start_gesture = gesture.clone();
    let touch_move_gesture = gesture.clone();
    let touch_end_gesture = gesture.clone();
    let touch_cancel_gesture = gesture.clone();
    let touch_start_scroll = scroll_center.clone();
    let touch_move_scroll = scroll_center.clone();
    let touch_end_scroll = scroll_center.clone();
    let touch_cancel_scroll = scroll_center.clone();
    let touch_start_origin = touch_start.clone();
    let touch_move_origin = touch_start.clone();
    let touch_end_origin = touch_start.clone();
    let touch_cancel_origin = touch_start.clone();
    let touch_start_time = gesture_started.clone();
    #[cfg(target_os = "android")]
    let touch_move_time = gesture_started.clone();
    let touch_end_time = gesture_started.clone();
    let touch_cancel_time = gesture_started.clone();
    let trackpad = cfg!(target_os = "android") && !touch_mode && !peer_is_android;

    if frame_data_uri.is_empty() {
        return rsx! {
            div { class: "flex h-full flex-col items-center justify-center gap-2 text-sm text-muted-foreground",
                span { class: "h-5 w-5 animate-spin rounded-full border-2 border-primary border-t-transparent" }
                span { {tr("Connected, waiting for image...")} }
            }
        };
    }

    rsx! {
        div {
            class: "relative h-full w-full overflow-hidden touch-none select-none",
            tabindex: "0",
            onmounted: move |event| async move {
                #[cfg(target_os = "android")]
                if !peer_is_android {
                    if let Some(active) = session.peek().as_ref() {
                        super::super::session::request_mobile_cursor(active);
                    }
                }
                if let Ok(rect) = event.get_client_rect().await {
                    update_ui_state(ui_state, |state| {
                        state.viewport_left = rect.origin.x;
                        state.viewport_top = rect.origin.y;
                        state.viewport_width = rect.width();
                        state.viewport_height = rect.height();
                    });
                }
            },
            onresize: move |event| {
                if let Ok(size) = event.get_border_box_size() {
                    update_ui_state(ui_state, |state| {
                        state.viewport_width = size.width;
                        state.viewport_height = size.height;
                    });
                }
            },
            onmousedown: move |event| if let Some(active) = session.read().as_ref() { if mobile_session_can_control(active) { send_mouse_event(&event.data, 1, active, geometry); } },
            onmouseup: move |event| if let Some(active) = session.read().as_ref() { send_mouse_event(&event.data, 2, active, geometry); },
            onmousemove: move |event| if let Some(active) = session.read().as_ref() { if mobile_session_can_control(active) { send_mouse_event(&event.data, 0, active, geometry); } },
            onwheel: move |event| {
                event.prevent_default();
                if let Some(active) = session.read().as_ref() { if mobile_session_can_control(active) { send_wheel_event(&event.data, active); } }
            },
            onkeydown: move |event| {
                event.prevent_default();
                if let Some(active) = session.read().as_ref() { if mobile_session_can_control(active) { send_keyboard_event(&event.data, true, active); } }
            },
            onkeyup: move |event| {
                event.prevent_default();
                if let Some(active) = session.read().as_ref() { send_keyboard_event(&event.data, false, active); }
            },
            oncontextmenu: move |event| {
                event.prevent_default();
                #[cfg(not(target_os = "android"))]
                if let Some(active) = session.read().as_ref() {
                    if mobile_session_can_control(active) {
                        send_mouse_event(&event.data, 1, active, geometry);
                        send_mouse_event(&event.data, 2, active, geometry);
                    }
                }
            },
            ontouchstart: move |event| {
                event.prevent_default();
                let data = &event.data;
                if data.touches().len() > 1 {
                    let previous = touch_start_gesture.get();
                    if let Some(active) = session.peek().as_ref() {
                        release_mobile_drag(previous, data, active, geometry);
                    }
                    if data.touches().len() == 2
                        && matches!(previous, MobileTouchGesture::Idle | MobileTouchGesture::MouseTap)
                    {
                        touch_start_gesture.set(MobileTouchGesture::TwoFingerTap);
                        touch_start_time.set(Some(Instant::now()));
                    } else {
                        touch_start_gesture.set(MobileTouchGesture::Scroll);
                    }
                    touch_start_scroll.set(touch_centroid(data));
                    touch_start_origin.set(touch_centroid(data));
                    return;
                }
                if touch_start_gesture.get() != MobileTouchGesture::Idle { return; }
                if let Some(active) = session.read().as_ref() {
                    if !mobile_session_can_control(active) { return; }
                    if peer_is_android {
                        touch_start_gesture.set(MobileTouchGesture::AndroidHold);
                        send_touch_mouse_event(data, 1, 1, active, geometry);
                    } else {
                        touch_start_gesture.set(MobileTouchGesture::MouseTap);
                        touch_start_origin.set(touch_client_point(data));
                        touch_start_time.set(Some(Instant::now()));
                    }
                }
            },
            ontouchmove: move |event| {
                event.prevent_default();
                let data = &event.data;
                if data.touches().len() > 1 {
                    let current = touch_centroid(data);
                    if touch_move_gesture.get() == MobileTouchGesture::TwoFingerTap {
                        let moved = touch_move_origin.get().zip(current).is_some_and(|(start, end)| {
                            (end.0 - start.0).abs().max((end.1 - start.1).abs()) > 12.0
                        });
                        if moved {
                            touch_move_gesture.set(MobileTouchGesture::Scroll);
                            touch_move_scroll.set(current);
                        }
                        return;
                    }
                    if touch_move_gesture.get() != MobileTouchGesture::Scroll {
                        if let Some(active) = session.peek().as_ref() {
                            release_mobile_drag(touch_move_gesture.get(), data, active, geometry);
                        }
                        touch_move_gesture.set(if data.touches().len() == 2 {
                            MobileTouchGesture::TwoFingerTap
                        } else {
                            MobileTouchGesture::Scroll
                        });
                        touch_move_origin.set(current);
                        touch_move_scroll.set(current);
                        return;
                    }
                    let Some(current) = touch_centroid(data) else { return; };
                    if let Some(previous) = touch_move_scroll.replace(Some(current)) {
                        let delta_x = (current.0 - previous.0).round() as i32;
                        let delta_y = (current.1 - previous.1).round() as i32;
                        if delta_x != 0 || delta_y != 0 {
                            if let Some(active) = session.read().as_ref() {
                                if mobile_session_can_control(active) { active.send_mouse(3, delta_x, delta_y, false, false, false, false); }
                            }
                        }
                    }
                    return;
                }
                match touch_move_gesture.get() {
                    #[cfg(target_os = "android")]
                    MobileTouchGesture::MouseTap
                    | MobileTouchGesture::TrackpadMove
                    | MobileTouchGesture::TrackpadDrag if trackpad => {
                        let Some((previous, current)) = touch_move_origin.get().zip(touch_client_point(data)) else { return; };
                        let current_session = session.peek();
                        let Some(active) = current_session.as_ref() else { return; };
                        if !mobile_session_can_control(active) { return; }
                        let modifiers = data.modifiers();
                        if touch_move_gesture.get() == MobileTouchGesture::MouseTap {
                            if (current.0 - previous.0).abs().max((current.1 - previous.1).abs()) < 4.0 { return; }
                            if touch_move_time.get().is_some_and(|started| started.elapsed() >= LONG_PRESS) {
                                send_trackpad_button(active, modifiers, MOUSE_BUTTON_LEFT, MOUSE_TYPE_DOWN, geometry);
                                touch_move_gesture.set(MobileTouchGesture::TrackpadDrag);
                            } else {
                                touch_move_gesture.set(MobileTouchGesture::TrackpadMove);
                            }
                        }
                        touch_move_origin.set(Some(current));
                        if let Some((x, y)) = geometry.trackpad_motion(active.ui_handler.mobile_cursor_position(), previous, current) {
                            active.ui_handler.update_mobile_cursor(x, y);
                            let mask = if touch_move_gesture.get() == MobileTouchGesture::TrackpadDrag {
                                MOUSE_BUTTON_LEFT << 3 | MOUSE_TYPE_MOVE
                            } else {
                                MOUSE_TYPE_MOVE
                            };
                            send_trackpad_event(active, modifiers, mask, (x, y));
                        }
                    },
                    #[cfg(target_os = "android")]
                    MobileTouchGesture::TrackpadMove | MobileTouchGesture::TrackpadDrag => {}
                    MobileTouchGesture::AndroidHold => {
                        if let Some(active) = session.read().as_ref() {
                            if mobile_session_can_control(active) {
                                send_touch_mouse_event(data, 1, 0, active, geometry);
                            }
                        }
                    }
                    MobileTouchGesture::MouseTap | MobileTouchGesture::MouseMove => {
                        let current = touch_client_point(data);
                        let moved = touch_move_origin.get().zip(current).is_some_and(|(start, end)| {
                            (end.0 - start.0).abs().max((end.1 - start.1).abs()) > 12.0
                        });
                        let start_drag = moved && touch_move_gesture.get() == MobileTouchGesture::MouseTap;
                        if start_drag { touch_move_gesture.set(MobileTouchGesture::MouseMove); }
                        if touch_move_gesture.get() == MobileTouchGesture::MouseMove {
                            if let Some(active) = session.read().as_ref() {
                                if mobile_session_can_control(active) {
                                    if start_drag {
                                        #[cfg(target_os = "android")]
                                        if let Some((x, y)) = touch_move_origin.get() {
                                            let point = geometry.client_point(x, y);
                                            send_positioned_mouse_down(active, data.modifiers(), MOUSE_BUTTON_LEFT, point);
                                        }
                                        #[cfg(not(target_os = "android"))]
                                        send_touch_mouse_event(data, 1, 1, active, geometry);
                                    }
                                    send_touch_mouse_event(data, 1, 0, active, geometry);
                                }
                            }
                        }
                    }
                    MobileTouchGesture::TwoFingerTap => {
                        let current = touch_centroid(data);
                        let moved = touch_move_origin.get().zip(current).is_some_and(|(start, end)| {
                            (end.0 - start.0).abs().max((end.1 - start.1).abs()) > 12.0
                        });
                        if moved {
                            touch_move_gesture.set(MobileTouchGesture::Scroll);
                            touch_move_scroll.set(current);
                        }
                    }
                    MobileTouchGesture::Idle | MobileTouchGesture::Scroll => {}
                }
            },
            ontouchend: move |event| {
                event.prevent_default();
                let data = &event.data;
                if data.touches().is_empty() {
                    match touch_end_gesture.get() {
                        MobileTouchGesture::MouseTap => if let Some(active) = session.read().as_ref() {
                            if mobile_session_can_control(active) {
                                let held = touch_end_time.get().is_some_and(|started| started.elapsed() >= LONG_PRESS);
                                let button = if held { 2 } else { 1 };
                                if trackpad {
                                    #[cfg(target_os = "android")]
                                    send_trackpad_click(active, data.modifiers(), button, geometry);
                                } else {
                                    send_touch_mouse_event(data, 0, 0, active, geometry);
                                    send_touch_mouse_event(data, button, 1, active, geometry);
                                    send_touch_mouse_event(data, button, 2, active, geometry);
                                }
                            }
                        },
                        MobileTouchGesture::TwoFingerTap if !touch_mode && !peer_is_android => if let Some(active) = session.read().as_ref() {
                            if mobile_session_can_control(active) {
                                if trackpad {
                                    #[cfg(target_os = "android")]
                                    send_trackpad_click(active, data.modifiers(), MOUSE_BUTTON_RIGHT, geometry);
                                } else {
                                    send_touch_mouse_event(data, 0, 0, active, geometry);
                                    send_touch_mouse_event(data, 2, 1, active, geometry);
                                    send_touch_mouse_event(data, 2, 2, active, geometry);
                                }
                            }
                        },
                        gesture => if let Some(active) = session.peek().as_ref() {
                            release_mobile_drag(gesture, data, active, geometry);
                        },
                    }
                    touch_end_gesture.set(MobileTouchGesture::Idle);
                    touch_end_scroll.set(None);
                    touch_end_origin.set(None);
                    touch_end_time.set(None);
                } else if touch_end_gesture.get() == MobileTouchGesture::Scroll {
                    // A remaining finger cannot continue a two-finger scroll. Reset the
                    // centroid so a later touch starts a fresh gesture.
                    touch_end_scroll.set(None);
                    touch_end_origin.set(None);
                }
            },
            ontouchcancel: move |event| {
                event.prevent_default();
                if let Some(active) = session.read().as_ref() {
                    release_mobile_drag(touch_cancel_gesture.get(), &event.data, active, geometry);
                }
                touch_cancel_gesture.set(MobileTouchGesture::Idle);
                touch_cancel_scroll.set(None);
                touch_cancel_origin.set(None);
                touch_cancel_time.set(None);
            },
            img {
                class: "pointer-events-none absolute inset-0 block h-full w-full object-contain",
                src: "{frame_data_uri}",
                alt: "Remote desktop",
            }
            {quality_monitor}
            {mobile_cursor_overlay(geometry, ui_state, session)}
        }
    }
}

fn mobile_cursor_overlay(
    _geometry: InputGeometry,
    _ui_state: SyncSignal<DioxusUiState>,
    _session: Signal<Option<Session<DioxusHandler>>>,
) -> Element {
    #[cfg(target_os = "android")]
    if let Some(active) = _session.read().as_ref() {
        let status = _ui_state.read();
        let display = status.displays.get(status.current_display.max(0) as usize);
        return active.ui_handler.mobile_cursor(_geometry, display);
    }
    rsx! {}
}

fn close_mobile_session(mut state: super::super::state::AppState) {
    if let Some(active) = state.session.peek().as_ref() {
        active.close();
    }
    set_current_session(None);
    state.session.set(None);
    #[cfg(target_os = "android")]
    {
        state.password.set(String::new());
        state.two_factor_code.set(String::new());
        update_ui_state(state.ui_state, |ui| *ui = DioxusUiState::default());
    }
    #[cfg(not(target_os = "android"))]
    update_ui_state(state.ui_state, |ui| {
        ui.connected = false;
        ui.status = "Disconnected".to_owned();
        ui.message.clear();
        ui.chat = Arc::new(Vec::new());
        ui.frame_data_uri = Arc::from("");
    });
}
