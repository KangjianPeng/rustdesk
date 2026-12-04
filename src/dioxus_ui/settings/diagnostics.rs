use super::super::prelude::*;
use dioxus::core::Runtime;
use registry::ui::{
    badge::{Badge, BadgeVariant},
    table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow, TableWrapper},
};
use serde_json::Value;

fn codec_rows(
    backends: &[Value],
    benchmark: &Value,
    operation: &str,
) -> (Vec<Value>, Vec<&'static str>) {
    let results = benchmark["results"].as_array();
    let mut rows = Vec::new();
    let mut unsupported = Vec::new();
    for codec in ["H264", "H265", "VP8", "VP9", "AV1"] {
        let start = rows.len();
        for mut entry in backends
            .iter()
            .filter(|entry| {
                entry["codec"] == codec
                    && entry["operation"] == operation
                    && entry["available"] == true
            })
            .cloned()
        {
            if let Some(result) = results.into_iter().flatten().find(|result| {
                ["codec", "operation", "name", "backend", "hardware"]
                    .iter()
                    .all(|key| result[*key] == entry[*key])
            }) {
                entry["performance"] = result.clone();
            }
            rows.push(entry);
        }
        if rows.len() == start {
            unsupported.push(codec);
        }
    }
    (rows, unsupported)
}

