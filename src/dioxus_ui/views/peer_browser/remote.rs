use super::super::super::prelude::*;

#[cfg(not(target_os = "linux"))]
#[path = "remote_canvas.rs"]
mod remote_canvas;
#[cfg(target_os = "linux")]
#[path = "remote_surface.rs"]
mod remote_surface;

#[component]
pub(in crate::dioxus_ui::views) fn RemoteDesktop(
    #[props(default)] standalone: bool,
    #[props(default = "adaptive".to_owned())] view_style: String,
    #[props(default = 100)] custom_scale: u16,
) -> Element {
    let state = use_context::<super::super::super::state::AppState>();
    let mut session = state.session;
    let ui_state = state.ui_state;
    let status = ui_state.read().clone();
    rsx! {
        div { class: "flex h-full min-h-0 min-w-0 flex-1 flex-col bg-[#090a0b]",
            class: if standalone { "absolute inset-0" } else { "" },
            if !standalone {
            header { class: "flex min-h-10 shrink-0 items-center gap-3 border-b border-border bg-card px-3 text-sm text-foreground",
                span { class: "min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap", if status.peer_name.is_empty() { {tr("Remote desktop")} } else { "{status.peer_name}" } }
                if !status.message.is_empty() {
                    span { class: "hidden max-w-[35%] overflow-hidden text-ellipsis whitespace-nowrap text-xs text-muted-foreground min-[841px]:inline", "{status.message}" }
                }
                Button {
                    css_class: "h-7 rounded-md bg-destructive px-3 text-xs text-white hover:bg-destructive/90",
                    variant: ButtonVariant::Destructive,
                    size: ButtonSize::Sm,
                    onclick: move |_| {
                        if let Some(active) = session.read().as_ref() {
                            active.close();
                        }
                        set_current_session(None);
                        session.set(None);
                        update_ui_state(ui_state, |state| {
                            state.connected = false;
                            state.status = "Disconnected".to_owned();
                            state.message.clear();
                        });
                    },
                    {tr("Disconnect")}
                }
            }
            }
            div { class: if standalone { "flex min-h-0 flex-1 overflow-auto" } else { "flex min-h-0 flex-1 items-center justify-center overflow-auto p-3" },
                {desktop_canvas(standalone && matches!(view_style.as_str(), "original" | "custom"), if standalone && view_style == "custom" { custom_scale } else { 100 })}
            }
            if !standalone && status.displays.len() > 1 {
                div { class: "flex shrink-0 flex-wrap gap-[7px] border-t border-border bg-card p-2",
                    for (index, display) in status.displays.iter().enumerate() {
                        Button {
                            css_class: if status.current_display == index as i32 { "min-h-[30px] rounded border border-primary bg-primary px-2.5 text-[11px] text-primary-foreground" } else { "min-h-[30px] rounded border border-border bg-secondary px-2.5 text-[11px] text-foreground" },
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            disabled: !display.online,
                            onclick: move |_| if let Some(active) = session.read().as_ref() { active.switch_display(index as i32); },
                            "Display {index + 1} · {display.width} × {display.height}"
                        }
                    }
                }
            }
        }
    }
}

fn desktop_canvas(original: bool, scale: u16) -> Element {
    #[cfg(target_os = "linux")]
    return rsx! { remote_surface::RemoteSurface { original, scale } };
    #[cfg(not(target_os = "linux"))]
    return rsx! { remote_canvas::RemoteCanvas { original, scale } };
}
