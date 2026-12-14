use super::super::prelude::*;
use std::collections::HashMap;

#[derive(serde::Serialize)]
struct CursorShape {
    #[cfg(not(target_os = "android"))]
    id: String,
    uri: String,
    width: i32,
    height: i32,
    hotx: i32,
    hoty: i32,
}

#[derive(Default)]
pub(in crate::dioxus_ui) struct RemoteCursorState {
    shapes: HashMap<u64, CursorShape>,
    selected: Option<u64>,
    pub position: Option<(i32, i32)>,
}

impl RemoteCursorState {
    pub fn store(&mut self, data: CursorData) {
        let Some(uri) = super::frame::encode_frame(
            data.width.max(0) as usize,
            data.height.max(0) as usize,
            ImageFormat::ABGR,
            1,
            &data.colors,
        ) else {
            hbb_common::throttled_log!(
                Duration::from_secs(30),
                warn,
                "Invalid remote cursor image"
            );
            return;
        };
        self.selected = Some(data.id);
        self.shapes.insert(
            data.id,
            CursorShape {
                #[cfg(not(target_os = "android"))]
                id: data.id.to_string(),
                uri,
                width: data.width,
                height: data.height,
                hotx: data.hotx,
                hoty: data.hoty,
            },
        );
    }

    pub fn select(&mut self, id: &str) {
        self.selected = id.parse().ok();
    }
}

impl super::DioxusHandler {
    #[cfg(not(target_os = "android"))]
    pub(in crate::dioxus_ui) fn cursor_snapshot(
        &self,
        session: &Session<Self>,
    ) -> Result<Vec<u8>, serde_json::Error> {
        let status = self.read_state();
        let display = status
            .as_ref()
            .and_then(|state| state.displays.get(state.current_display.max(0) as usize));
        let cursors = self.cursors.lock().unwrap();
        let shape = cursors.selected.and_then(|id| cursors.shapes.get(&id));
        serde_json::to_vec(&serde_json::json!({
            "shape": shape,
            "position": cursors.position,
            "origin": [display.map_or(0, |d| d.x), display.map_or(0, |d| d.y)],
            "embedded": display.is_some_and(|d| d.cursor_embedded),
            "show": session.get_toggle_option("show-remote-cursor".to_owned()),
            "zoom": session.get_toggle_option("zoom-cursor".to_owned()) || session.get_view_style() == "original",
            "blocked": session.is_view_camera() || session.get_toggle_option("view-only".to_owned()) || !*session.server_keyboard_enabled.read().unwrap(),
        }))
    }
}

#[cfg(any(target_os = "android", test))]
impl super::DioxusHandler {
    #[cfg(target_os = "android")]
    pub(in crate::dioxus_ui) fn mobile_cursor_position(&self) -> Option<(i32, i32)> {
        self.cursors.lock().unwrap().position
    }

    #[cfg(target_os = "android")]
    pub(in crate::dioxus_ui) fn update_mobile_cursor(&self, x: i32, y: i32) {
        // The host excludes this client when broadcasting the position from its own input.
        self.set_cursor_position(CursorPosition {
            x,
            y,
            ..Default::default()
        });
    }

    pub(in crate::dioxus_ui) fn mobile_cursor(
        &self,
        geometry: super::InputGeometry,
        display: Option<&DisplayInfo>,
    ) -> Element {
        if display.is_some_and(|display| display.cursor_embedded) {
            return rsx! {};
        }
        let cursors = self.cursors.lock().unwrap();
        let Some((x, y)) = cursors.position else {
            return rsx! {};
        };
        let Some(shape) = cursors.selected.and_then(|id| cursors.shapes.get(&id)) else {
            return rsx! {};
        };
        let x = x.saturating_sub(display.map_or(0, |display| display.x));
        let y = y.saturating_sub(display.map_or(0, |display| display.y));
        if !(0..geometry.width).contains(&x) || !(0..geometry.height).contains(&y) {
            return rsx! {};
        }
        let (left, top, width, _) = geometry.video_rect();
        let scale = width / f64::from(geometry.width);
        let x = left + (f64::from(x) - f64::from(shape.hotx)) * scale;
        let y = top + (f64::from(y) - f64::from(shape.hoty)) * scale;
        let cursor_width = f64::from(shape.width) * scale;
        let cursor_height = f64::from(shape.height) * scale;
        rsx! {
            img {
                class: "pointer-events-none absolute max-w-none", src: "{shape.uri}", alt: "",
                style: "left:{x}px;top:{y}px;width:{cursor_width}px;height:{cursor_height}px",
            }
        }
    }
}

#[cfg(target_os = "android")]
pub(in crate::dioxus_ui) fn request_mobile_cursor(session: &Session<super::DioxusHandler>) {
    use crate::client::{Data, Interface};
    let mut misc = Misc::new();
    misc.set_option(OptionMessage {
        show_remote_cursor: option_message::BoolOption::Yes.into(),
        ..Default::default()
    });
    let mut message = Message::new();
    message.set_misc(misc);
    session.send(Data::Message(message));
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::core::{AttributeValue, Mutation};

    #[test]
    fn mobile_cursor_renders_at_the_remote_hotspot() {
        fn fixture() -> Element {
            let handler = super::super::DioxusHandler::default();
            handler.set_cursor_data(CursorData {
                id: 1,
                width: 2,
                height: 2,
                hotx: 1,
                hoty: 1,
                colors: vec![255; 16].into(),
                ..Default::default()
            });
            handler.set_cursor_position(CursorPosition {
                x: -79,
                y: 41,
                ..Default::default()
            });
            let geometry = super::super::InputGeometry::from_state(&DioxusUiState {
                width: 100,
                height: 100,
                viewport_width: 200.0,
                viewport_height: 300.0,
                ..Default::default()
            });
            handler.mobile_cursor(
                geometry,
                Some(&DisplayInfo {
                    x: -100,
                    ..Default::default()
                }),
            )
        }
        let edits = VirtualDom::new(fixture).rebuild_to_vec().edits;
        assert!(edits.iter().any(|edit| matches!(edit,
            Mutation::SetAttribute { name: "src", value: AttributeValue::Text(value), .. }
                if value.starts_with("data:image/png;base64,")
        )));
        assert!(edits.iter().any(|edit| matches!(edit,
            Mutation::SetAttribute { name: "style", value: AttributeValue::Text(value), .. }
                if value == "left:40px;top:130px;width:4px;height:4px"
        )));
    }
}
