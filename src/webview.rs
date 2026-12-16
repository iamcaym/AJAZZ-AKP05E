//! Окно конфигурации: страница Vue в WebView2.
//! Цикл устройства, трей и протокол панели живут снаружи и не меняются.

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use akp_core::config::{self, Config};
use akp_core::Shared;
use anyhow::{anyhow, Result};
use include_dir::{include_dir, Dir};
use serde::Deserialize;
use serde_json::{json, Value};
use tao::dpi::{LogicalSize, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::WindowExtWindows;
use tao::window::WindowBuilder;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{SetForegroundWindow, ShowWindow, SW_RESTORE};
use wry::http::Response;
use wry::WebViewBuilder;

static DIST: Dir = include_dir!("$CARGO_MANIFEST_DIR/web/dist");

/// Заголовок совпадает с поиском уже запущенного окна.
const WINDOW_TITLE: &str = "AKP Deck — конфигурация";

enum HostEvent {
    Ipc(String),
    Reply(String),
    Wake,
    Resume,
}

#[derive(Deserialize)]
struct Cmd {
    id: u64,
    op: String,
    #[serde(default)]
    config: Option<Value>,
    #[serde(default)]
    active_page: Option<usize>,
    #[serde(default)]
    url: Option<String>,
}

pub fn run(shared: Arc<Mutex<Shared>>, stop: Arc<AtomicBool>, device: JoinHandle<()>) -> Result<()> {
    let mut device = Some(device);
    let event_loop = EventLoopBuilder::<HostEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let ipc_proxy = proxy.clone();
    crate::tray::set_wake(move || {
        let _ = proxy.send_event(HostEvent::Wake);
    });
    watch_resume(event_loop.create_proxy());
    let reply_proxy = event_loop.create_proxy();

    let window = match WindowBuilder::new()
        .with_title(WINDOW_TITLE)
        .with_inner_size(LogicalSize::new(1240.0, 860.0))
        .with_min_inner_size(LogicalSize::new(1000.0, 680.0))
        .build(&event_loop)
    {
        Ok(window) => window,
        Err(error) => {
            finish(&stop, &mut device);
            return Err(anyhow!("окно: {error}"));
        }
    };

    let webview = match build_view(&window, ipc_proxy, Arc::clone(&shared)) {
        Ok(webview) => webview,
        Err(error) => {
            finish(&stop, &mut device);
            return Err(error);
        }
    };

    let shared_loop = Arc::clone(&shared);
    let mut restore_size: Option<PhysicalSize<u32>> = None;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                let hide = lock(&shared_loop).hide_to_tray;
                if hide {
                    window.set_visible(false);
                } else if device.is_some() {
                    finish(&stop, &mut device);
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(HostEvent::Ipc(body)) => {
                if crate::update::is_check(&body) {
                    let proxy = reply_proxy.clone();
                    let request = body.clone();
                    std::thread::spawn(move || {
                        let answer = crate::update::check_body(&request);
                        let _ = proxy.send_event(HostEvent::Reply(answer));
                    });
                } else {
                    let answer = dispatch(&shared_loop, &body);
                    answer_script(&webview, &answer);
                }
            }
            Event::UserEvent(HostEvent::Reply(body)) => {
                if let Ok(value) = serde_json::from_str::<Value>(&body) {
                    answer_script(&webview, &value);
                }
            }
            Event::UserEvent(HostEvent::Resume) => {
                let size = window.inner_size();
                if size.width > 0 && size.height > 0 {
                    restore_size = Some(size);
                    window.set_inner_size(PhysicalSize::new(size.width + 1, size.height));
                }
            }
            Event::UserEvent(HostEvent::Wake) | Event::NewEvents(_) => {
                if let Some(size) = restore_size.take() {
                    window.set_inner_size(size);
                }
                let (show, quit) = {
                    let mut state = lock(&shared_loop);
                    (std::mem::take(&mut state.tray_show), std::mem::take(&mut state.tray_quit))
                };
                if quit && device.is_some() {
                    finish(&stop, &mut device);
                    *control_flow = ControlFlow::Exit;
                } else if show {
                    reveal(&window);
                }
            }
            _ => {}
        }
    });
}

