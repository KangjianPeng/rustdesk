use super::super::prelude::*;
use dioxus::html::FormValue;

#[component]
pub(super) fn PermanentPasswordSetting() -> Element {
    let mut open = use_signal(|| false);
    let mut saving = use_signal(|| false);
    let mut feedback = use_signal(|| None::<Result<(), &'static str>>);
    rsx! {
        div { class: "flex flex-col items-start gap-2",
            if open() {
                form {
                    class: "flex w-full max-w-sm flex-col gap-2",
                    onsubmit: move |event| {
                        event.prevent_default();
                        if saving() { return; }
                        let Some(FormValue::Text(password)) = event.get_first("permanent-password") else { return; };
                        if password.is_empty() { return; }
                        if !matches!(event.get_first("confirm-password"), Some(FormValue::Text(confirm)) if confirm == password) {
                            feedback.set(Some(Err("Passwords do not match")));
                            return;
                        }
                        feedback.set(None);
                        saving.set(true);
                        spawn(async move {
                            let saved = match crate::ipc::set_permanent_password_with_ack_async(password).await {
                                Ok(saved) => saved,
                                Err(error) => {
                                    log::warn!("Could not save the permanent password: {error}");
                                    false
                                }
                            };
                            saving.set(false);
                            if saved {
                                open.set(false);
                                feedback.set(Some(Ok(())));
                            } else {
                                feedback.set(Some(Err("Could not save the permanent password")));
                            }
                        });
                    },
                    label { r#for: "permanent-password", {tr("Set permanent password")} }
                    input {
                        id: "permanent-password", name: "permanent-password", r#type: "password",
                        class: "w-full rounded-md border border-input bg-background px-3 py-2",
                        autocomplete: "new-password", required: true,
                    }
                    label { r#for: "confirm-password", {tr("Confirm password")} }
                    input {
                        id: "confirm-password", name: "confirm-password", r#type: "password",
                        class: "w-full rounded-md border border-input bg-background px-3 py-2",
                        autocomplete: "new-password", required: true,
                    }
                    div { class: "flex gap-2",
                        Button { button_type: "submit", disabled: saving(), {tr("Save")} }
                        Button {
                            variant: ButtonVariant::Outline, disabled: saving(),
                            onclick: move |_| { open.set(false); feedback.set(None); },
                            {tr("Cancel")}
                        }
                    }
                }
            } else {
                Button { variant: ButtonVariant::Outline, onclick: move |_| { open.set(true); feedback.set(None); }, {tr("Set permanent password")} }
            }
            match feedback() {
                Some(Ok(())) => rsx! { p { role: "status", class: "text-sm text-muted-foreground", {tr("Permanent password saved")} } },
                Some(Err(message)) => rsx! { p { role: "alert", class: "text-sm text-destructive", {tr(message)} } },
                None => rsx! {},
            }
        }
    }
}