#[component]
pub(crate) fn CodecDiagnostics(state: SyncSignal<CodecUiState>) -> Element {
    let snapshot = state.read().clone();
    let diagnostics = serde_json::from_str::<Value>(&snapshot.diagnostics).unwrap_or(Value::Null);
    let benchmark = serde_json::from_str::<Value>(&snapshot.benchmark).unwrap_or(Value::Null);
    let backends = diagnostics["backends"]
        .as_array()
        .filter(|_| diagnostics["ok"] != false && diagnostics["error"].is_null());
    let busy = snapshot.loading || snapshot.benchmarking;
    rsx! {
        Card { css_class: "mt-4 w-full min-w-0 max-w-[960px] px-4",
            div { class: "codec-diagnostics-heading flex items-center justify-between gap-3",
                h2 { class: "min-w-0 font-semibold", {tr("Codec diagnostics")} }
                div { class: "flex shrink-0 items-center gap-2",
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::IconSm,
                        title: "Detect backends", aria_label: "Detect backends", disabled: busy,
                        onclick: move |_| {
                            if state.peek().loading || state.peek().benchmarking { return; }
                            update_signal(state, |state| { state.loading = true; state.benchmark = Arc::from(""); });
                            Runtime::current().spawn(state.origin_scope(), async move {
                                let diagnostics = super::codec_json("hwcodec-diagnostics").await;
                                update_signal(state, |state| { state.diagnostics = Arc::from(diagnostics); state.loading = false; });
                            });
                        }, RefreshCw { class: "size-4" }
                    }
                    Button { size: ButtonSize::Sm, disabled: busy, onclick: move |_| {
                        if state.peek().loading || state.peek().benchmarking { return; }
                        update_signal(state, |state| state.benchmarking = true);
                        Runtime::current().spawn(state.origin_scope(), async move {
                            let benchmark = super::codec_json("hwcodec-benchmark").await;
                            let diagnostics = super::codec_json("hwcodec-diagnostics").await;
                            update_signal(state, |state| {
                                state.diagnostics = Arc::from(diagnostics);
                                state.benchmark = Arc::from(benchmark);
                                state.benchmarking = false;
                            });
                        });
                    }, if snapshot.benchmarking { {tr("Testing...")} } else { {tr("Test performance")} } }
                }
            }
            if let Some(enabled) = diagnostics["enabled"].as_bool() {
                {
                    let acceleration = tr(if enabled { "enabled" } else { "disabled" });
                    rsx! { p { class: "text-xs text-muted-foreground",
                        "{tr(\"Hardware acceleration\")}: {acceleration}"
                    } }
                }
            }
            if snapshot.loading { p { role: "status", class: "text-sm text-muted-foreground", {tr("Detecting codec backends...")} } }
            if let Some(backends) = backends {
                for (operation, title) in [("encode", "Encoders"), ("decode", "Decoders")] {
                    {
                        let (rows, unsupported) = codec_rows(backends, &benchmark, operation);
                        rsx! {
                            section { class: "mobile-codec-table min-w-0 space-y-2", aria_label: tr(title),
                                h3 { class: "text-sm font-medium", {tr(title)} }
                                if !rows.is_empty() {
                                    TableWrapper { class: "max-h-none",
                                        Table {
                                            TableHeader { TableRow {
                                                for label in ["Codec format", "Support", "Backend", "Performance"] {
                                                    TableHead { class: "px-3", {tr(label)} }
                                                }
                                            } }
                                            TableBody {
                                                for entry in rows {
                                                    CodecBackend { entry, testing: snapshot.benchmarking }
                                                }
                                            }
                                        }
                                    }
                                }
                                if !snapshot.loading && !unsupported.is_empty() {
                                    p { class: "text-xs text-muted-foreground",
                                        "{tr(\"Unsupported\")}: {unsupported.join(\", \")}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(error) = diagnostics["error"].as_str() {
                p { role: "alert", class: "text-xs text-destructive [overflow-wrap:anywhere]", "{error}" }
            }
            if let Some(error) = benchmark["error"].as_str() {
                p { role: "alert", class: "text-xs text-destructive [overflow-wrap:anywhere]", "{error}" }
            }
            if let (Some(width), Some(height), Some(iterations)) = (benchmark["width"].as_u64(), benchmark["height"].as_u64(), benchmark["iterations"].as_u64()) {
                p { class: "text-xs text-muted-foreground", "{width} × {height} · {iterations} {tr(\"test frames\")}" }
            }
        }
    }
}

#[component]
fn CodecBackend(entry: Value, testing: bool) -> Element {
    let name = entry["name"].as_str().unwrap_or_default();
    let backend = entry["backend"].as_str().unwrap_or(name);
    let (support, badge_variant) = if entry["hardware"] == true {
        ("Hardware", BadgeVariant::Success)
    } else {
        ("Software", BadgeVariant::Info)
    };
    let result = &entry["performance"];
    let error = result["error"].as_str();
    let metrics = result["fps"]
        .as_f64()
        .filter(|fps| fps.is_finite() && *fps > 0.0)
        .zip(result["frames"].as_u64().filter(|frames| *frames > 0))
        .zip(result["duration_ms"].as_f64());
    let performance = if testing || result.is_null() {
        None
    } else if let Some(error) = error {
        Some(tr(error))
    } else if let Some(((fps, frames), duration)) = metrics {
        Some(format!(
            "{fps:.1} FPS · {:.2} {}",
            duration / frames as f64,
            tr("ms/frame")
        ))
    } else {
        Some(tr("No frames produced"))
    };
    rsx! {
        TableRow {
            TableCell { class: "px-3 py-2 font-medium",
                span { "{entry[\"codec\"].as_str().unwrap_or_default()}" }
            }
            TableCell { class: "px-3 py-2",
                Badge { variant: badge_variant, class: "whitespace-nowrap", {tr(support)} }
            }
            TableCell { class: "px-3 py-2 [overflow-wrap:anywhere]",
                div { class: "flex flex-col",
                    span { "{backend}" }
                    if !name.is_empty() && name != backend {
                        span { class: "text-xs text-muted-foreground", "{name}" }
                    }
                }
            }
            TableCell { class: "px-3 py-2 tabular-nums [overflow-wrap:anywhere]",
                if let Some(performance) = performance {
                    span {
                        class: if error.is_some() { "text-xs text-destructive" },
                        title: (error.is_none() && result["test_stream"] == "embedded sample repeated").then(|| tr("Repeated test clip")),
                        "{performance}"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lists_encoders_decoders_and_matches_performance_to_each_backend() {
        let diagnostics = json!({"backends": [
            {"codec":"H264", "operation":"encode", "name":"h264_vaapi", "backend":"VA-API", "hardware":true, "available":true},
            {"codec":"H264", "operation":"decode", "name":"h264", "backend":"VA-API", "hardware":true, "available":true},
            {"codec":"H264", "operation":"decode", "name":"h264", "backend":"NVIDIA NVENC/NVDEC", "hardware":true, "available":true},
            {"codec":"VP8", "operation":"encode", "name":"libvpx", "backend":"libvpx", "hardware":false, "available":true}
        ]});
        let benchmark = json!({"ok":true, "results": [
            {"codec":"H264", "operation":"decode", "name":"h264", "backend":"VA-API", "hardware":true, "frames":24, "fps":120.0, "duration_ms":200.0},
            {"codec":"VP8", "operation":"encode", "name":"libvpx", "backend":"libvpx", "hardware":false, "error":"Test encoder error"}
        ]});
        let backends = diagnostics["backends"].as_array().unwrap();
        let (encode, unsupported) = codec_rows(backends, &benchmark, "encode");
        let (decode, _) = codec_rows(backends, &benchmark, "decode");
        assert!(encode[0]["performance"].is_null());
        assert_eq!(decode[0]["performance"]["fps"], 120.0);
        assert!(decode[1]["performance"].is_null());
        assert_eq!(unsupported, ["H265", "VP9", "AV1"]);
        assert_eq!(encode[1]["performance"]["error"], "Test encoder error");
    }

    fn rendered_text(initial: CodecUiState) -> String {
        fn fixture(initial: CodecUiState) -> Element {
            let state = use_signal_sync(|| initial);
            rsx! { CodecDiagnostics { state } }
        }
        VirtualDom::new_with_props(fixture, initial)
            .rebuild_to_vec()
            .edits
            .iter()
            .filter_map(|edit| match edit {
                dioxus::core::Mutation::CreateTextNode { value, .. } => Some(value.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn renders_compact_codec_and_benchmark_results() {
        let text = rendered_text(CodecUiState {
            diagnostics: Arc::from(
                r#"{"enabled":true,"backends":[{"codec":"H264","operation":"decode","name":"h264","backend":"VA-API","hardware":true,"available":true},{"codec":"H264","operation":"decode","name":"h264","backend":"NVDEC","hardware":true,"available":true},{"codec":"VP8","operation":"decode","name":"libvpx","backend":"libvpx","hardware":false,"available":true}]}"#,
            ),
            benchmark: Arc::from(
                r#"{"ok":true,"results":[{"codec":"H264","operation":"decode","name":"h264","backend":"VA-API","hardware":true,"frames":24,"fps":120.0,"duration_ms":200.0},{"codec":"H264","operation":"decode","name":"h264","backend":"NVDEC","hardware":true,"error":"Cannot create decoder"}]}"#,
            ),
            ..Default::default()
        });
        for expected in [
            "Encoders",
            "Decoders",
            "VA-API",
            "Hardware",
            "Software",
            "Unsupported",
            "120.0 FPS · 8.33 ms/frame",
            "Cannot create decoder",
            "H265, VP9, AV1",
        ] {
            assert!(text.contains(expected), "Missing {expected}: {text}");
        }
        for redundant in ["Platform:", "Peak throughput:", "Not tested", "—"] {
            assert!(!text.contains(redundant), "Unexpected {redundant}: {text}");
        }
        assert_eq!(text.lines().filter(|label| *label == "Support").count(), 1);
        assert_eq!(text.lines().filter(|label| *label == "Backend").count(), 1);
    }

    #[test]
    fn does_not_label_unknown_codec_support_as_unsupported() {
        for (loading, diagnostics, expected) in [
            (true, r#"{"backends":[]}"#, "Detecting codec backends..."),
            (
                false,
                r#"{"ok":false,"error":"Detection failed","backends":[]}"#,
                "Detection failed",
            ),
        ] {
            let text = rendered_text(CodecUiState {
                diagnostics: Arc::from(diagnostics),
                loading,
                ..Default::default()
            });
            assert!(text.contains(expected), "Missing {expected}: {text}");
            assert!(!text.contains("Unsupported"), "Unexpected label: {text}");
        }
    }
}
