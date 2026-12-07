use super::prelude::*;
use crate::ipc::{self, Data};
use hbb_common::{config::option2bool, tokio::time::sleep, ResultType};

const INPUT_WINDOW_MS: i64 = 120;
const IPC_TIMEOUT_MS: u64 = 250;

fn allows_config_changes(override_: Option<bool>, access_mode: &str, allow: &str) -> bool {
    override_.unwrap_or_else(|| match access_mode {
        "full" => true,
        "view" => false,
        _ => option2bool(OPTION_ALLOW_REMOTE_CONFIG_MODIFICATION, allow),
    })
}

fn allows_local_config_changes(override_: Option<bool>) -> bool {
    allows_config_changes(
        override_,
        &option(OPTION_ACCESS_MODE),
        &option(OPTION_ALLOW_REMOTE_CONFIG_MODIFICATION),
    )
}

async fn input_should_block(entered: i64, manager_chat: bool) -> ResultType<bool> {
    if manager_chat
        && option2bool(
            OPTION_ALLOW_REMOTE_CM_MODIFICATION,
            &crate::ui_interface::get_local_option(OPTION_ALLOW_REMOTE_CM_MODIFICATION.to_owned()),
        )
    {
        return Ok(false);
    }
    let mut conn = ipc::connect(IPC_TIMEOUT_MS, "").await?;
    if !manager_chat {
        conn.send(&Data::ControlPermissionsRemoteModify(None))
            .await?;
        let Some(Data::ControlPermissionsRemoteModify(override_)) =
            conn.next_timeout(IPC_TIMEOUT_MS).await?
        else {
            return Ok(false);
        };
        if allows_local_config_changes(override_) {
            return Ok(false);
        }
    }
    sleep(Duration::from_millis(INPUT_WINDOW_MS as u64)).await;
    conn.send(&Data::MouseMoveTime(0)).await?;
    let Some(Data::MouseMoveTime(remote)) = conn.next_timeout(IPC_TIMEOUT_MS).await? else {
        return Ok(false);
    };
    Ok(remote != 0 && entered.saturating_sub(remote) < INPUT_WINDOW_MS)
}

async fn settings_should_block() -> ResultType<bool> {
    let mut conn = ipc::connect(IPC_TIMEOUT_MS, "").await?;
    conn.send(&Data::ControlPermissionsRemoteModify(None))
        .await?;
    let Some(Data::ControlPermissionsRemoteModify(override_)) =
        conn.next_timeout(IPC_TIMEOUT_MS).await?
    else {
        return Ok(false);
    };
    if allows_local_config_changes(override_) {
        return Ok(false);
    }
    conn.send(&Data::VideoConnCount(None)).await?;
    Ok(
        matches!(conn.next_timeout(IPC_TIMEOUT_MS).await?, Some(Data::VideoConnCount(Some(n))) if n > 0),
    )
}

#[component]
pub(super) fn RemoteBlock(
    #[props(default)] settings: ReadSignal<bool>,
    #[props(default)] manager_chat: bool,
    children: Element,
) -> Element {
    let mut entered = use_signal(|| None::<i64>);
    let pointer = use_resource(move || async move {
        let started = entered();
        let blocked = match started {
            Some(at) => match input_should_block(at, manager_chat).await {
                Ok(blocked) => blocked,
                Err(err) => {
                    log::trace!("Remote input status unavailable: {err}");
                    false
                }
            },
            None => false,
        };
        (started, blocked)
    });
    let mut session = use_signal(|| None::<bool>);
    use_future(move || async move {
        if manager_chat {
            return;
        }
        loop {
            if settings() {
                let blocked = match settings_should_block().await {
                    Ok(blocked) => blocked,
                    Err(err) => {
                        log::trace!("Remote settings status unavailable: {err}");
                        false
                    }
                };
                if *session.peek() != Some(blocked) {
                    session.set(Some(blocked));
                }
            } else if session.peek().is_some() {
                session.set(None);
            }
            sleep(Duration::from_secs(1)).await;
        }
    });
    let entered_at = entered();
    let pointer_block = pointer.read().filter(|(at, _)| *at == entered_at);
    let blocked = settings() && session() == Some(true)
        || entered_at.is_some() && pointer_block.is_some_and(|(_, blocked)| blocked);
    let checking =
        settings() && session().is_none() || entered_at.is_some() && pointer_block.is_none();
    rsx! {
        div { class: "relative flex min-h-0 min-w-0 flex-1",
            onmouseenter: move |_| entered.set(Some(hbb_common::get_time())),
            onmouseleave: move |_| entered.set(None),
            div { class: "flex min-h-0 min-w-0 flex-1", "inert": (blocked || checking).then_some(""),
                {children}
            }
            if blocked {
                div { style: "position:absolute;inset:0;z-index:40;background:rgba(0,0,0,.5)", aria_hidden: "true" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::allows_config_changes;

    #[test]
    fn configuration_protection_matches_access_mode_and_policy() {
        assert!(!allows_config_changes(None, "", ""));
        assert!(allows_config_changes(None, "", "Y"));
        assert!(!allows_config_changes(None, "view", "Y"));
        assert!(allows_config_changes(None, "full", "N"));
        assert!(!allows_config_changes(Some(false), "full", "Y"));
        assert!(allows_config_changes(Some(true), "view", "N"));
    }
}
