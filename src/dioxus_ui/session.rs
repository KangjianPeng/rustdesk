use super::prelude::*;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod browser_input;
#[cfg(not(target_os = "ios"))]
mod cursor;
mod frame;
#[cfg(any(test, target_os = "android", target_os = "ios"))]
mod input;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod remote_state;
pub(in crate::dioxus_ui) use super::common::ChatMessage;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(in crate::dioxus_ui) use remote_state::RemoteUiState;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(in crate::dioxus_ui) use browser_input::{send_browser_input, BrowserInput};
#[cfg(target_os = "android")]
pub(in crate::dioxus_ui) use cursor::request_mobile_cursor;
#[cfg(test)]
pub(crate) use frame::encode_frame;
#[cfg(any(target_os = "android", target_os = "ios"))]
use frame::frame_worker;
pub(in crate::dioxus_ui) use frame::FramePacket;
use frame::FramePipeline;
#[cfg(any(test, target_os = "android", target_os = "ios"))]
pub(in crate::dioxus_ui) use input::InputGeometry;
#[cfg(target_os = "android")]
pub(in crate::dioxus_ui) use input::{send_mobile_keyboard_input, send_positioned_mouse_down};
#[cfg(any(target_os = "android", target_os = "ios"))]
pub(super) use input::{
    send_keyboard_event, send_mouse_event, send_touch_mouse_event, send_wheel_event,
};

#[derive(Clone, Default)]
pub(crate) struct DioxusHandler {
    state: Option<SyncSignal<DioxusUiState>>,
    frames: Option<Arc<FramePipeline>>,
    #[cfg(not(target_os = "ios"))]
    pub(in crate::dioxus_ui) cursors: Arc<Mutex<cursor::RemoteCursorState>>,
}

lazy_static::lazy_static! {
    static ref CURRENT_SESSION: Mutex<Option<Session<DioxusHandler>>> = Mutex::new(None);
}

pub(crate) fn current_session() -> Option<Session<DioxusHandler>> {
    CURRENT_SESSION
        .lock()
        .ok()
        .and_then(|session| session.clone())
}

pub(super) fn set_current_session(session: Option<Session<DioxusHandler>>) {
    if let Ok(mut current) = CURRENT_SESSION.lock() {
        *current = session;
    }
}

