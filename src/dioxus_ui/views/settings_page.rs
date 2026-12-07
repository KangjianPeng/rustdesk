use super::super::prelude::*;

#[component]
pub(super) fn SettingsPage(page: String) -> Element {
    let state = use_context::<super::super::state::AppState>();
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
                    SettingTab { page: "general", label: "General", icon: UiIconName::Settings, selected: page == "settings:general" }
                    SettingTab { page: "security", label: "Security", icon: UiIconName::Shield, selected: page == "settings:security" }
                    SettingTab { page: "network", label: "Network", icon: UiIconName::Network, selected: page == "settings:network" }
                    SettingTab { page: "codec", label: "Codec", icon: UiIconName::Cpu, selected: page == "settings:codec" }
                    SettingTab { page: "display", label: "Display", icon: UiIconName::Monitor, selected: page == "settings:display" }
                    if !hbb_common::config::is_disable_account() {
                        SettingTab { page: "account", label: "Account", icon: UiIconName::User, selected: page == "settings:account" }
                    }
                    if cfg!(target_os = "windows") {
                        SettingTab { page: "printer", label: "Printer", icon: UiIconName::Printer, selected: page == "settings:printer" }
                    }
                    SettingTab { page: "about", label: "About", icon: UiIconName::Info, selected: page == "settings:about" }
                }
            }
            section { class: "min-h-0 min-w-0 flex-1 overflow-auto",
                div { class: "desktop-settings-content", "data-display": is_display.then_some("true"),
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

#[component]
fn SettingTab(
    page: &'static str,
    label: &'static str,
    icon: UiIconName,
    selected: bool,
) -> Element {
    let mut active_page = use_context::<super::super::state::AppState>().active_page;
    rsx! {
        button {
            class: "desktop-settings-tab",
            r#type: "button",
            aria_label: format!("{} {}", tr("Settings"), tr(label)),
            aria_current: selected.then_some("page"),
            onclick: move |_| active_page.set(format!("settings:{page}")),
            UiIcon { icon }
            span { {tr(label)} }
        }
    }
}
