use super::super::prelude::*;

mod cards;
mod remote;

use cards::PeerCard;
pub(super) use remote::RemoteDesktop;

const PEER_TABS: [(&str, &str, UiIconName, &str); 5] = [
    (
        "recent",
        "Recent sessions",
        UiIconName::History,
        "No recent connections",
    ),
    (
        "favorites",
        "Favorites",
        UiIconName::Star,
        "No favorite peers",
    ),
    (
        "discovered",
        "Discovered",
        UiIconName::Radar,
        "No discovered peers",
    ),
    (
        "address-book",
        "Address book",
        UiIconName::BookUser,
        "No address book peers",
    ),
    ("groups", "Groups", UiIconName::Users, "No groups"),
];

pub(super) fn peer_matcher(query: &str) -> impl Fn(&PeerCardData) -> bool {
    let query = normalize_remote_id(query.trim()).to_ascii_lowercase();
    move |peer| {
        [&peer.id, &peer.alias, &peer.username, &peer.hostname]
            .into_iter()
            .any(|value| {
                normalize_remote_id(value)
                    .to_ascii_lowercase()
                    .contains(&query)
            })
    }
}

fn filter_peers(peers: &mut Vec<PeerCardData>, search_open: bool, query: &str) {
    if search_open && !query.trim().is_empty() {
        peers.retain(peer_matcher(query));
    }
}

#[component]
pub(super) fn PeerBrowser(peer_menu: Signal<String>) -> Element {
    let state = use_context::<super::super::state::AppState>();
    let mut peer_tab = state.peer_tab;
    let mut peer_search = state.peer_search;
    let mut peer_search_text = state.peer_search_text;
    let mut peer_view_mode = state.peer_view_mode;
    let mut peer_sort = state.peer_sort;
    let mut peer_refresh = state.peer_refresh;
    let ui_state = state.ui_state;
    if ui_state.read().connected {
        return rsx! { RemoteDesktop {} };
    }
    let mut displayed_peers = (state.peer_cards)();
    let has_peers = !displayed_peers.is_empty();
    filter_peers(
        &mut displayed_peers,
        peer_search(),
        &peer_search_text.read(),
    );
    let tab = peer_tab.read();
    let (_, _, _, empty_label) = PEER_TABS
        .into_iter()
        .find(|(id, ..)| *id == *tab)
        .unwrap_or(PEER_TABS[0]);
    sort_peer_cards(&mut displayed_peers, &tab, &peer_sort.read());

    rsx! {
        div { class: "flex min-w-0 flex-col gap-3",
            div { class: "home-peer-toolbar flex flex-wrap items-center gap-1",
                for (id, label, icon, _) in PEER_TABS {
                    button {
                        key: "{id}",
                        class: "home-peer-tab",
                        r#type: "button",
                        title: tr(label),
                        aria_label: tr(label),
                        aria_pressed: *tab == id,
                        onclick: move |_| peer_tab.set(id.to_owned()),
                        UiIcon { icon }
                        span { {tr(label)} }
                    }
                }
                Button {
                    css_class: "ml-auto h-8 w-8 shrink-0",
                    title: if peer_search() { "Close search" } else { "Search" },
                    aria_label: if peer_search() { "Close search" } else { "Search" },
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    onclick: move |_| peer_search.set(!peer_search()),
                    if peer_search() { X { class: "size-4" } } else { Search { class: "size-4" } }
                }
                Button {
                    title: "Refresh",
                    aria_label: "Refresh",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    onclick: move |_| peer_refresh.set(peer_refresh() + 1),
                    RefreshCw { class: "size-4" }
                }
                Button {
                    title: "Change view",
                    aria_label: "Change view",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    onclick: move |_| {
                        let (mode, option) = match peer_view_mode.read().as_str() {
                            "grid" => ("tile", "1"),
                            "tile" => ("list", "2"),
                            _ => ("grid", "0"),
                        };
                        peer_view_mode.set(mode.to_owned());
                        crate::ui_interface::set_local_ui_option(
                            OPTION_UI_PEER_CARD_TYPE.to_owned(),
                            option.to_owned(),
                        );
                    },
                    match peer_view_mode.read().as_str() {
                        "grid" => rsx! { LayoutGrid { class: "size-4" } },
                        "tile" => rsx! { Rows3 { class: "size-4" } },
                        _ => rsx! { List { class: "size-4" } },
                    }
                }
                if *tab != "recent" {
                    Select {
                        css_class: "ml-1 w-36 shrink-0",
                        default_value: Some(peer_sort()),
                        on_change: move |value: Option<String>| {
                            if let Some(value) = value {
                                let value = normalize_peer_sort(&value).to_owned();
                                peer_sort.set(value.clone());
                                crate::ui_interface::set_local_ui_option(OPTION_UI_PEER_SORTING.to_owned(), value);
                            }
                        },
                        SelectTrigger {
                            span { class: "truncate", {tr(&peer_sort())} }
                        }
                        SelectContent {
                            SelectGroup {
                                for value in [PEER_SORT_REMOTE_ID, PEER_SORT_REMOTE_HOST, PEER_SORT_USERNAME, PEER_SORT_STATUS] {
                                    SelectOption { key: "{value}", value: Some(value.to_owned()), {tr(value)} }
                                }
                            }
                        }
                    }
                }
            }
            if peer_search() {
                Input {
                    r#type: InputType::Search,
                    placeholder: "Search",
                    value: peer_search_text(),
                    oninput: move |event: FormEvent| peer_search_text.set(event.value()),
                }
            }
            div {
                if displayed_peers.is_empty() {
                    div { class: "home-peers-empty flex flex-col items-center gap-3 text-center text-sm text-muted-foreground", role: "status",
                        div { class: "grid h-11 w-11 place-items-center rounded-xl bg-info-light text-info-dark", aria_hidden: "true",
                            if has_peers { Search { class: "size-5" } } else { Monitor { class: "size-5" } }
                        }
                        p { {tr(if has_peers { "No matching devices" } else { empty_label })} }
                    }
                } else {
                    div {
                        role: "list",
                        class: match peer_view_mode.read().as_str() {
                            "grid" | "tile" => "home-peer-grid",
                            _ => "grid grid-cols-1 gap-2",
                        },
                        for peer in displayed_peers {
                            {
                                let selected = *state.selected_peer.read() == peer.id;
                                rsx! { PeerCard { peer, selected, peer_menu } }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_accepts_an_id_copied_from_the_connection_field() {
        let mut peers = vec![PeerCardData {
            id: "123456789".to_owned(),
            ..Default::default()
        }];
        filter_peers(&mut peers, true, "123 456 789");
        assert_eq!(peers.len(), 1);
    }

    #[test]
    fn closing_search_shows_devices_excluded_by_the_query() {
        let peer = PeerCardData {
            alias: "Studio".to_owned(),
            ..Default::default()
        };
        let mut results = vec![peer.clone()];
        filter_peers(&mut results, true, "office");
        assert!(results.is_empty());
        let mut results = vec![peer.clone()];
        filter_peers(&mut results, false, "office");
        assert_eq!(results, [peer]);
    }
}