/// После сна WebView2 часто остаётся пустым, пока окно не сменит размер.
fn watch_resume(proxy: tao::event_loop::EventLoopProxy<HostEvent>) {
    std::thread::spawn(move || loop {
        let before = SystemTime::now();
        std::thread::sleep(Duration::from_secs(2));
        let gap = SystemTime::now().duration_since(before).unwrap_or_default();
        if gap > Duration::from_secs(8) {
            let _ = proxy.send_event(HostEvent::Resume);
        }
    });
}

fn build_view(
    window: &tao::window::Window,
    proxy: tao::event_loop::EventLoopProxy<HostEvent>,
    shared: Arc<Mutex<Shared>>,
) -> Result<wry::WebView> {
    let mut builder = WebViewBuilder::new()
        .with_background_color((0, 0, 0, 255))
        .with_ipc_handler(move |request| {
            let _ = proxy.send_event(HostEvent::Ipc(request.into_body()));
        })
        .with_custom_protocol("akp".into(), move |_id, request| asset_response(&shared, &request));
    let url = std::env::var("AKPDECK_WEB").unwrap_or_else(|_| "akp://localhost/index.html".into());
    builder = builder.with_url(url);
    builder.build(window).map_err(|error| anyhow!("webview: {error}"))
}

fn finish(stop: &AtomicBool, device: &mut Option<JoinHandle<()>>) {
    crate::tray::stop();
    stop.store(true, Ordering::SeqCst);
    if let Some(handle) = device.take() {
        let _ = handle.join();
    }
}

fn reveal(window: &tao::window::Window) {
    window.set_minimized(false);
    window.set_visible(true);
    window.set_focus();
    let hwnd = HWND(window.hwnd() as *mut core::ffi::c_void);
    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
    }
}

fn lock(shared: &Arc<Mutex<Shared>>) -> std::sync::MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn answer_script(webview: &wry::WebView, payload: &Value) {
    let mut body = serde_json::to_string(payload).unwrap_or_else(|_| "{}".into());
    body = body.replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
    let _ = webview.evaluate_script(&format!("window.__akpApply&&window.__akpApply({body})"));
}

fn dispatch(shared: &Arc<Mutex<Shared>>, body: &str) -> Value {
    let cmd: Cmd = match serde_json::from_str(body) {
        Ok(cmd) => cmd,
        Err(error) => return json!({ "id": 0, "ok": false, "error": error.to_string() }),
    };
    if cmd.op == "open" {
        return crate::update::open_release(cmd.id, cmd.url.as_deref());
    }
    let result = match cmd.op.as_str() {
        "state" => Ok(snapshot(shared, true)),
        "tick" => Ok(snapshot(shared, false)),
        "save" => save_cmd(shared, cmd.config, cmd.active_page),
        "reset" => commit(shared, Config::default(), Some(0)),
        other => Err(format!("неизвестная команда: {other}")),
    };
    match result {
        Ok(state) => json!({ "id": cmd.id, "ok": true, "state": state }),
        Err(error) => json!({ "id": cmd.id, "ok": false, "error": error, "state": snapshot(shared, true) }),
    }
}

fn save_cmd(shared: &Arc<Mutex<Shared>>, config: Option<Value>, active_page: Option<usize>) -> Result<Value, String> {
    let value = config.ok_or_else(|| "нет конфигурации".to_string())?;
    let mut cfg: Config = serde_json::from_value(value).map_err(|error| format!("конфиг: {error}"))?;
    cfg.migrate();
    let previous = lock(shared).config.app.autostart;
    let mut autostart_error = None;
    if cfg.app.autostart != previous {
        if let Err(error) = crate::autostart::apply(cfg.app.autostart) {
            cfg.app.autostart = previous;
            autostart_error = Some(error);
        }
    }
    let state = commit(shared, cfg, active_page)?;
    if let Some(error) = autostart_error {
        return Err(error);
    }
    Ok(state)
}

fn commit(
    shared: &Arc<Mutex<Shared>>,
    cfg: Config,
    active_page: Option<usize>,
) -> Result<Value, String> {
    config::try_save(&cfg).map_err(|error| format!("Не удалось сохранить настройки: {error}"))?;
    let mut state = lock(shared);
    let page = active_page.unwrap_or(state.active_page);
    let page = page.min(cfg.active_pages().len().saturating_sub(1));
    state.config = cfg;
    state.active_scene = state.config.active_scene;
    state.active_page = page;
    state.config_revision = state.config_revision.wrapping_add(1);
    state.config_error = None;
    state.push_log("конфигурация применена".to_string());
    Ok(view(&state, true))
}

