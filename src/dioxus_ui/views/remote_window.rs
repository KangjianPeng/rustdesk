use super::super::prelude::*;

mod dialog;
pub(in crate::dioxus_ui) mod docking;
mod menus;
mod panels;
mod resolutions;
mod toolbar;

use toolbar::RemoteToolbar;

#[component]
pub(super) fn RemoteWindow() -> Element {
    let state = use_context::<super::super::state::AppState>();
    let session = state.session;
    let connected = state.ui_state.read().connected;
    let fullscreen = use_signal(|| false);
    let custom_scale = use_signal(|| {
        PeerConfig::load(&normalize_remote_id(&(state.peer_id)()))
            .ui_flutter
            .get("custom_scale_percent")
            .and_then(|value| value.parse::<u16>().ok())
            .unwrap_or(100)
            .clamp(5, 1000)
    });
    let view_style =
        use_signal(|| PeerConfig::load(&normalize_remote_id(&(state.peer_id)())).view_style);
    use_drop(move || {
        if let Some(active) = session.peek().as_ref() {
            active.close();
        }
        set_current_session(None);
    });

    rsx! {
        document::Title { "{state.peer_id} - RustDesk" }
        div { class: "desktop-surface flex min-h-0 flex-1 flex-col overflow-hidden bg-[#090a0b]",
            if !fullscreen() {
                header { class: "app-titlebar remote-titlebar",
                    div { class: "app-title-tabs",
                        div { class: "app-title-tab-group",
                            div { class: "app-title-tab", aria_current: "page", onmousedown: move |_| dioxus::desktop::window().drag(),
                                Monitor {}
                                span { "{state.peer_id}" }
                            }
                            button { class: "app-title-tab-close", r#type: "button", title: tr("Close session"), aria_label: tr("Close session"),
                                onclick: move |_| close_remote(session), X {}
                            }
                        }
                    }
                    div { class: "app-titlebar-space", onmousedown: move |_| dioxus::desktop::window().drag() }
                    div { class: "app-window-controls",
                        button { class: "app-window-button", r#type: "button", title: tr("Minimize"), aria_label: tr("Minimize"),
                            onclick: move |_| dioxus::desktop::window().set_minimized(true), Minus {}
                        }
                        button { class: "app-window-button", r#type: "button", title: tr("Maximize"), aria_label: tr("Maximize"),
                            onclick: move |_| dioxus::desktop::window().toggle_maximized(), Square {}
                        }
                        button { class: "app-window-button app-window-close", r#type: "button", title: tr("Close"), aria_label: tr("Close"),
                            onclick: move |_| close_remote(session), X {}
                        }
                    }
                }
            }
            if connected {
                ConnectedDesktop { fullscreen, view_style, custom_scale }
            } else {
                main { class: "session-prompt flex min-h-0 flex-1 overflow-y-auto overscroll-contain p-4",
                    dialog::SessionDialog {}
                }
            }
        }
    }
}

#[component]
fn ConnectedDesktop(
    fullscreen: Signal<bool>,
    view_style: Signal<String>,
    custom_scale: Signal<u16>,
) -> Element {
    let session = use_context::<super::super::state::AppState>().session;
    let dock = use_signal_sync(|| docking::ToolbarDock::load(session.peek().as_ref()));
    rsx! {
        main { id: "remote-toolbar-area", class: "relative grid min-h-0 flex-1 overflow-hidden {dock().edge.anchor_class()}",
            style: "--dock-before: {dock().fraction}fr; --dock-after: {1.0 - dock().fraction}fr",
            super::peer_browser::RemoteDesktop { standalone: true, view_style: view_style(), custom_scale: custom_scale() }
            RemoteToolbar { fullscreen, view_style, custom_scale, dock }
        }
    }
}

fn close_remote(session: Signal<Option<Session<DioxusHandler>>>) {
    if let Some(active) = session.peek().as_ref() {
        active.close();
    }
    dioxus::desktop::window().close();
}
