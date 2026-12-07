use super::super::prelude::*;

use dioxus::html::FormValue;
use hbb_common::{config::Config, tokio};

enum UnlockState {
    Locked,
    Checking,
    Denied,
    Pin { expected: String, wrong: bool },
    Unlocked,
}

#[component]
pub(in crate::dioxus_ui) fn SettingsLock(label: &'static str, children: Element) -> Element {
    let mut state = use_signal(|| UnlockState::Locked);
    let state_snapshot = state.read();
    match &*state_snapshot {
        UnlockState::Unlocked => children,
        UnlockState::Pin { wrong, .. } => rsx! {
            Card {
                form {
                    class: "flex flex-col gap-3 p-4",
                    onsubmit: move |event| {
                        event.prevent_default();
                        let mut state = state.write();
                        if let UnlockState::Pin { expected, wrong } = &mut *state {
                            if matches!(event.get_first("settings-pin"),
                                Some(FormValue::Text(pin)) if pin.trim() == expected.as_str())
                            {
                                *state = UnlockState::Unlocked;
                            } else {
                                *wrong = true;
                            }
                        }
                    },
                    label { r#for: "settings-pin", {tr("PIN")} }
                    input {
                        class: "w-full rounded-md border border-input bg-background px-3 py-2",
                        r#type: "password",
                        id: "settings-pin",
                        name: "settings-pin",
                        autofocus: true,
                        required: true,
                    }
                    if *wrong {
                        p { role: "alert", class: "text-sm text-destructive", {tr("Wrong PIN")} }
                    }
                    div { class: "flex gap-2",
                        Button { button_type: "submit", {tr("OK")} }
                        Button {
                            button_type: "button",
                            variant: ButtonVariant::Outline,
                            onclick: move |_| state.set(UnlockState::Locked),
                            {tr("Cancel")}
                        }
                    }
                }
            }
        },
        locked => rsx! {
            Card {
                div { class: "flex flex-col items-start gap-2 p-4",
                    Button {
                        disabled: matches!(locked, UnlockState::Checking),
                        onclick: move |_| {
                            if !matches!(*state.peek(), UnlockState::Locked | UnlockState::Denied) {
                                return;
                            }
                            state.set(UnlockState::Checking);
                            spawn(async move { state.set(request_unlock().await) });
                        },
                        {tr(label)}
                    }
                    if matches!(locked, UnlockState::Denied) {
                        p { role: "status", class: "text-sm text-muted-foreground", {tr("Settings remain locked")} }
                    }
                }
            }
        },
    }
}

async fn request_unlock() -> UnlockState {
    if !Config::is_disable_unlock_pin() {
        let pin = match crate::ipc::get_config_async("unlock-pin", 1_000).await {
            Ok(Some(pin)) => pin,
            _ => Config::get_unlock_pin(),
        };
        if !pin.is_empty() {
            return UnlockState::Pin {
                expected: pin,
                wrong: false,
            };
        }
    }
    match tokio::task::spawn_blocking(crate::platform::check_super_user_permission).await {
        Ok(Ok(true)) => UnlockState::Unlocked,
        Ok(Ok(false)) => UnlockState::Denied,
        Ok(Err(error)) => {
            log::trace!("Settings authorization did not complete: {error}");
            UnlockState::Denied
        }
        Err(error) => {
            log::error!("Failed to run settings authorization: {error}");
            UnlockState::Denied
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protected_settings_start_locked_without_rendering_controls() {
        fn fixture() -> Element {
            let setting = "Enable keyboard/mouse";
            rsx! {
                SettingsLock { label: "Unlock Security Settings",
                    button { "{setting}" }
                }
            }
        }

        let edits = VirtualDom::new(fixture).rebuild_to_vec().edits;
        let contains_text = |text| {
            edits.iter().any(|edit| {
            matches!(edit, dioxus::core::Mutation::CreateTextNode { value, .. } if value == text)
        })
        };
        assert!(contains_text("Unlock Security Settings"));
        assert!(!contains_text("Enable keyboard/mouse"));
    }
}
