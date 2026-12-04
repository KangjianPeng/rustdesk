//! Shared imports for Dioxus UI modules.

pub(super) use crate::{
    client::QualityStatus,
    ui_session_interface::{InvokeUiSession, Session},
};
pub(super) use base::{config::keys::*, message_proto::*};
pub(super) use dioxus::prelude::*;
pub(super) use hbb_common::{
    base64::{engine::general_purpose::STANDARD, Engine as _},
    config::{Ab, Group, PeerConfig},
    log,
    rendezvous_proto::ConnType,
};
#[cfg(any(target_os = "android", target_os = "ios"))]
pub(super) use icons::CircleHelp;
pub(super) use icons::{
    ArrowRight, BookUser, Copy, Cpu, History, House, Info, Monitor, Network, Printer, Radar,
    RefreshCw, Settings, Shield, Star, User, Users, X,
};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) use icons::{Ellipsis, Frown, LayoutGrid, List, Minus, Rows3, Search, Square, StarOff};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) use registry::ui::select::SelectValue;
pub(super) use registry::ui::{
    button::{Button as RustUiButton, ButtonSize, ButtonVariant},
    card::Card as RustUiCard,
    checkbox::Checkbox as RustUiCheckbox,
    input::{Input as RustUiInput, InputType},
    select::{
        Select as RustUiSelect, SelectContent as RustUiSelectContent, SelectGroup, SelectOption,
        SelectTrigger,
    },
};
pub(super) use scrap::ImageFormat;
pub(super) use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

#[cfg(any(target_os = "android", target_os = "ios"))]
pub(super) use super::session::{
    send_keyboard_event, send_mouse_event, send_touch_mouse_event, send_wheel_event,
};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) use super::{
    chrome::AppChrome,
    common::{current_help_cards, HelpCard},
    connection_manager,
    peers::peer_platform_asset,
    settings::rustdesk_icon_data_uri,
};

#[cfg(any(test, not(any(target_os = "android", target_os = "ios"))))]
pub(super) use super::peers::{
    PeerCardData, PEER_SORT_REMOTE_HOST, PEER_SORT_REMOTE_ID, PEER_SORT_STATUS, PEER_SORT_USERNAME,
};

pub(super) use super::{
    common::{
        read_service_status, update_signal, update_ui_state, CodecUiState, DioxusUiState,
        ServiceStatus,
    },
    components::{
        copy_text_to_clipboard, open_external_url, Button, Card, Checkbox, Input, Select,
        SelectContent, UiIcon, UiIconName,
    },
    i18n::tr,
    peers::{
        format_remote_id, load_peer_cards, local_ui_option, normalize_peer_sort,
        normalize_remote_id, option, peer_display_name, peer_subtitle, remember_remote_id,
        sort_peer_cards, LAST_REMOTE_ID_UI_OPTION,
    },
    session::{new_session, set_current_session, start_session, DioxusHandler},
    settings::SettingsContent,
};
