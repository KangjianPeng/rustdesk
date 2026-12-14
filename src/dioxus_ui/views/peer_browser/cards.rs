use super::super::super::prelude::*;

#[component]
pub(super) fn PeerCard(
    peer: ReadSignal<PeerCardData>,
    selected: bool,
    mut peer_menu: Signal<String>,
) -> Element {
    let state = use_context::<super::super::super::state::AppState>();
    let mut selected_peer = state.selected_peer;
    let mut peer_refresh = state.peer_refresh;
    let data = peer.read();
    let menu_open = *peer_menu.read() == data.id;
    let display_name = peer_display_name(&data);
    let subtitle = peer_subtitle(&data);
    let mut connect = move || {
        peer_menu.set(String::new());
        start_session(
            state.session,
            peer.read().id.clone(),
            String::new(),
            Vec::new(),
            state.ui_state,
        );
    };
    rsx! {
        div {
            role: "listitem",
            class: "home-peer-card",
            "data-selected": selected,
            "data-view": "{state.peer_view_mode}",
            onkeydown: move |event| {
                if event.key() == Key::Escape { peer_menu.set(String::new()); }
            },
            button {
                class: "home-peer-main",
                r#type: "button",
                title: if data.alias.is_empty() { data.id.clone() } else { format!("{} · {}", data.alias, data.id) },
                aria_pressed: selected,
                onclick: move |_| selected_peer.set(peer.read().id.clone()),
                ondoubleclick: move |_| connect(),
                onkeydown: move |event| {
                    if event.key() == Key::Enter {
                        event.prevent_default();
                        if !event.data.is_auto_repeating() { connect(); }
                    }
                },
                span { class: "home-peer-icon",
                    img { src: peer_platform_asset(&data.platform), alt: "{data.platform}" }
                    span { class: "home-peer-dot", "data-online": data.online }
                }
                span { class: "min-w-0 max-w-full",
                    span { class: "flex items-center gap-1.5 text-sm font-semibold",
                        span { class: "truncate", "{display_name}" }
                        if data.favorite { Star { class: "size-3.5 shrink-0 fill-current text-warning" } }
                    }
                    if !subtitle.is_empty() {
                        span { class: "mt-0.5 block truncate text-xs text-muted-foreground", title: "{subtitle}", "{subtitle}" }
                    }
                }
            }
            button {
                class: "home-peer-more",
                r#type: "button",
                title: tr("More"),
                aria_label: format!("{}: {}", tr("More actions"), data.id),
                aria_expanded: menu_open,
                onmousedown: move |event| event.stop_propagation(),
                onclick: move |_| peer_menu.set(if menu_open { String::new() } else { peer.read().id.clone() }),
                icons::EllipsisVertical { class: "size-4" }
            }
            if menu_open {
                div {
                    class: "home-peer-menu",
                    role: "group",
                    aria_label: tr("More actions"),
                    onmousedown: move |event| event.stop_propagation(),
                    button { r#type: "button", onclick: move |_| connect(),
                        ArrowRight { class: "size-4" }
                        {tr("Connect")}
                    }
                    button { r#type: "button", onclick: move |_| {
                            copy_text_to_clipboard(peer.read().id.clone());
                            peer_menu.set(String::new());
                        },
                        Copy { class: "size-4" }
                        {tr("Copy ID")}
                    }
                    button { r#type: "button", onclick: move |_| {
                            let peer = peer.read();
                            let mut favorites = crate::ui_interface::get_fav();
                            if peer.favorite {
                                favorites.retain(|id| id != &peer.id);
                            } else if !favorites.contains(&peer.id) {
                                favorites.push(peer.id.clone());
                            }
                            crate::ui_interface::store_fav(favorites);
                            peer_menu.set(String::new());
                            peer_refresh.set(peer_refresh() + 1);
                        },
                        if data.favorite {
                            StarOff { class: "size-4" }
                            {tr("Remove from Favorites")}
                        } else {
                            Star { class: "size-4" }
                            {tr("Add to Favorites")}
                        }
                    }
                }
            }
        }
    }
}
