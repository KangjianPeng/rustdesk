use super::super::prelude::*;
#[cfg(any(target_os = "android", target_os = "ios"))]
use dioxus::html::input_data::MouseButton;

#[cfg(any(target_os = "android", target_os = "ios"))]
fn mouse_button_mask(button: MouseButton) -> i32 {
    match button {
        MouseButton::Primary => 1,
        MouseButton::Secondary => 2,
        MouseButton::Auxiliary => 4,
        MouseButton::Fourth => 8,
        MouseButton::Fifth => 16,
        MouseButton::Unknown => 0,
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn held_button_mask(buttons: dioxus::html::input_data::MouseButtonSet) -> i32 {
    let mut mask = 0;
    for button in [
        MouseButton::Primary,
        MouseButton::Secondary,
        MouseButton::Auxiliary,
        MouseButton::Fourth,
        MouseButton::Fifth,
    ] {
        if buttons.contains(button) {
            mask |= mouse_button_mask(button);
        }
    }
    mask
}

#[derive(Clone, Copy)]
pub(in crate::dioxus_ui) struct InputGeometry {
    pub(in crate::dioxus_ui) width: i32,
    pub(in crate::dioxus_ui) height: i32,
    viewport_width: f64,
    viewport_height: f64,
    #[cfg(any(target_os = "android", target_os = "ios"))]
    viewport_left: f64,
    #[cfg(any(target_os = "android", target_os = "ios"))]
    viewport_top: f64,
}

impl InputGeometry {
    pub(in crate::dioxus_ui) fn from_state(state: &DioxusUiState) -> Self {
        Self {
            width: state.width,
            height: state.height,
            viewport_width: state.viewport_width,
            viewport_height: state.viewport_height,
            #[cfg(any(target_os = "android", target_os = "ios"))]
            viewport_left: state.viewport_left,
            #[cfg(any(target_os = "android", target_os = "ios"))]
            viewport_top: state.viewport_top,
        }
    }

    pub(in crate::dioxus_ui) fn remote_point(self, x: f64, y: f64) -> (i32, i32) {
        let scale_x = if self.viewport_width > 1.0 && self.width > 0 {
            self.width as f64 / self.viewport_width
        } else {
            1.0
        };
        let scale_y = if self.viewport_height > 1.0 && self.height > 0 {
            self.height as f64 / self.viewport_height
        } else {
            1.0
        };
        let x = (x * scale_x).round();
        let y = (y * scale_y).round();
        let max_x = self.width.saturating_sub(1).max(0) as f64;
        let max_y = self.height.saturating_sub(1).max(0) as f64;
        (x.clamp(0.0, max_x) as i32, y.clamp(0.0, max_y) as i32)
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
pub(in crate::dioxus_ui) fn send_mouse_event(
    data: &MouseData,
    event_type: i32,
    session: &Session<DioxusHandler>,
    geometry: InputGeometry,
) {
    let point = data.element_coordinates();
    let (x, y) = geometry.remote_point(point.x, point.y);
    let buttons = data
        .trigger_button()
        .map(mouse_button_mask)
        .unwrap_or_else(|| held_button_mask(data.held_buttons()));
    let modifiers = data.modifiers();
    session.send_mouse(
        buttons << 3 | event_type,
        x,
        y,
        modifiers.alt(),
        modifiers.ctrl(),
        modifiers.shift(),
        modifiers.meta(),
    );
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn touch_point(data: &TouchData, geometry: InputGeometry) -> Option<(i32, i32)> {
    let point = data
        .touches_changed()
        .into_iter()
        .next()
        .or_else(|| data.touches().into_iter().next())?;
    let client = point.client_coordinates();
    Some(geometry.remote_point(
        client.x - geometry.viewport_left,
        client.y - geometry.viewport_top,
    ))
}

#[cfg(any(target_os = "android", target_os = "ios"))]
pub(in crate::dioxus_ui) fn send_touch_mouse_event(
    data: &TouchData,
    button: i32,
    event_type: i32,
    session: &Session<DioxusHandler>,
    geometry: InputGeometry,
) {
    let Some((x, y)) = touch_point(data, geometry) else {
        return;
    };
    let modifiers = data.modifiers();
    session.send_mouse(
        button << 3 | event_type,
        x,
        y,
        modifiers.alt(),
        modifiers.ctrl(),
        modifiers.shift(),
        modifiers.meta(),
    );
}

#[cfg(any(target_os = "android", target_os = "ios"))]
pub(crate) fn send_wheel_event(data: &WheelData, session: &Session<DioxusHandler>) {
    let delta = data.delta().strip_units();
    let modifiers = data.modifiers();
    session.send_mouse(
        3,
        delta.x.round() as i32,
        delta.y.round() as i32,
        modifiers.alt(),
        modifiers.ctrl(),
        modifiers.shift(),
        modifiers.meta(),
    );
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn keyboard_key_name(data: &KeyboardData) -> Option<String> {
    let key = data.key().to_string();
    if key.chars().count() == 1 {
        return Some(key);
    }
    let name = match key.as_str() {
        "Backspace" => "VK_BACK",
        "Tab" => "VK_TAB",
        "Enter" => "VK_ENTER",
        "Escape" => "VK_ESCAPE",
        "Shift" => "VK_SHIFT",
        "Control" => "VK_CONTROL",
        "Alt" => "VK_MENU",
        "CapsLock" => "VK_CAPITAL",
        "PageUp" => "VK_PRIOR",
        "PageDown" => "VK_NEXT",
        "End" => "VK_END",
        "Home" => "VK_HOME",
        "ArrowLeft" => "VK_LEFT",
        "ArrowUp" => "VK_UP",
        "ArrowRight" => "VK_RIGHT",
        "ArrowDown" => "VK_DOWN",
        "Insert" => "VK_INSERT",
        "Delete" => "VK_DELETE",
        "F1" => "VK_F1",
        "F2" => "VK_F2",
        "F3" => "VK_F3",
        "F4" => "VK_F4",
        "F5" => "VK_F5",
        "F6" => "VK_F6",
        "F7" => "VK_F7",
        "F8" => "VK_F8",
        "F9" => "VK_F9",
        "F10" => "VK_F10",
        "F11" => "VK_F11",
        "F12" => "VK_F12",
        _ => return None,
    };
    Some(name.to_owned())
}

#[cfg(any(target_os = "android", target_os = "ios"))]
pub(crate) fn send_keyboard_event(
    data: &KeyboardData,
    down: bool,
    session: &Session<DioxusHandler>,
) {
    let Some(name) = keyboard_key_name(data) else {
        return;
    };
    let modifiers = data.modifiers();
    session.input_key(
        &name,
        down,
        false,
        modifiers.alt(),
        modifiers.ctrl(),
        modifiers.shift(),
        modifiers.meta(),
    );
}
