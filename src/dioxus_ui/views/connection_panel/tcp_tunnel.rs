use super::super::super::prelude::*;

pub(super) const MODE: &str = "TCP tunneling";

fn tunnel_args(local_port: &str, remote_host: &str, remote_port: &str) -> Option<Vec<String>> {
    let local_port = local_port.trim().parse::<std::num::NonZeroU16>().ok()?;
    let remote_port = remote_port.trim().parse::<std::num::NonZeroU16>().ok()?;
    let remote_host = match remote_host.trim() {
        "" => "localhost",
        host => host,
    };
    Some(vec![
        "--port-forward".to_owned(),
        local_port.to_string(),
        remote_host.to_owned(),
        remote_port.to_string(),
    ])
}

#[component]
pub(super) fn TcpTunnelDialog(
    mut open: Signal<bool>,
    onconnect: EventHandler<Vec<String>>,
) -> Element {
    let mut error = use_signal(|| false);
    rsx! {
        dialog {
            id: "home-tcp-tunnel",
            class: "fixed top-1/2 left-1/2 m-0 w-[420px] max-w-[calc(100vw-32px)] max-h-[calc(100vh-32px)] [transform:translate(-50%,-50%)] overflow-auto rounded-lg border bg-card text-sm text-card-foreground shadow-xl backdrop:bg-black/50",
            aria_labelledby: "home-tcp-tunnel-title",
            onmounted: move |_| async move {
                let eval = document::eval("document.getElementById('home-tcp-tunnel')?.showModal(); return true;");
                if let Err(error) = eval.join::<bool>().await {
                    log::error!("Failed to show TCP tunnel settings: {error}");
                    open.set(false);
                }
            },
            oncancel: move |_| open.set(false),
            form {
                class: "flex flex-col gap-3 p-4",
                oninput: move |_| error.set(false),
                onsubmit: move |event| {
                    event.prevent_default();
                    let field = |name: &str| match event.get_first(name) {
                        Some(dioxus::html::FormValue::Text(value)) => value,
                        _ => String::new(),
                    };
                    let Some(args) = tunnel_args(&field("local-port"), &field("remote-host"), &field("remote-port")) else {
                        error.set(true);
                        return;
                    };
                    open.set(false);
                    onconnect.call(args);
                },
                h2 { id: "home-tcp-tunnel-title", class: "text-base font-semibold", {tr(MODE)} }
                label { class: "grid gap-1",
                    {tr("Local Port")}
                    input { name: "local-port", r#type: "number", min: "1", max: "65535", required: true,
                        class: "h-9 min-w-0 rounded border border-input bg-background px-2",
                    }
                }
                label { class: "grid gap-1",
                    {tr("Remote Host")}
                    input { name: "remote-host", placeholder: "localhost",
                        class: "h-9 min-w-0 rounded border border-input bg-background px-2",
                    }
                }
                label { class: "grid gap-1",
                    {tr("Remote Port")}
                    input { name: "remote-port", r#type: "number", min: "1", max: "65535", required: true,
                        class: "h-9 min-w-0 rounded border border-input bg-background px-2",
                    }
                }
                if error() { p { role: "alert", class: "text-destructive", {tr("Invalid port")} } }
                div { class: "flex flex-wrap justify-end gap-2",
                    Button { button_type: "button", variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        onclick: move |_| open.set(false), {tr("Cancel")} }
                    Button { button_type: "submit", size: ButtonSize::Sm, {tr("Connect")} }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunnel_requires_both_ports_and_defaults_the_host_on_the_remote_side() {
        assert_eq!(
            tunnel_args("18080", " ", "8080").as_deref(),
            Some(
                ["--port-forward", "18080", "localhost", "8080"]
                    .map(str::to_owned)
                    .as_slice()
            )
        );
        for (local, remote) in [("", "8080"), ("0", "8080"), ("18080", "65536")] {
            assert!(tunnel_args(local, "localhost", remote).is_none());
        }
    }
}