fn snapshot(shared: &Arc<Mutex<Shared>>, with_config: bool) -> Value {
    let faces = crate::faces::refresh(shared);
    let mut body = view(&lock(shared), with_config);
    body["faces"] = faces;
    body
}

fn view(state: &Shared, with_config: bool) -> Value {
    let mut body = json!({
        "active_page": state.active_page,
        "status": state.status,
        "config_error": state.config_error,
        "revision": state.config_revision,
        "sessions": sessions_json(state),
        "mixers": serde_json::to_value(&state.config.audio.mixers).unwrap_or(Value::Null),
        "batteries": batteries_json(state),
        "version": crate::update::VERSION,
    });
    if with_config {
        body["config"] = serde_json::to_value(&state.config).unwrap_or(Value::Null);
    }
    body
}

fn sessions_json(state: &Shared) -> Value {
    let Ok(audio) = state.audio.lock() else {
        return Value::Array(Vec::new());
    };
    Value::Array(
        audio
            .sessions
            .iter()
            .map(|session| {
                json!({
                    "app": session.app,
                    "name": session.name,
                    "exe_path": session.exe_path,
                })
            })
            .collect(),
    )
}

fn batteries_json(state: &Shared) -> Value {
    let Some(snapshot) = &state.snapshot else {
        return Value::Array(Vec::new());
    };
    Value::Array(
        snapshot
            .batteries
            .iter()
            .map(|device| {
                json!({
                    "id": device.id,
                    "name": device.name,
                    "kind": match device.kind {
                        akp_core::BatteryKind::Mouse => "mouse",
                        akp_core::BatteryKind::Controller => "controller",
                        akp_core::BatteryKind::Bluetooth => "bluetooth",
                    },
                    "percent": device.percent,
                    "charging": device.charging,
                })
            })
            .collect(),
    )
}

fn asset_response(shared: &Arc<Mutex<Shared>>, request: &wry::http::Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let path = request.uri().path();
    if let Some(bytes) = mixer_png(shared, path).or_else(|| face_png(path)) {
        return Response::builder()
            .status(200)
            .header("Content-Type", "image/png")
            .header("Cache-Control", "no-cache")
            .body(Cow::Owned(bytes))
            .unwrap_or_else(|_| empty(500));
    }
    let Some(path) = safe_path(path) else {
        return empty(404);
    };
    let Some(bytes) = DIST.get_file(path).map(|file| file.contents()) else {
        return empty(404);
    };
    Response::builder()
        .status(200)
        .header("Content-Type", mime(path))
        .body(Cow::Borrowed(bytes))
        .unwrap_or_else(|_| empty(500))
}

fn mixer_png(shared: &Arc<Mutex<Shared>>, path: &str) -> Option<Vec<u8>> {
    let mut parts = path.trim_start_matches('/').split('/');
    if parts.next() != Some("icon") {
        return None;
    }
    let app = decode_part(parts.next()?);
    if parts.next().is_some() || app.is_empty() {
        return None;
    }
    let state = lock(shared);
    crate::audio::icon_png(&state.audio, &app)
}

fn decode_part(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(value) = u8::from_str_radix(std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap_or(""), 16) {
                out.push(value);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}

fn face_png(path: &str) -> Option<Vec<u8>> {
    let mut parts = path.trim_start_matches('/').split('/');
    if parts.next() != Some("face") {
        return None;
    }
    let kind = parts.next()?;
    let index: usize = parts.next()?.parse().ok()?;
    if index == 0 {
        return None;
    }
    crate::faces::png(kind, index - 1)
}

fn safe_path(path: &str) -> Option<&str> {
    let path = path.trim_start_matches('/');
    if path.is_empty() {
        return Some("index.html");
    }
    if path.contains("..") || path.contains('\\') {
        return None;
    }
    Some(path)
}

fn mime(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("json") | Some("map") => "application/json",
        Some("png") => "image/png",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn empty(status: u16) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(status)
        .body(Cow::Borrowed(&[][..]))
        .unwrap_or_else(|_| Response::new(Cow::Borrowed(&[][..])))
}
