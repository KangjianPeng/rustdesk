use super::prelude::*;

#[component]
pub(super) fn AndroidModal(
    id: &'static str,
    title: String,
    #[props(default)] sheet: bool,
    #[props(default)] dismiss_on_backdrop: bool,
    on_dismiss: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        dialog {
            id,
            class: "android-modal",
            class: if sheet { "android-modal-sheet" } else { "" },
            aria_labelledby: "{id}-title",
            onmounted: move |_| async move {
                let eval = document::eval("const id = await dioxus.recv(); document.getElementById(id)?.showModal(); return true;");
                if let Err(error) = eval.send(id) {
                    log::error!("Failed to send Android dialog ID: {error}");
                } else if let Err(error) = eval.join::<bool>().await {
                    log::error!("Failed to open Android dialog {id}: {error}");
                }
            },
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    event.stop_propagation();
                    on_dismiss.call(());
                }
            },
            oncancel: move |_| on_dismiss.call(()),
            onclick: move |_| if dismiss_on_backdrop { on_dismiss.call(()); },
            div { class: "app-dialog android-modal-surface", onclick: move |event| event.stop_propagation(),
                div { class: "android-modal-heading",
                    h2 { id: "{id}-title", {tr(&title)} }
                    if sheet {
                        Button { css_class: "mobile-icon-button", variant: ButtonVariant::Ghost, title: "Close", aria_label: "Close", onclick: move |_| on_dismiss.call(()), X { class: "size-4" } }
                    }
                }
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::{
        core::{AttributeValue, Mutation},
        html::{
            set_event_converter, PlatformEventData, SerializedCancelData,
            SerializedHtmlEventConverter,
        },
    };
    use std::rc::Rc;

    #[test]
    fn modal_exposes_a_labelled_dialog_and_its_contents() {
        fn fixture() -> Element {
            rsx! {
                AndroidModal { id: "test-sheet", title: "Text chat", sheet: true, on_dismiss: |_| (),
                    p { "No messages" }
                }
            }
        }
        let edits = VirtualDom::new(fixture).rebuild_to_vec().edits;
        assert!(edits.iter().any(|edit| matches!(edit,
            Mutation::SetAttribute { name: "aria-labelledby", value: AttributeValue::Text(value), .. } if value == "test-sheet-title"
        )));
        assert!(edits.iter().any(|edit| matches!(edit,
            Mutation::CreateTextNode { value, .. } if value == "Text chat"
        )));
    }

    #[test]
    fn cancelling_a_dialog_returns_to_the_page() {
        fn fixture() -> Element {
            let mut open = use_signal(|| true);
            let page_title = use_signal(|| "Remote controls");
            rsx! {
                if open() {
                    AndroidModal { id: "test-dialog", title: "Disconnect", on_dismiss: move |_| open.set(false),
                        p { "End this remote session?" }
                    }
                } else {
                    p { {page_title()} }
                }
            }
        }

        set_event_converter(Box::new(SerializedHtmlEventConverter));
        let mut dom = VirtualDom::new(fixture);
        let listener = dom
            .rebuild_to_vec()
            .edits
            .into_iter()
            .find_map(|edit| match edit {
                Mutation::NewEventListener { name, id } if name == "cancel" => Some(id),
                _ => None,
            })
            .expect("dialog cancel listener");
        let event: Event<dyn std::any::Any> = Event::new(
            Rc::new(PlatformEventData::new(Box::new(SerializedCancelData {}))),
            false,
        );
        dom.runtime().handle_event("cancel", event, listener);
        assert!(dom
            .render_immediate_to_vec()
            .edits
            .iter()
            .any(|edit| matches!(edit,
                Mutation::CreateTextNode { value, .. } if value == "Remote controls"
            )));
    }
}
