use super::{mobile_session_can_control, AndroidModal};
use crate::dioxus_ui::{prelude::*, session::send_mobile_keyboard_input};
use dioxus::html::FormValue;

#[component]
pub(super) fn AndroidRemoteKeyboard(
    session: Signal<Option<Session<DioxusHandler>>>,
    on_dismiss: EventHandler<()>,
) -> Element {
    let mut draft = use_signal(String::new);
    let mut reset = use_signal(|| false);
    let mut send = move |text: &str, key: Option<&str>| {
        let current = session.peek();
        let Some(active) = current
            .as_ref()
            .filter(|active| mobile_session_can_control(active))
        else {
            return;
        };
        send_mobile_keyboard_input(active, text, key);
        if !text.is_empty() {
            draft.set(String::new());
            let next = !*reset.peek();
            reset.set(next);
        }
    };

    rsx! {
        AndroidModal { id: "android-keyboard-dialog", title: "Keyboard", sheet: true, dismiss_on_backdrop: true, on_dismiss,
            form { class: "android-keyboard-form mobile-form", onsubmit: move |event| {
                event.prevent_default();
                if let Some(FormValue::Text(text)) = event.get_first("mobile-keyboard-text") {
                    send(&text, Some("VK_ENTER"));
                }
            },
                input {
                    key: "{reset()}",
                    class: "android-keyboard-input",
                    r#type: "text",
                    name: "mobile-keyboard-text",
                    enterkeyhint: "enter",
                    autofocus: true,
                    onmounted: move |event| async move {
                        if let Err(error) = event.set_focus(true).await {
                            log::trace!("Cannot focus the Android remote keyboard input: {error}");
                        }
                    },
                    placeholder: tr("Type text for the remote device"),
                    oninput: move |event: FormEvent| draft.set(event.value()),
                }
                Button { button_type: "submit", variant: ButtonVariant::Outline, "Enter" }
                Button { button_type: "button", onclick: move |_| {
                    let text = draft.peek().clone();
                    send(&text, None);
                }, {tr("Send")} }
            }
            div { class: "android-keyboard-keys", role: "group", aria_label: tr("Special keys"),
                for (label, key) in [
                    ("Esc", "VK_ESCAPE"), ("Tab", "VK_TAB"), ("Backspace", "VK_BACK"),
                    ("Del", "VK_DELETE"), ("Ins", "VK_INSERT"), ("Home", "VK_HOME"), ("End", "VK_END"),
                    ("PgUp", "VK_PRIOR"), ("PgDn", "VK_NEXT"),
                    ("←", "VK_LEFT"), ("↑", "VK_UP"), ("↓", "VK_DOWN"), ("→", "VK_RIGHT"),
                    ("F1", "VK_F1"), ("F2", "VK_F2"), ("F3", "VK_F3"), ("F4", "VK_F4"),
                    ("F5", "VK_F5"), ("F6", "VK_F6"), ("F7", "VK_F7"), ("F8", "VK_F8"),
                    ("F9", "VK_F9"), ("F10", "VK_F10"), ("F11", "VK_F11"), ("F12", "VK_F12"),
                ] {
                    Button { key: "{key}", size: ButtonSize::Sm, variant: ButtonVariant::Outline, button_type: "button",
                        onclick: move |_| {
                            let text = draft.peek().clone();
                            send(&text, Some(key));
                        },
                        {label}
                    }
                }
            }
        }
    }
}
