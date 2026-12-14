//! Dioxus desktop and mobile frontend.

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod chrome;
#[cfg(any(target_os = "android", test))]
mod android_modal;
mod common;
mod components;
pub(crate) mod connection_manager;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod desktop;
mod i18n;
mod peers;
mod prelude;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod remote_block;
mod runtime;
mod session;
mod settings;
mod state;
#[cfg(test)]
mod tests;
mod views;
pub use runtime::start;
pub(crate) use session::{current_session, DioxusHandler};