impl DioxusHandler {
    fn new(state: SyncSignal<DioxusUiState>) -> Self {
        let frames = Arc::new(FramePipeline::default());
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let worker_frames = Arc::downgrade(&frames);
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let worker_state = state;
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let frames = match std::thread::Builder::new()
            .name("rustdesk-dioxus-render".to_owned())
            .spawn(move || frame_worker(worker_frames, worker_state))
        {
            Ok(_) => Some(frames),
            Err(error) => {
                log::error!("Failed to start Dioxus frame renderer: {error}");
                None
            }
        };
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let frames = Some(frames);
        Self {
            state: Some(state),
            frames,
            #[cfg(not(target_os = "ios"))]
            cursors: Default::default(),
        }
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(in crate::dioxus_ui) fn take_frame(&self) -> Option<FramePacket> {
        self.frames.as_ref()?.pending.lock().unwrap().take()
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(in crate::dioxus_ui) fn recycle_frame(&self, raw: Vec<u8>) {
        if let Some(frames) = &self.frames {
            frames.recycle(raw);
        }
    }

    #[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
    pub(in crate::dioxus_ui) fn snapshot(&self) -> Option<DioxusUiState> {
        self.state?.try_peek().ok().map(|state| state.clone())
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(in crate::dioxus_ui) fn read_state(
        &self,
    ) -> Option<dioxus::signals::ReadableRef<'_, SyncSignal<DioxusUiState>>> {
        self.state.as_ref()?.try_peek().ok()
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn update_dimensions(&self, width: i32, height: i32) {
        if self.state.is_some_and(|state| {
            state
                .try_peek()
                .is_ok_and(|state| state.width == width && state.height == height)
        }) {
            return;
        }
        self.update(|state| {
            state.width = width;
            state.height = height;
        });
    }

    fn update(&self, update: impl FnOnce(&mut DioxusUiState)) {
        if let Some(mut state) = self.state {
            if let Ok(mut state) = state.try_write() {
                update(&mut state);
            }
        }
    }
}

impl InvokeUiSession for DioxusHandler {
    fn set_cursor_data(&self, _cd: CursorData) {
        #[cfg(not(target_os = "ios"))]
        self.cursors.lock().unwrap().store(_cd);
        // On Android the overlay renders with the session view, including between video frames.
        #[cfg(target_os = "android")]
        self.update(|_| {});
    }

    fn set_cursor_id(&self, _id: String) {
        #[cfg(not(target_os = "ios"))]
        self.cursors.lock().unwrap().select(&_id);
        #[cfg(target_os = "android")]
        self.update(|_| {});
    }

    fn set_cursor_position(&self, _cp: CursorPosition) {
        #[cfg(not(target_os = "ios"))]
        {
            self.cursors.lock().unwrap().position = Some((_cp.x, _cp.y));
        }
        #[cfg(target_os = "android")]
        self.update(|_| {});
    }

    fn set_display(&self, _x: i32, _y: i32, w: i32, h: i32, _cursor_embedded: bool, _scale: f64) {
        self.update(|state| {
            state.width = w;
            state.height = h;
        });
    }

    fn switch_display(&self, display: &SwitchDisplay) {
        self.update(|state| {
            state.current_display = display.display;
            // The local viewport may not resize when the remote display changes.
            state.width = display.width;
            state.height = display.height;
            #[cfg(target_os = "android")]
            {
                if let Some(info) = state.displays.get_mut(display.display.max(0) as usize) {
                    info.x = display.x;
                    info.y = display.y;
                    info.width = display.width;
                    info.height = display.height;
                    info.cursor_embedded = display.cursor_embedded;
                    info.original_resolution = display.original_resolution.clone();
                }
                state.resolutions = display.resolutions.resolutions.clone();
            }
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                Arc::make_mut(&mut state.remote).resolutions =
                    display.resolutions.resolutions.clone();
                if let Some(info) = state.displays.get_mut(display.display.max(0) as usize) {
                    info.x = display.x;
                    info.y = display.y;
                    info.width = display.width;
                    info.height = display.height;
                    info.cursor_embedded = display.cursor_embedded;
                    info.original_resolution = display.original_resolution.clone();
                }
            }
        });
    }

    fn set_peer_info(&self, peer_info: &PeerInfo) {
        self.update(|state| {
            state.displays = peer_info.displays.clone();
            state.current_display = peer_info.current_display;
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                state.peer_name = peer_info.username.clone();
                Arc::make_mut(&mut state.remote).resolutions =
                    peer_info.resolutions.resolutions.clone();
            }
            #[cfg(target_os = "android")]
            {
                state.resolutions = peer_info.resolutions.resolutions.clone();
                state.voice_call.clear();
                state.recording = false;
                Arc::make_mut(&mut state.remote_permissions).clear();
                state.quality = Default::default();
            }
        });
    }

    fn set_displays(&self, displays: &Vec<DisplayInfo>) {
        self.update(|state| state.displays = displays.clone());
    }

    fn set_platform_additions(&self, _data: &str) {}

    fn on_connected(&self, conn_type: ConnType) {
        if conn_type == ConnType::DEFAULT_CONN {
            crate::keyboard::client::start_grab_loop();
        }
        self.update(|state| {
            let tunnel = conn_type == ConnType::PORT_FORWARD;
            state.status = if tunnel { "Listening ..." } else { "Connected" }.to_owned();
            state.message.clear();
            state.connected = !tunnel;
            state.retry_available = false;
            state.password_required = false;
            state.two_factor_required = false;
        });
    }

    fn update_privacy_mode(&self) {}

    fn set_permission(&self, name: &str, value: bool) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.update(|state| {
            Arc::make_mut(&mut state.remote)
                .permissions
                .insert(name.to_owned(), value);
        });
        #[cfg(target_os = "android")]
        self.update(|state| {
            Arc::make_mut(&mut state.remote_permissions).insert(name.to_owned(), value);
        });
    }

    fn close_success(&self) {
        self.update(|state| {
            state.message.clear();
        });
    }

