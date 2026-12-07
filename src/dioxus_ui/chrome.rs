use super::prelude::*;
use dioxus::desktop::{
    tao::event::{Event, WindowEvent},
    use_window, use_wry_event_handler,
};

#[component]
pub(crate) fn AppChrome(
    active_page: Signal<String>,
    logo: String,
    mut settings_tab: Signal<Option<String>>,
) -> Element {
    let window = use_window();
    let mut maximized = use_signal(|| window.is_maximized());
    use_wry_event_handler(move |event, _| {
        if let Event::WindowEvent {
            window_id,
            event: WindowEvent::Resized(_),
            ..
        } = event
        {
            if *window_id == window.id() {
                let resized_to_maximized = window.is_maximized();
                if resized_to_maximized != *maximized.peek() {
                    maximized.set(resized_to_maximized);
                }
            }
        }
    });
    #[cfg(target_os = "linux")]
    let resize_frame = (!maximized()).then(|| rsx! { ResizeFrame {} });
    #[cfg(not(target_os = "linux"))]
    let resize_frame: Option<Element> = None;

    let maximize_label = tr(if maximized() { "Restore" } else { "Maximize" });
    let settings_active = active_page.read().starts_with("settings:");
    let open_settings = EventHandler::new(move |_: dioxus::prelude::MouseEvent| {
        let page = if active_page.peek().starts_with("settings:") {
            active_page.peek().clone()
        } else {
            settings_tab
                .peek()
                .clone()
                .unwrap_or_else(|| "settings:general".to_owned())
        };
        settings_tab.set(Some(page.clone()));
        active_page.set(page);
    });
    rsx! {
        header { class: "app-titlebar",
            {resize_frame}
            div { class: "app-brand",
                onmousedown: move |_| dioxus::desktop::window().drag(),
                img { src: "{logo}", alt: "", width: "21", height: "21", draggable: "false" }
                span { "RustDesk" }
            }
            nav { class: "app-title-tabs",
                button {
                    class: "app-title-tab",
                    r#type: "button",
                    aria_label: tr("Home tab"),
                    aria_current: (active_page() == "home").then_some("page"),
                    onclick: move |_| {
                        if active_page.peek().starts_with("settings:") {
                            settings_tab.set(Some(active_page.peek().clone()));
                        }
                        active_page.set("home".to_owned());
                    },
                    House {}
                    span { {tr("Home")} }
                }
                if settings_active || settings_tab().is_some() {
                    div { class: "app-title-tab-group",
                        button {
                            class: "app-title-tab",
                            r#type: "button",
                            aria_label: tr("Settings tab"),
                            aria_current: settings_active.then_some("page"),
                            onclick: move |event| open_settings.call(event),
                            Settings {}
                            span { {tr("Settings")} }
                        }
                        button {
                            class: "app-title-tab-close",
                            r#type: "button",
                            title: tr("Close Settings tab"),
                            aria_label: tr("Close Settings tab"),
                            onclick: move |_| {
                                settings_tab.set(None);
                                if active_page.peek().starts_with("settings:") {
                                    active_page.set("home".to_owned());
                                }
                            },
                            X {}
                        }
                    }
                }
            }
            div { class: "app-titlebar-space",
                onmousedown: move |_| dioxus::desktop::window().drag(),
            }
            button {
                class: "app-window-button",
                r#type: "button",
                title: tr("Settings"),
                aria_label: tr("Settings"),
                onclick: move |event| open_settings.call(event),
                Settings {}
            }
            div { class: "app-window-controls",
                button {
                    class: "app-window-button",
                    r#type: "button",
                    title: tr("Minimize"),
                    aria_label: tr("Minimize"),
                    onclick: move |_| dioxus::desktop::window().set_minimized(true),
                    Minus {}
                }
                button {
                    class: "app-window-button",
                    r#type: "button",
                    title: "{maximize_label}",
                    aria_label: "{maximize_label}",
                    onclick: move |_| dioxus::desktop::window().toggle_maximized(),
                    if maximized() { Copy {} } else { Square {} }
                }
                button {
                    class: "app-window-button app-window-close",
                    r#type: "button",
                    title: tr("Close"),
                    aria_label: tr("Close"),
                    onclick: move |_| dioxus::desktop::window().close(),
                    X {}
                }
            }
        }
    }
}

#[cfg(target_os = "linux")]
#[component]
pub(super) fn ResizeFrame() -> Element {
    use dioxus::{desktop::tao::window::ResizeDirection, html::input_data::MouseButton};

    let edges = [
        ("nw", ResizeDirection::NorthWest),
        ("n", ResizeDirection::North),
        ("ne", ResizeDirection::NorthEast),
        ("w", ResizeDirection::West),
        ("e", ResizeDirection::East),
        ("sw", ResizeDirection::SouthWest),
        ("s", ResizeDirection::South),
        ("se", ResizeDirection::SouthEast),
    ];
    rsx! {
        div { class: "app-resize-frame", aria_hidden: "true",
            for (edge, direction) in edges {
                div {
                    key: "{edge}",
                    style: "grid-area: {edge}; cursor: {edge}-resize;",
                    onmousedown: move |event| {
                        let window = dioxus::desktop::window();
                        if event.trigger_button() != Some(MouseButton::Primary)
                            || window.is_maximized()
                            || window.fullscreen().is_some()
                        {
                            return;
                        }
                        event.prevent_default();
                        if let Err(error) = window.drag_resize_window(direction) {
                            log::warn!("Failed to resize the window: {error}");
                        }
                    },
                }
            }
        }
    }
}
