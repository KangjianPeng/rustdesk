use super::super::super::prelude::*;

#[component]
pub(super) fn SessionDialog() -> Element {
    let state = use_context::<super::super::super::state::AppState>();
    let session = state.session;
    let ui_state = state.ui_state;
    let status = ui_state.read();
    let password_required = status.password_required;
    let two_factor_required = status.two_factor_required;
    let mut password = state.password;
    let mut code = state.two_factor_code;
    let mut remember = state.remember_password;
    let authenticating = password_required || two_factor_required;
    let failed = !authenticating && (status.retry_available || status.status == "Connection error");
    let close_only = failed && !status.retry_available;
    let message = status
        .message
        .strip_prefix("Connection Error: ")
        .unwrap_or(&status.message);
    let title = if password_required {
        "Password Required"
    } else if two_factor_required {
        "Two-factor code"
    } else if status.status.is_empty() {
        "Connecting"
    } else {
        &status.status
    };
    rsx! {
        form {
            class: "app-dialog m-auto flex w-full max-w-[420px] shrink-0 flex-col gap-4 p-6",
            role: "dialog", aria_labelledby: "session-prompt-title",
            onsubmit: move |event| {
                event.prevent_default();
                if let Some(active) = session.peek().as_ref() {
                    if password_required {
                        active.login(String::new(), String::new(), password(), remember());
                    } else if two_factor_required {
                        active.send2fa(code(), false);
                    } else {
                        return;
                    }
                    update_ui_state(ui_state, |state| {
                        state.password_required = false;
                        state.two_factor_required = false;
                        state.status = "Authenticating".to_owned();
                    });
                }
            },
            h2 { id: "session-prompt-title", class: "dialog-heading", aria_live: "polite",
                if failed {
                    span { class: "dialog-icon text-destructive", icons::CircleAlert {} }
                } else if authenticating {
                    span { class: "dialog-icon text-primary", icons::LockKeyhole {} }
                } else {
                    span { class: "dialog-icon text-primary",
                        span { class: "size-5 animate-spin rounded-full border-2 border-current border-t-transparent", aria_hidden: "true" }
                    }
                }
                {tr(title)}
            }
            if !message.is_empty() { p { class: "text-muted-foreground [overflow-wrap:anywhere]", {tr(message)} } }
            if password_required {
                Input {
                    css_class: "w-full",
                    r#type: InputType::Password,
                    placeholder: "Password", value: password(),
                    oninput: move |event: FormEvent| password.set(event.value()),
                }
                label { class: "flex items-center gap-2 text-xs text-muted-foreground",
                    Checkbox { checked: remember(), aria_label: "Remember password", on_checked_change: move |value| remember.set(value) }
                    {tr("Remember password")}
                }
            } else if two_factor_required {
                Input {
                    css_class: "w-full",
                    placeholder: "Two-factor code", value: code(),
                    oninput: move |event: FormEvent| code.set(event.value()),
                }
            }
            div { class: "flex flex-wrap justify-end gap-2",
                Button { button_type: "button", size: ButtonSize::Sm,
                    variant: if close_only { ButtonVariant::default() } else { ButtonVariant::Outline },
                    onclick: move |_| super::close_remote(session),
                    {tr(if close_only { "Close" } else { "Cancel" })}
                }
                if authenticating {
                    Button { button_type: "submit", size: ButtonSize::Sm,
                        if two_factor_required { {tr("Verify")} } else { {tr("OK")} }
                    }
                } else if status.retry_available {
                    Button { button_type: "button", size: ButtonSize::Sm,
                        onclick: move |_| {
                            update_ui_state(ui_state, |state| {
                                *state = DioxusUiState { status: "Connecting".to_owned(), ..Default::default() };
                            });
                            if let Some(active) = session.peek().as_ref() { active.reconnect(false); }
                        },
                        {tr("Retry")}
                    }
                }
            }
        }
    }
}