    fn update_quality_status(&self, status: QualityStatus) {
        #[cfg(target_os = "ios")]
        if let Some(fps) = status.fps.values().next() {
            self.update(|state| state.message = format!("{fps} FPS"));
        }
        #[cfg(target_os = "android")]
        self.update(|state| {
            let quality = &mut state.quality;
            if let Some(value) = status.speed {
                quality.speed = value;
            }
            quality.fps.extend(status.fps);
            if let Some(value) = status.delay {
                quality.delay = Some(value);
            }
            if let Some(value) = status.target_bitrate {
                quality.bitrate = Some(value);
            }
            if let Some(value) = status.codec_format {
                quality.codec = format!("{value:?}");
            }
            if let Some(value) = status.chroma {
                quality.chroma = value;
            }
        });
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.update(|state| {
            let remote = Arc::make_mut(&mut state.remote);
            if let Some(value) = status.speed {
                remote.speed = value;
            }
            remote.fps.extend(status.fps);
            if let Some(value) = status.delay {
                remote.delay = Some(value);
            }
            if let Some(value) = status.target_bitrate {
                remote.bitrate = Some(value);
            }
            if let Some(value) = status.codec_format {
                remote.codec = format!("{value:?}");
            }
            if let Some(value) = status.chroma {
                remote.chroma = value;
            }
        });
    }

