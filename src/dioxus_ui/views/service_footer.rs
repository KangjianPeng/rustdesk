use super::super::{common::ServiceStatusUi, prelude::*};
use hbb_common::tokio::{process::Command, task::spawn_blocking, time};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnitStatus {
    Active,
    Stopped,
    Changing,
    Unavailable,
}

fn parse_unit_status(output: &str) -> Option<UnitStatus> {
    let property = |key| output.lines().find_map(|line| line.strip_prefix(key));
    match property("LoadState=")? {
        "not-found" => return None,
        "loaded" => {}
        _ => return Some(UnitStatus::Unavailable),
    }
    Some(match property("ActiveState=")? {
        "active" | "reloading" | "refreshing" => UnitStatus::Active,
        "inactive" | "failed" => UnitStatus::Stopped,
        "activating" | "deactivating" => UnitStatus::Changing,
        _ => UnitStatus::Unavailable,
    })
}

async fn unit_status() -> Option<UnitStatus> {
    let unit = format!("{}.service", crate::get_app_name().to_lowercase());
    let output = time::timeout(
        Duration::from_secs(2),
        Command::new("systemctl")
            .args(["show", "-p", "LoadState", "-p", "ActiveState", "--", &unit])
            .kill_on_drop(true)
            .output(),
    )
    .await;
    match output {
        Ok(Ok(output)) if output.status.success() => std::str::from_utf8(&output.stdout)
            .ok()
            .and_then(parse_unit_status),
        _ => Some(UnitStatus::Unavailable),
    }
}

#[component]
pub(super) fn LinuxServiceFooter(status: ServiceStatusUi) -> Element {
    let installed = use_hook(crate::platform::is_installed);
    let mut unit = use_signal(|| None);
    let mut starting = use_signal(|| false);
    let mut start_failed = use_signal(|| false);
    use_future(move || async move {
        if !installed {
            return;
        }
        loop {
            if !*starting.peek() {
                let current = unit_status().await;
                if !*starting.peek() && *unit.peek() != current {
                    unit.set(current);
                }
                if current == Some(UnitStatus::Active) && *start_failed.peek() {
                    start_failed.set(false);
                }
            }
            time::sleep(Duration::from_secs(1)).await;
        }
    });

    let current = unit();
    let pending = starting();
    let can_start = current == Some(UnitStatus::Stopped) && !pending;
    let label = if pending {
        "Starting service..."
    } else if start_failed() && current != Some(UnitStatus::Active) {
        "Could not start the service"
    } else {
        match current {
            Some(UnitStatus::Stopped) => "Service is not running",
            Some(UnitStatus::Changing) => "Service status is changing...",
            Some(UnitStatus::Unavailable) => "Service status unavailable",
            _ => return rsx! { ServiceStatus { status } },
        }
    };

    rsx! {
        div { class: "box-border flex h-[43px] shrink-0 items-center gap-[14px] border-0 border-t border-solid border-border px-[14px] text-sm text-muted-foreground", role: "status",
            span { class: "h-2 w-2 shrink-0 rounded-full bg-warning" }
            span { class: "min-w-0 truncate", title: tr(label), {tr(label)} }
            if can_start {
                Button {
                    css_class: "shrink-0",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| async move {
                        if *starting.peek() || *unit.peek() != Some(UnitStatus::Stopped) {
                            return;
                        }
                        starting.set(true);
                        start_failed.set(false);
                        if let Err(error) = spawn_blocking(crate::platform::install_service).await {
                            log::warn!("RustDesk service start task failed: {error}");
                        }
                        // The legacy helper cannot confirm that the unit stayed up.
                        time::sleep(Duration::from_secs(1)).await;
                        let current = unit_status().await;
                        unit.set(current);
                        start_failed.set(current != Some(UnitStatus::Active));
                        starting.set(false);
                    },
                    {tr("Start service")}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_unit_status, UnitStatus};

    #[test]
    fn inactive_or_failed_loaded_unit_can_be_started() {
        for state in ["inactive", "failed"] {
            assert_eq!(
                parse_unit_status(&format!("LoadState=loaded\nActiveState={state}\n")),
                Some(UnitStatus::Stopped),
            );
        }
    }

    #[test]
    fn unavailable_or_running_service_is_not_treated_as_stopped() {
        for (output, expected) in [
            ("LoadState=not-found\nActiveState=inactive\n", None),
            (
                "LoadState=masked\nActiveState=inactive\n",
                Some(UnitStatus::Unavailable),
            ),
            (
                "LoadState=loaded\nActiveState=activating\n",
                Some(UnitStatus::Changing),
            ),
            (
                "ActiveState=active\nLoadState=loaded\n",
                Some(UnitStatus::Active),
            ),
        ] {
            assert_eq!(parse_unit_status(output), expected);
        }
    }
}
