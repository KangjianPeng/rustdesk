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
    #[cfg(any(target_os = "android", test))]
    display_origin: (i32, i32),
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
            #[cfg(any(target_os = "android", test))]
            display_origin: state
                .displays
                .get(state.current_display.max(0) as usize)
                .map_or((0, 0), |display| (display.x, display.y)),
        }
    }

    pub(super) fn video_rect(self) -> (f64, f64, f64, f64) {
        let width = self.width.max(1) as f64;
        let height = self.height.max(1) as f64;
        let scale = if self.viewport_width > 0.0 && self.viewport_height > 0.0 {
            (self.viewport_width / width).min(self.viewport_height / height)
        } else {
            return (0.0, 0.0, width, height);
        };
        let (width, height) = (width * scale, height * scale);
        (
            (self.viewport_width - width) / 2.0,
            (self.viewport_height - height) / 2.0,
            width,
            height,
        )
    }

    pub(in crate::dioxus_ui) fn remote_point(self, x: f64, y: f64) -> (i32, i32) {
        let (left, top, width, height) = self.video_rect();
        let x = ((x - left) * self.width as f64 / width).round();
        let y = ((y - top) * self.height as f64 / height).round();
        let max_x = self.width.saturating_sub(1).max(0) as f64;
        let max_y = self.height.saturating_sub(1).max(0) as f64;
        (x.clamp(0.0, max_x) as i32, y.clamp(0.0, max_y) as i32)
    }

    #[cfg(any(target_os = "android", test))]
    pub(in crate::dioxus_ui) fn trackpad_motion(
        self,
        cursor: Option<(i32, i32)>,
        previous: (f64, f64),
        current: (f64, f64),
    ) -> Option<(i32, i32)> {
        let (_, _, width, height) = self.video_rect();
        let scale_x = f64::from(self.width) / width;
        let scale_y = f64::from(self.height) / height;
        let dx = ((current.0 * scale_x).round() - (previous.0 * scale_x).round()) as i32;
        let dy = ((current.1 * scale_y).round() - (previous.1 * scale_y).round()) as i32;
        if dx == 0 && dy == 0 {
            return None;
        }

        let (left, top) = self.display_origin;
        let (x, y) = cursor.unwrap_or_else(|| self.center_point());
        let (x, y) = (x.saturating_sub(left), y.saturating_sub(top));
        let max_x = self.width.saturating_sub(1).max(0);
        let max_y = self.height.saturating_sub(1).max(0);
        let x = x.clamp(0, max_x).saturating_add(dx).clamp(0, max_x);
        let y = y.clamp(0, max_y).saturating_add(dy).clamp(0, max_y);
        let target = (left.saturating_add(x), top.saturating_add(y));
        (Some(target) != cursor).then_some(target)
    }

    #[cfg(any(target_os = "android", test))]
    pub(in crate::dioxus_ui) fn center_point(self) -> (i32, i32) {
        (
            self.display_origin.0.saturating_add(self.width.max(1) / 2),
            self.display_origin.1.saturating_add(self.height.max(1) / 2),
        )
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub(in crate::dioxus_ui) fn client_point(self, x: f64, y: f64) -> (i32, i32) {
        let (x, y) = self.remote_point(x - self.viewport_left, y - self.viewport_top);
        #[cfg(target_os = "android")]
        return (
            x.saturating_add(self.display_origin.0),
            y.saturating_add(self.display_origin.1),
        );
        #[cfg(target_os = "ios")]
        return (x, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Data;
    use hbb_common::tokio::sync::mpsc;

    #[test]
    fn android_right_click_positions_the_remote_pointer_before_pressing() {
        use crate::input::{MOUSE_BUTTON_RIGHT, MOUSE_TYPE_DOWN, MOUSE_TYPE_MOVE};

        let session = Session::<DioxusHandler>::default();
        let (tx, mut rx) = mpsc::unbounded_channel();
        *session.sender.write().unwrap() = Some(tx);

        send_positioned_mouse_down(
            &session,
            Modifiers::empty(),
            MOUSE_BUTTON_RIGHT,
            (-320, 180),
        );

        for mask in [MOUSE_TYPE_MOVE, MOUSE_BUTTON_RIGHT << 3 | MOUSE_TYPE_DOWN] {
            let Data::Message(msg) = rx.try_recv().unwrap() else {
                panic!("expected a mouse message");
            };
            assert!(msg.has_mouse_event());
            let mouse = msg.mouse_event();
            assert_eq!((mouse.mask, mouse.x, mouse.y), (mask, -320, 180));
        }
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn android_keyboard_sends_composed_text_followed_by_a_real_enter_key() {
        let session = Session::<DioxusHandler>::default();
        let (tx, mut rx) = mpsc::unbounded_channel();
        *session.sender.write().unwrap() = Some(tx);

        send_mobile_keyboard_input(&session, "中文 @#€", Some("VK_ENTER"));
        send_mobile_keyboard_input(&session, "", Some("VK_ENTER"));

        let Data::Message(msg) = rx.try_recv().unwrap() else {
            panic!("expected a text message");
        };
        assert_eq!(msg.key_event().seq(), "中文 @#€");
        for _ in 0..2 {
            let Data::Message(msg) = rx.try_recv().unwrap() else {
                panic!("expected a key press message");
            };
            assert_eq!(msg.key_event().control_key(), ControlKey::Return);
            assert!(msg.key_event().press);
        }
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn trackpad_moves_from_the_cursor_even_when_swiping_in_the_letterbox() {
        let geometry = InputGeometry::from_state(&DioxusUiState {
            width: 1920,
            height: 1080,
            viewport_width: 960.0,
            viewport_height: 900.0,
            displays: vec![DisplayInfo {
                x: -1920,
                ..Default::default()
            }],
            ..Default::default()
        });
        let cursor = Some((-1200, 400));
        assert_eq!(
            geometry.trackpad_motion(cursor, (100.0, 40.0), (100.0, 40.0)),
            None
        );
        assert_eq!(
            geometry.trackpad_motion(cursor, (100.0, 40.0), (130.0, 55.0)),
            Some((-1140, 430))
        );
        assert_eq!(
            geometry.trackpad_motion(cursor, (600.0, 800.0), (630.0, 815.0)),
            Some((-1140, 430))
        );
    }

    #[test]
    fn trackpad_can_reverse_immediately_at_the_display_edge() {
        let geometry = InputGeometry::from_state(&DioxusUiState {
            width: 100,
            height: 100,
            viewport_width: 100.0,
            viewport_height: 100.0,
            ..Default::default()
        });
        let edge = geometry.trackpad_motion(Some((90, 50)), (25.0, 10.0), (55.0, 10.0));
        assert_eq!(edge, Some((99, 50)));
        assert_eq!(
            geometry.trackpad_motion(edge, (55.0, 10.0), (50.0, 10.0)),
            Some((94, 50))
        );
    }

    #[test]
    fn first_trackpad_motion_starts_at_the_remote_display_center() {
        let geometry = InputGeometry::from_state(&DioxusUiState {
            width: 100,
            height: 80,
            viewport_width: 200.0,
            viewport_height: 160.0,
            ..Default::default()
        });
        assert_eq!(geometry.center_point(), (50, 40));
        assert_eq!(
            geometry.trackpad_motion(None, (10.0, 20.0), (14.0, 20.0)),
            Some((52, 40))
        );
    }
}

#[cfg(any(target_os = "android", test))]
pub(in crate::dioxus_ui) fn send_positioned_mouse_down(
    session: &Session<DioxusHandler>,
    modifiers: Modifiers,
    button: i32,
    (x, y): (i32, i32),
) {
    use crate::input::{MOUSE_TYPE_DOWN, MOUSE_TYPE_MOVE};

    #[cfg(target_os = "android")]
    session.ui_handler.update_mobile_cursor(x, y);
    // The desktop applies coordinates on moves; button events use its current cursor position.
    for mask in [MOUSE_TYPE_MOVE, button << 3 | MOUSE_TYPE_DOWN] {
        session.send_mouse(
            mask,
            x,
            y,
            modifiers.alt(),
            modifiers.ctrl(),
            modifiers.shift(),
            modifiers.meta(),
        );
    }
}

#[cfg(any(target_os = "android", test))]
pub(in crate::dioxus_ui) fn send_mobile_keyboard_input(
    session: &Session<DioxusHandler>,
    text: &str,
    key: Option<&str>,
) {
    if !text.is_empty() {
        session.input_string(text);
    }
    if let Some(key) = key {
        session.input_key(key, false, true, false, false, false, false);
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
pub(in crate::dioxus_ui) fn send_mouse_event(
    data: &MouseData,
    event_type: i32,
    session: &Session<DioxusHandler>,
    geometry: InputGeometry,
) {
    let point = data.client_coordinates();
    let (x, y) = geometry.client_point(point.x, point.y);
    let modifiers = data.modifiers();
    let buttons = data
        .trigger_button()
        .map(mouse_button_mask)
        .unwrap_or_else(|| held_button_mask(data.held_buttons()));
    #[cfg(target_os = "android")]
    {
        use crate::input::{MOUSE_TYPE_DOWN, MOUSE_TYPE_MOVE};
        if event_type == MOUSE_TYPE_DOWN {
            send_positioned_mouse_down(session, modifiers, buttons, (x, y));
            return;
        }
        if event_type == MOUSE_TYPE_MOVE {
            session.ui_handler.update_mobile_cursor(x, y);
        }
    }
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
    Some(geometry.client_point(client.x, client.y))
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
    #[cfg(target_os = "android")]
    if event_type == crate::input::MOUSE_TYPE_MOVE {
        session.ui_handler.update_mobile_cursor(x, y);
    }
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