    fn set_connection_type(&self, is_secured: bool, direct: bool, stream_type: &str) {
        self.update(|state| {
            let connection = format!(
                "{} · {} · {}",
                if is_secured { "Secure" } else { "Not secure" },
                if direct { "Direct" } else { "Relay" },
                stream_type
            );
            #[cfg(any(target_os = "android", target_os = "ios"))]
            {
                #[cfg(target_os = "android")]
                {
                    state.quality.connection = connection.clone();
                }
                state.message = connection;
            }
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                Arc::make_mut(&mut state.remote).connection = connection;
            }
        });
    }

    fn set_fingerprint(&self, fingerprint: String) {
        #[cfg(target_os = "android")]
        self.update(|state| state.fingerprint = fingerprint);
        #[cfg(not(target_os = "android"))]
        let _ = fingerprint;
    }

    fn job_error(&self, _id: i32, _err: String, _file_num: i32) {}

    fn job_done(&self, _id: i32, _file_num: i32) {}

    fn clear_all_jobs(&self) {}

    fn new_message(&self, msg: String) {
        self.update(|state| {
            let message = ChatMessage {
                outgoing: false,
                text: msg,
            };
            #[cfg(any(target_os = "android", target_os = "ios"))]
            {
                let chat = Arc::make_mut(&mut state.chat);
                if chat.len() >= 100 {
                    chat.remove(0);
                }
                chat.push(message);
            }
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            Arc::make_mut(&mut Arc::make_mut(&mut state.remote).chat).push(message);
        });
    }

    fn update_transfer_list(&self) {}

    fn load_last_job(&self, _cnt: i32, _job_json: &str, _auto_start: bool) {}

    fn update_folder_files(
        &self,
        _id: i32,
        _entries: &Vec<FileEntry>,
        _path: String,
        _is_local: bool,
        _only_count: bool,
    ) {
    }

    fn confirm_delete_files(&self, _id: i32, _i: i32, _name: String) {}

    fn override_file_confirm(
        &self,
        _id: i32,
        _file_num: i32,
        _to: String,
        _is_upload: bool,
        _is_identical: bool,
    ) {
    }

    fn update_block_input_state(&self, _on: bool) {}

    fn job_progress(&self, _id: i32, _file_num: i32, _speed: f64, _finished_size: f64) {}

    fn adapt_size(&self) {}

    fn on_rgba(&self, display: usize, rgba: &mut scrap::ImageRgb) {
        if let Some(state) = self.state {
            let Ok(state) = state.try_peek() else {
                return;
            };
            let current_display = state.current_display.max(0) as usize;
            if display != current_display {
                return;
            }
        }
        if let Some(frames) = &self.frames {
            let recycled = frames
                .recycled
                .lock()
                .ok()
                .and_then(|mut buffers| buffers.pop());
            let raw = std::mem::replace(&mut rgba.raw, recycled.unwrap_or_default());
            let packet = FramePacket {
                width: rgba.w,
                height: rgba.h,
                format: rgba.fmt,
                align: rgba.align(),
                raw,
            };
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                self.update_dimensions(rgba.w as i32, rgba.h as i32);
                frames.submit(packet);
            }
            #[cfg(any(target_os = "android", target_os = "ios"))]
            if let Ok(mut pending) = frames.pending.lock() {
                if let Some(previous) = pending.replace(packet) {
                    if let Ok(mut recycled) = frames.recycled.lock() {
                        recycled.push(previous.raw);
                    }
                }
                frames.wake.notify_one();
            }
            return;
        }
        self.update(|state| {
            state.width = rgba.w as i32;
            state.height = rgba.h as i32;
        });
    }

    fn msgbox(&self, msgtype: &str, title: &str, text: &str, _link: &str, retry: bool) {
        self.update(|state| {
            if msgtype == "port-forward-listening" {
                state.status = title.to_owned();
                state.message = text.to_owned();
                return;
            }
            state.message = if text.is_empty() {
                title.to_owned()
            } else {
                format!("{title}: {text}")
            };
            match msgtype {
                "input-password" | "re-input-password" => {
                    state.password_required = true;
                    state.two_factor_required = false;
                }
                "input-2fa" => {
                    state.password_required = false;
                    state.two_factor_required = true;
                }
                "error" | "custom-error" => {
                    state.status = "Connection error".to_owned();
                    state.connected = false;
                    state.retry_available = retry;
                }
                _ => {}
            }
        });
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    fn clipboard(&self, _content: String) {}

    fn cancel_msgbox(&self, _tag: &str) {}

    fn switch_back(&self, _id: &str) {}

    fn portable_service_running(&self, _running: bool) {}

    fn on_voice_call_started(&self) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.update(|state| {
            Arc::make_mut(&mut state.remote).voice_call = "Voice call connected".to_owned()
        });
        #[cfg(target_os = "android")]
        self.update(|state| state.voice_call = "Voice call connected".to_owned());
    }

    fn on_voice_call_closed(&self, _reason: &str) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.update(|state| Arc::make_mut(&mut state.remote).voice_call.clear());
        #[cfg(target_os = "android")]
        self.update(|state| state.voice_call.clear());
    }

    fn on_voice_call_waiting(&self) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.update(|state| {
            Arc::make_mut(&mut state.remote).voice_call =
                "Waiting for voice call response".to_owned()
        });
        #[cfg(target_os = "android")]
        self.update(|state| state.voice_call = "Waiting for voice call response".to_owned());
    }

    fn on_voice_call_incoming(&self) {}

    fn get_rgba(&self, _display: usize) -> *const u8 {
        std::ptr::null()
    }

    fn next_rgba(&self, _display: usize) {}

    fn set_multiple_windows_session(&self, _sessions: Vec<WindowsSession>) {}

    fn set_current_display(&self, disp_idx: i32) {
        self.update(|state| state.current_display = disp_idx);
    }

    fn update_record_status(&self, start: bool) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.update(|state| Arc::make_mut(&mut state.remote).recording = start);
        #[cfg(target_os = "android")]
        self.update(|state| state.recording = start);
    }

    fn printer_request(&self, _id: i32, _path: String) {}

    fn handle_screenshot_resp(&self, _sid: String, _msg: String) {}

    fn handle_terminal_response(&self, _response: TerminalResponse) {}
}
pub(super) fn new_session(
    peer_id: String,
    password: String,
    args: Vec<String>,
    state: SyncSignal<DioxusUiState>,
) -> Session<DioxusHandler> {
    let force_relay = args.iter().any(|arg| arg == "--relay");
    let conn_type = match args.first().map(String::as_str) {
        Some("--file-transfer") => ConnType::FILE_TRANSFER,
        Some("--view-camera") => ConnType::VIEW_CAMERA,
        Some("--port-forward") => ConnType::PORT_FORWARD,
        Some("--terminal") => ConnType::TERMINAL,
        Some("--rdp") => ConnType::RDP,
        _ => ConnType::DEFAULT_CONN,
    };
    // The shared session consumes the three mapping values without the mode flag.
    let args = if conn_type == ConnType::PORT_FORWARD && args.len() == 4 {
        args.into_iter().skip(1).collect()
    } else {
        args
    };
    let session = Session {
        password,
        args,
        ui_handler: DioxusHandler::new(state),
        server_keyboard_enabled: Arc::new(std::sync::RwLock::new(true)),
        server_file_transfer_enabled: Arc::new(std::sync::RwLock::new(true)),
        server_clipboard_enabled: Arc::new(std::sync::RwLock::new(true)),
        reconnect_count: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        ..Default::default()
    };
    match session.lc.write() {
        Ok(mut lc) => lc.initialize(peer_id, conn_type, None, force_relay, None, None, None),
        Err(error) => log::error!("Failed to initialize Dioxus session: {error}"),
    }
    if session.get_image_quality() == "custom" {
        let fps = session
            .get_option(OPTION_CUSTOM_FPS.to_owned())
            .parse::<usize>()
            .ok()
            .filter(|fps| (5..=120).contains(fps));
        *session.lc.read().unwrap().custom_fps.lock().unwrap() = fps;
    }
    session
}

