#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod connection_panel;
mod home;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod home_page;
#[cfg(any(target_os = "android", target_os = "ios"))]
mod mobile;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod peer_browser;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod remote_window;
#[cfg(target_os = "linux")]
mod service_footer;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod settings_page;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod sidebar;

pub(super) use home::Home;
#[cfg(any(target_os = "android", target_os = "ios"))]
pub(super) use mobile::MobileHome;
