use super::super::prelude::*;

mod tcp_tunnel;

const CONNECTION_ERROR: &str = "Connection error";

#[component]
pub(super) fn ConnectionPanel(mut suggestions_open: Signal<bool>) -> Element {
    let state = use_context::<super::super::state::AppState>();
    let status = state.ui_state.read().clone();
    let failed = status.status == CONNECTION_ERROR;
    let mut peer_id = state.peer_id;
    let mut password = state.password;
    let mut two_factor_code = state.two_factor_code;
    let mut session = state.session;
    let mut connection_mode = state.connection_mode;
    let mut connection_menu_open = state.connection_menu_open;
    let ui_state = state.ui_state;
    let mut tunnel_setup_open = use_signal(|| false);
    let active_tunnel = session
        .read()
        .as_ref()
        .is_some_and(|active| active.is_port_forward() && !active.is_rdp());
    let connect = EventHandler::new(move |()| {
        if connection_mode() == tcp_tunnel::MODE {
            if !peer_id().trim().is_empty() && session.peek().is_none() {
                suggestions_open.set(false);
                connection_menu_open.set(false);
                tunnel_setup_open.set(true);
            }
        } else {
            start_session(
                session,
                peer_id(),
                password(),
                connection_args(&connection_mode()),
                ui_state,
            );
        }
    });
    let peer_query = peer_id().trim().to_ascii_lowercase();
    let peer_id_filter = normalize_remote_id(&peer_query).to_ascii_lowercase();
    let matching_peers: Vec<PeerCardData> = (state.peer_cards)()
        .into_iter()
        .filter(|peer| {
            !peer_id_filter.is_empty()
                && [
                    peer.id.as_str(),
                    peer.alias.as_str(),
                    peer.username.as_str(),
                    peer.hostname.as_str(),
                ]
                .iter()
                .any(|value| {
                    let value = value.to_ascii_lowercase();
                    value.contains(&peer_query)
                        || normalize_remote_id(&value).contains(&peer_id_filter)
                })
        })
        .take(6)
        .collect();

    rsx! {
        section { class: "home-connect relative z-20 w-full min-w-0", aria_labelledby: "home-connect-title",
            div { class: "home-connect-header",
                span { class: "home-connect-icon", aria_hidden: "true", Monitor {} }
                h2 { id: "home-connect-title", {tr("Control Remote Desktop")} }
            }
            div { class: "home-connect-fields",
                div { class: "relative z-30 min-w-0",
                    div { class: "border-transparent",
                        onmousedown: move |event| {
                            event.stop_propagation();
                            suggestions_open.set(true);
                        },
                        onkeydown: move |event: KeyboardEvent| {
                            let key = event.data.key().to_string();
                            if key == "Escape" || key == "Tab" { suggestions_open.set(false); }
                            if key == "Enter" {
                                event.prevent_default();
                                connect.call(());
                            }
                        },
                        label { class: "sr-only", r#for: "home-remote-id", {tr("Enter the remote ID")} }
                        Input {
                            css_class: "w-full",
                            id: "home-remote-id",
                            value: format_remote_id(&peer_id()),
                            placeholder: "Enter remote ID",
                            oninput: move |event: FormEvent| {
                                peer_id.set(format_remote_id(&event.value()));
                                suggestions_open.set(true);
                            },
                        }
                        if suggestions_open() && !matching_peers.is_empty() {
                            div { class: "absolute inset-x-0 top-full z-20 mt-1 max-h-56 overflow-auto rounded-md border bg-popover p-1 text-popover-foreground shadow-md", role: "listbox",
                                for peer in matching_peers {
                                    {
                                        let suggested_id = peer.id.clone();
                                        let selected_id = suggested_id.clone();
                                        let display_name = peer_display_name(&peer);
                                        let subtitle = peer_subtitle(&peer);
                                        let online = peer.online;
                                        rsx! {
                                            Button {
                                                key: "suggestion-{peer.id}",
                                                css_class: "h-auto min-h-11 w-full min-w-0 justify-start text-left",
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::Sm,
                                                onclick: move |_| {
                                                    peer_id.set(format_remote_id(&selected_id));
                                                    suggestions_open.set(false);
                                                },
                                                span { class: if online { "h-2 w-2 shrink-0 self-center rounded-full bg-success" } else { "h-2 w-2 shrink-0 self-center rounded-full bg-muted-foreground" } }
                                                span { class: "block min-w-0 flex-1",
                                                    span { class: "block truncate text-xs", title: "{display_name}", "{display_name}" }
                                                    if !subtitle.is_empty() {
                                                        span { class: "block truncate text-[11px] text-muted-foreground", title: "{subtitle}", "{subtitle}" }
                                                    }
                                                    if display_name != suggested_id {
                                                        span { class: "block truncate font-mono text-[11px] text-muted-foreground", title: "{suggested_id}", "{suggested_id}" }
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
                if status.password_required && !failed {
                    Input {
                        css_class: "min-w-0 flex-1",
                        r#type: InputType::Password,
                        value: password(),
                        placeholder: "Password",
                        oninput: move |event: FormEvent| password.set(event.value()),
                    }
                    Button {
                        css_class: "shrink-0",
                        onclick: move |_| {
                            if let Some(active) = session.read().as_ref() {
                                active.login(String::new(), String::new(), password(), (state.remember_password)());
                                update_ui_state(ui_state, |state| {
                                    state.password_required = false;
                                    state.status = "Authenticating".to_owned();
                                });
                            }
                        },
                        {tr("Continue")}
                    }
                } else if status.two_factor_required && !failed {
                    Input {
                        css_class: "min-w-0 flex-1",
                        value: two_factor_code(),
                        placeholder: "Two-factor code",
                        oninput: move |event: FormEvent| two_factor_code.set(event.value()),
                    }
                    Button {
                        css_class: "shrink-0",
                        onclick: move |_| {
                            if let Some(active) = session.read().as_ref() {
                                active.send2fa(two_factor_code(), false);
                                update_ui_state(ui_state, |state| {
                                    state.two_factor_required = false;
                                    state.status = "Verifying".to_owned();
                                });
                            }
                        },
                        {tr("Verify")}
                    }
                } else if failed || session.read().is_none() {
                    div { class: "relative flex shrink-0 items-center justify-end",
                        div { class: "home-connect-button contents",
                            Button {
                                css_class: "shrink-0",
                                disabled: peer_id().trim().is_empty(),
                                aria_label: "Connect",
                                onclick: move |_| connect.call(()),
                                {tr("Connect")}
                            }
                        }
                        div { class: "home-connection-type contents",
                            Button {
                                css_class: "ml-2",
                                title: "Connection type",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                onclick: move |_| connection_menu_open.set(!connection_menu_open()),
                                icons::EllipsisVertical { class: "block h-[14px] w-[14px] [&_svg]:block [&_svg]:size-full" }
                            }
                        }
                        if connection_menu_open() {
                            div { class: "absolute top-full right-0 z-20 mt-1 w-40 rounded-md border bg-popover p-1 text-popover-foreground shadow-md",
                                for mode in ["Connect", "Transfer file", "View camera", "Terminal (beta)", tcp_tunnel::MODE] {
                                    Button {
                                        css_class: if connection_mode() == mode {
                                            "w-full justify-start bg-accent"
                                        } else {
                                            "w-full justify-start"
                                        },
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| {
                                            connection_mode.set(mode.to_owned());
                                            connection_menu_open.set(false);
                                        },
                                        {tr(mode)}
                                    }
                                }
                            }
                        }
                    }
                } else {
                    Button {
                        variant: if status.connected { ButtonVariant::Destructive } else { ButtonVariant::Outline },
                        onclick: move |_| {
                            if let Some(active) = session.read().as_ref() {
                                active.close();
                            }
                            set_current_session(None);
                            session.set(None);
                            update_ui_state(ui_state, |state| {
                                state.connected = false;
                                state.status = "Disconnected".to_owned();
                                state.retry_available = false;
                                if active_tunnel { state.message.clear(); }
                            });
                        },
                        {tr(if active_tunnel { "Stop" } else if status.connected { "Disconnect" } else { "Cancel" })}
                    }
                }
            }
            if !failed && !status.status.is_empty() {
                p { class: "mt-[13px] text-center text-xs text-primary", {tr(&status.status)} }
            }
            if !failed && !status.message.is_empty() {
                p { class: "mt-2 [overflow-wrap:anywhere] text-center text-[11px] text-muted-foreground", {tr(&status.message)} }
            }
        }
        if tunnel_setup_open() {
            tcp_tunnel::TcpTunnelDialog {
                open: tunnel_setup_open,
                onconnect: move |args| start_session(session, peer_id(), password(), args, ui_state),
            }
        }
    }
}

fn connection_args(mode: &str) -> Vec<String> {
    match mode {
        "Transfer file" => vec!["--file-transfer".to_owned()],
        "View camera" => vec!["--view-camera".to_owned()],
        "Terminal (beta)" => vec!["--terminal".to_owned()],
        _ => Vec::new(),
    }
}

#[component]
pub(super) fn ConnectionErrorDialog(
    mut session: Signal<Option<Session<DioxusHandler>>>,
    ui_state: SyncSignal<DioxusUiState>,
) -> Element {
    let (message, retry) = {
        let status = ui_state.read();
        if status.status != CONNECTION_ERROR {
            return rsx! {};
        }
        let message = status
            .message
            .strip_prefix("Connection Error: ")
            .unwrap_or(&status.message);
        (tr(message), status.retry_available)
    };
    let can_retry = retry
        && session
            .read()
            .as_ref()
            .is_some_and(|active| !active.is_port_forward() || active.is_rdp());
    let mut dismiss = move || {
        if let Some(active) = session.take() {
            active.close();
            set_current_session(None);
        }
        update_ui_state(ui_state, |state| *state = DioxusUiState::default());
    };
    rsx! {
        dialog {
            id: "home-connection-error",
            class: "fixed top-1/2 left-1/2 m-0 w-[420px] max-w-[calc(100vw-32px)] max-h-[calc(100vh-32px)] [transform:translate(-50%,-50%)] overflow-auto rounded-lg border bg-card text-sm text-card-foreground shadow-xl backdrop:bg-black/50",
            role: "alertdialog",
            aria_modal: "true",
            aria_labelledby: "home-connection-error-title",
            aria_describedby: "home-connection-error-detail",
            onmounted: move |_| async move {
                let eval = document::eval("document.getElementById('home-connection-error')?.showModal(); return true;");
                if let Err(error) = eval.join::<bool>().await {
                    log::error!("Failed to show the connection error dialog: {error}");
                }
            },
            oncancel: move |_| dismiss(),
            div { class: "flex flex-col gap-3 p-4",
                h2 { id: "home-connection-error-title", class: "text-base font-semibold", {tr(CONNECTION_ERROR)} }
                p { id: "home-connection-error-detail", class: "text-muted-foreground [overflow-wrap:anywhere]", "{message}" }
                div { class: "flex flex-wrap justify-end gap-2",
                    Button {
                        size: ButtonSize::Sm,
                        variant: if can_retry { ButtonVariant::Outline } else { ButtonVariant::default() },
                        onclick: move |_| dismiss(),
                        {tr(if can_retry { "Cancel" } else { "OK" })}
                    }
                    if can_retry {
                        Button { size: ButtonSize::Sm,
                            onclick: move |_| {
                                if let Some(active) = session.peek().as_ref() {
                                    update_ui_state(ui_state, |state| {
                                        *state = DioxusUiState { status: "Connecting".to_owned(), ..Default::default() };
                                    });
                                    active.reconnect(false);
                                }
                            },
                            {tr("Retry")}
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
    fn connection_failure_shows_an_error_dialog_instead_of_waiting() {
        fn fixture(status: &'static str) -> Element {
            let session = use_signal(|| None);
            let ui_state = use_signal_sync(|| DioxusUiState {
                status: status.to_owned(),
                message: "Connection Error: Connection refused".to_owned(),
                ..Default::default()
            });
            rsx! { ConnectionErrorDialog { session, ui_state } }
        }

        let failure = VirtualDom::new_with_props(fixture, CONNECTION_ERROR).rebuild_to_vec();
        let connecting = VirtualDom::new_with_props(fixture, "Connecting").rebuild_to_vec();
        let shows_error = |edit: &dioxus::core::Mutation| matches!(edit, dioxus::core::Mutation::CreateTextNode { value, .. } if value == "Connection refused");
        assert!(failure.edits.iter().any(shows_error));
        assert!(!connecting.edits.iter().any(shows_error));
    }
}