pub(super) fn start_session(
    mut session: Signal<Option<Session<DioxusHandler>>>,
    peer_id: String,
    password: String,
    args: Vec<String>,
    state: SyncSignal<DioxusUiState>,
) {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if args
        .first()
        .is_none_or(|arg| matches!(arg.as_str(), "--connect" | "--view-camera" | "--relay"))
    {
        super::runtime::open_remote_window(peer_id, password, args, state);
        return;
    }
    if peer_id.trim().is_empty() || session.read().is_some() {
        return;
    }
    let peer_id = normalize_remote_id(peer_id.trim());
    remember_remote_id(&peer_id);
    let new_session = new_session(peer_id, password, args, state);
    set_current_session(Some(new_session.clone()));
    session.set(Some(new_session.clone()));
    update_ui_state(state, |state| {
        state.status = "Connecting".to_owned();
        state.message.clear();
        state.connected = false;
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            state.chat = Arc::new(Vec::new());
        }
    });
    new_session.reconnect(false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_same_size_displays_preserves_mobile_input_scaling() {
        let dom = VirtualDom::new(|| rsx! { div {} });
        let state = dom.in_scope(ScopeId::ROOT, || {
            SyncSignal::new_maybe_sync(DioxusUiState {
                width: 1_920,
                height: 1_080,
                viewport_width: 480.0,
                viewport_height: 270.0,
                ..Default::default()
            })
        });
        let handler = DioxusHandler {
            state: Some(state),
            ..Default::default()
        };
        handler.switch_display(&SwitchDisplay {
            display: 1,
            width: 1_920,
            height: 1_080,
            ..Default::default()
        });
        let geometry = InputGeometry::from_state(&state.peek());
        assert_eq!(geometry.remote_point(240.0, 135.0), (960, 540));
    }

    #[test]
    fn session_callbacks_after_window_close_do_not_panic() {
        fn closing_view() -> Element {
            let state = use_signal_sync(DioxusUiState::default);
            let handler = use_context::<Arc<Mutex<Option<DioxusHandler>>>>();
            use_hook(move || {
                *handler.lock().unwrap() = Some(DioxusHandler {
                    state: Some(state),
                    ..Default::default()
                });
            });
            rsx! { div {} }
        }

        let handler = Arc::new(Mutex::new(None::<DioxusHandler>));
        let mut dom = VirtualDom::new(closing_view);
        dom.provide_root_context(handler.clone());
        dom.rebuild_to_vec();
        drop(dom);

        let handler = handler.lock().unwrap().take().unwrap();
        handler.on_rgba(0, &mut scrap::ImageRgb::new(ImageFormat::ARGB, 1));
        handler.close_success();
    }

    #[test]
    fn first_video_frame_preserves_connected_status() {
        fn status_view() -> Element {
            let state = use_signal_sync(DioxusUiState::default);
            use_hook(|| {
                let handler = DioxusHandler {
                    state: Some(state),
                    ..Default::default()
                };
                handler.on_connected(ConnType::VIEW_CAMERA);
                handler.close_success();
            });
            rsx! { p { "{state.read().status}" } }
        }

        let edits = VirtualDom::new(status_view).rebuild_to_vec();
        assert!(edits.edits.iter().any(|edit| matches!(
            edit,
            dioxus::dioxus_core::Mutation::CreateTextNode { value, .. } if value == "Connected"
        )));
    }
}
