use super::close_mobile_session;
use crate::dioxus_ui::{android_modal::AndroidModal, prelude::*, state::AppState};

#[component]
pub(super) fn AndroidConnectionDialog() -> Element {
    let state = use_context::<AppState>();
    if state.session.read().is_none() {
        return rsx! {};
    }
    let status = state.ui_state.read();
    if status.connected {
        return rsx! {};
    }
    let failed = status.status == "Connection error";
    let password_required = !failed && status.password_required;
    let code_required = !failed && status.two_factor_required;
    let can_retry = failed && status.retry_available;
    let title = if password_required {
        "Password Required"
    } else if code_required {
        "Two-factor code"
    } else if status.status.is_empty() {
        "Connecting"
    } else {
        &status.status
    };
    let message = (status.message != title).then(|| tr(&status.message));
    let title = title.to_owned();
    let waiting = !failed && !password_required && !code_required;
    let mut password = state.password;
    let mut code = state.two_factor_code;
    let mut remember = state.remember_password;
    rsx! {
        AndroidModal { id: "android-connection-dialog", title, on_dismiss: move |_| close_mobile_session(state),
            form { class: "android-modal-content", onsubmit: move |event| {
                event.prevent_default();
                let session = state.session.peek();
                let Some(active) = session.as_ref() else { return; };
                let next = if password_required && !password().is_empty() {
                    "Authenticating"
                } else if code_required && !code().trim().is_empty() {
                    "Verifying"
                } else {
                    return;
                };
                update_ui_state(state.ui_state, |ui| {
                    ui.password_required = false;
                    ui.two_factor_required = false;
                    ui.status = next.to_owned();
                    ui.message.clear();
                });
                if password_required {
                    active.login(String::new(), String::new(), password(), remember());
                } else {
                    active.send2fa(code().trim().to_owned(), false);
                }
            },
                if waiting {
                    span { class: "size-5 animate-spin rounded-full border-2 border-primary border-t-transparent", aria_hidden: "true" }
                }
                if let Some(message) = message.filter(|text| !text.is_empty()) {
                    p { class: "text-muted-foreground [overflow-wrap:anywhere]", role: if failed { "alert" } else { "status" }, "{message}" }
                }
                if password_required {
                    div { class: "grid gap-2",
                        label { r#for: "android-connection-password", {tr("Password")} }
                        Input { id: "android-connection-password", css_class: "w-full", r#type: InputType::Password, value: password(), oninput: move |event: FormEvent| password.set(event.value()) }
                    }
                    label { class: "flex min-h-11 items-center gap-2 text-muted-foreground",
                        Checkbox { checked: remember(), aria_label: "Remember password", on_checked_change: move |value| remember.set(value) }
                        {tr("Remember password")}
                    }
                } else if code_required {
                    div { class: "grid gap-2",
                        label { r#for: "android-connection-code", {tr("Two-factor code")} }
                        input { id: "android-connection-code", class: "h-11 w-full rounded-md border border-input bg-background px-3", inputmode: "numeric", autocomplete: "one-time-code", value: code(), oninput: move |event: FormEvent| code.set(event.value()) }
                    }
                }
                div { class: "android-modal-footer",
                    Button { button_type: "button", variant: if failed && !can_retry { ButtonVariant::default() } else { ButtonVariant::Outline }, onclick: move |_| close_mobile_session(state), {tr(if failed && !can_retry { "OK" } else { "Cancel" })} }
                    if password_required || code_required {
                        Button { button_type: "submit", disabled: if password_required { password().is_empty() } else { code().trim().is_empty() }, {tr(if password_required { "Continue" } else { "Verify" })} }
                    } else if can_retry {
                        Button { button_type: "button", onclick: move |_| if let Some(active) = state.session.peek().as_ref() {
                            update_ui_state(state.ui_state, |ui| {
                                ui.status = "Connecting".to_owned();
                                ui.message.clear();
                                ui.retry_available = false;
                                ui.password_required = false;
                                ui.two_factor_required = false;
                            });
                            active.reconnect(false);
                        }, {tr("Retry")} }
                    }
                }
            }
        }
    }
}
