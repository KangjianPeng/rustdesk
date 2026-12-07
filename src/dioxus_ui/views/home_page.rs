use super::super::prelude::*;
use super::{connection_panel::ConnectionPanel, peer_browser::PeerBrowser, sidebar::Sidebar};

#[component]
pub(super) fn HomePage() -> Element {
    let state = use_context::<super::super::state::AppState>();
    let connected = state.ui_state.read().connected;
    let mut suggestions_open = use_signal(|| false);
    let mut peer_menu = use_signal(String::new);
    let content = rsx! {
        div { class: "flex min-h-0 min-w-0 flex-1",
            onmousedown: move |_| {
                suggestions_open.set(false);
                peer_menu.set(String::new());
            },
            Sidebar {}
            if !state.incoming_only {
                if connected {
                    div { class: "min-h-0 min-w-0 flex-1 overflow-hidden bg-[#090a0b]",
                        PeerBrowser { peer_menu }
                    }
                } else {
                    div { class: "home-workspace flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden",
                        div { class: "min-h-0 flex-1 overflow-y-auto",
                            div { class: "home-content",
                                ConnectionPanel { suggestions_open }
                                PeerBrowser { peer_menu }
                            }
                        }
                        if !state.outgoing_only && !cfg!(target_os = "linux") {
                            div { class: "home-status shrink-0",
                                ServiceStatus { status: (state.service_status)() }
                            }
                        }
                    }
                }
            }
        }
    };
    #[cfg(target_os = "linux")]
    return rsx! {
        div { class: "flex min-h-0 min-w-0 flex-1 flex-col",
            {content}
            if !state.outgoing_only && (!connected || state.incoming_only) {
                div { class: "home-status shrink-0",
                    super::service_footer::LinuxServiceFooter { status: (state.service_status)() }
                }
            }
        }
    };
    #[cfg(not(target_os = "linux"))]
    content
}
