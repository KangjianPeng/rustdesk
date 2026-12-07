# Wayland Capture

The `dioxus-ui` branch uses DRM/KMS for incoming Wayland desktop sessions.
The installed RustDesk service loads `libdrmtap` at runtime. If that backend is
unavailable, capture fails rather than falling back to PipeWire. See the
[Linux packaging instructions](../../../../README.md#linux) for installing the
service and its capture library.

The remaining portal/PipeWire module supports portal input and restore-token
handling. This code was derived from [Weylus](https://github.com/H-M-H/Weylus/tree/master/src/capturable)
with the [author's consent](https://github.com/rustdesk/rustdesk/issues/56#issuecomment-882727967).
