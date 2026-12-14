use super::super::prelude::*;

#[component]
pub(super) fn SettingsPage(page: String) -> Element {
    let state = use_context::<super::super::state::AppState>();
    let mut active_page = state.active_page;
    let show_account = !hbb_common::config::is_disable_account();
    let sections = super::SETTINGS_SECTIONS
        .iter()
        .copied()
        .filter(|(id, _, _)| *id != "settings:account" || show_account);
    let heading = sections
        .clone()
        .find(|(id, _, _)| *id == page)
        .map(|(_, label, _)| label);
    let is_display = page == "settings:display";
    let unlock_label = match page.as_str() {
        "settings:security" => Some("Unlock Security Settings"),
        "settings:network" => Some("Unlock Network Settings"),
        _ => None,
    }
    .filter(|_| crate::platform::is_installed());
    let content = rsx! {
        SettingsContent {
            key: "{page}",
            page: page.clone(),
            codec_state: state.codec_state,
            has_hardware_codec: state.has_hardware_codec,
            hardware_codec: state.hardware_codec,
        }
    };
    rsx! {
        div { class: "flex min-h-0 min-w-0 flex-1 overflow-hidden",
            aside { class: "desktop-rail flex shrink-0 flex-col overflow-y-auto",
                h2 { class: "desktop-rail-heading", {tr("Settings")} }
                nav { class: "desktop-settings-nav", aria_label: tr("Settings"),
                    for (id, label, icon) in sections {
                        button {
                            key: "{id}",
                            class: "desktop-settings-tab",
                            r#type: "button",
                            aria_label: format!("{} {}", tr("Settings"), tr(label)),
                            aria_current: (page == id).then_some("page"),
                            onclick: move |_| active_page.set(id.to_owned()),
                            UiIcon { icon }
                            span { {tr(label)} }
                        }
                    }
                }
            }
            section { class: "desktop-settings-workspace min-h-0 min-w-0 flex-1 overflow-auto",
                div { class: "desktop-settings-content", "data-display": is_display.then_some("true"),
                    if let Some(label) = heading {
                        h1 { class: "text-xl font-semibold", {tr(label)} }
                    }
                    if let Some(label) = unlock_label {
                        super::super::settings::SettingsLock { key: "{label}", label, {content} }
                    } else {
                        {content}
                    }
                }
            }
        }
    }
}
