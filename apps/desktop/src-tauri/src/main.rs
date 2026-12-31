// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;

use i18n::{t, Strings};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    net::{TcpListener, ToSocketAddrs},
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed},
        Arc, OnceLock,
    },
    thread,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_window_state::StateFlags;

const FRAME_PREFIX: &str = "data:image/png;base64,";
/// Sent by a tab when the player focuses it; from then on only that tab's frames are shown.
const FOCUS: &str = "focus";

// Server status for the info tab (one server per app).
static TABS: AtomicUsize = AtomicUsize::new(0);
static LAST_FRAME_MS: AtomicU64 = AtomicU64::new(0); // unix ms, 0 = none yet
static LISTEN_ERROR: OnceLock<String> = OnceLock::new();

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Config {
    /// Address the WebSocket server listens on.
    addr: String,
    /// "top" | "bottom" | "normal"
    layer: String,
}

impl Default for Config {
    fn default() -> Self {
        Self { addr: "127.0.0.1:47321".into(), layer: "top".into() }
    }
}

fn config_path(app: &AppHandle) -> PathBuf {
    app.path().app_config_dir().expect("no app config dir").join("config.json")
}

fn load(app: &AppHandle) -> Config {
    fs::read(config_path(app))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save(app: &AppHandle, cfg: &Config) -> Result<(), String> {
    let path = config_path(app);
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(path, serde_json::to_vec_pretty(cfg).unwrap()).map_err(|e| e.to_string())
}

fn apply_layer(app: &AppHandle, layer: &str) {
    let Some(win) = app.get_webview_window("main") else { return };
    // Clear both first: on macOS both set the same window level.
    let _ = win.set_always_on_top(false);
    let _ = win.set_always_on_bottom(false);
    let _ = match layer {
        "top" => win.set_always_on_top(true),
        "bottom" => win.set_always_on_bottom(true),
        _ => Ok(()),
    };
}

fn open_settings(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("settings") {
        let _ = win.set_focus();
        return;
    }
    if let Ok(win) = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("BC Portrait")
        .inner_size(360.0, 190.0)
        .resizable(false)
        .build()
    {
        let _ = win.set_focus();
    }
}

fn build_tray(app: &AppHandle, cfg: &Config) -> tauri::Result<()> {
    let top = CheckMenuItem::with_id(app, "top", t().top, true, cfg.layer == "top", None::<&str>)?;
    let bottom = CheckMenuItem::with_id(app, "bottom", t().bottom, true, cfg.layer == "bottom", None::<&str>)?;
    let through = CheckMenuItem::with_id(app, "through", t().through, true, false, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &top,
            &bottom,
            &through,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "toggle", t().toggle, true, None::<&str>)?,
            &MenuItem::with_id(app, "settings", t().open_settings, true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", t().quit, true, None::<&str>)?,
        ],
    )?;

    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().unwrap().clone())
        .icon_as_template(true)
        .tooltip(format!("BC Portrait — {}", cfg.addr))
        .menu(&menu)
        .on_menu_event(move |app, event| {
            let Some(win) = app.get_webview_window("main") else { return };
            match event.id.as_ref() {
                id @ ("top" | "bottom") => {
                    // The clicked item already toggled itself; keep the pair mutually exclusive.
                    let (this, other) = if id == "top" { (&top, &bottom) } else { (&bottom, &top) };
                    let layer = if this.is_checked().unwrap_or(false) { id } else { "normal" };
                    let _ = other.set_checked(false);
                    apply_layer(app, layer);
                    let mut cfg = load(app);
                    cfg.layer = layer.into();
                    let _ = save(app, &cfg);
                }
                "through" => {
                    let _ = win.set_ignore_cursor_events(through.is_checked().unwrap_or(false));
                }
                "toggle" => {
                    let _ = if win.is_visible().unwrap_or(true) { win.hide() } else { win.show() };
                }
                "settings" => open_settings(app),
                "quit" => app.exit(0),
                _ => {}
            }
        })
        .build(app)?;
    Ok(())
}

/// WebSocket server for the userscript; frames go to the portrait window.
fn serve(app: AppHandle, addr: String) {
    match TcpListener::bind(&addr) {
        Ok(listener) => forward_frames(listener, move |frame| {
            let _ = app.emit_to("main", "frame", frame);
        }),
        Err(e) => {
            eprintln!("listen on {addr} failed: {e}");
            let _ = LISTEN_ERROR.set(e.to_string());
            if let Some(tray) = app.tray_by_id("main") {
                let _ = tray.set_tooltip(Some(format!("{} {addr}: {e}", t().listen_failed)));
            }
        }
    }
}

/// Passes PNG data-URL frames to `show`, but only from the tab the player focused last
/// (several tabs/accounts may be connected). Until any tab has focused, every tab is shown.
fn forward_frames(listener: TcpListener, show: impl Fn(&str) + Clone + Send + 'static) {
    let active = Arc::new(AtomicU64::new(0)); // connection id of the focused tab, 0 = none
    for (id, stream) in (1u64..).zip(listener.incoming()) {
        let Ok(stream) = stream else { continue };
        let (active, show) = (active.clone(), show.clone());
        TABS.fetch_add(1, Relaxed);
        thread::spawn(move || {
            if let Ok(mut ws) = tungstenite::accept(stream) {
                // ponytail: base64 PNG frames ride the JSON event IPC; switch to binary + a custom URI scheme if animation lags
                while let Ok(msg) = ws.read() {
                    let tungstenite::Message::Text(text) = msg else { continue };
                    if text.as_str() == FOCUS {
                        active.store(id, Relaxed);
                    } else if text.starts_with(FRAME_PREFIX) && [0, id].contains(&active.load(Relaxed)) {
                        // Anyone can connect to this port, so only image data URLs reach the webview.
                        LAST_FRAME_MS.store(now_ms(), Relaxed);
                        show(text.as_str());
                    }
                }
            }
            TABS.fetch_sub(1, Relaxed);
            // The focused tab is gone: show whichever tab sends next.
            let _ = active.compare_exchange(id, 0, Relaxed, Relaxed);
        });
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    version: String,
    addr: String,
    listen_error: Option<String>,
    tabs: usize,
    last_frame_ms: u64,
}

#[tauri::command]
fn get_info(app: AppHandle) -> Info {
    Info {
        version: app.package_info().version.to_string(),
        addr: load(&app).addr,
        listen_error: LISTEN_ERROR.get().cloned(),
        tabs: TABS.load(Relaxed),
        last_frame_ms: LAST_FRAME_MS.load(Relaxed),
    }
}

#[tauri::command]
fn get_strings() -> &'static Strings {
    t()
}

#[tauri::command]
fn get_addr(app: AppHandle) -> String {
    load(&app).addr
}

#[tauri::command]
fn set_addr(app: AppHandle, addr: String) -> Result<(), String> {
    let addr = addr.trim().to_string();
    addr.to_socket_addrs().map_err(|e| format!("{} {addr}: {e}", t().bad_addr))?;
    let mut cfg = load(&app);
    cfg.addr = addr;
    save(&app, &cfg)?;
    // ponytail: restart instead of hot-rebinding the listener
    app.restart();
}

fn main() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::POSITION | StateFlags::SIZE)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![get_strings, get_addr, set_addr, get_info])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let handle = app.handle().clone();
            let cfg = load(&handle);
            apply_layer(&handle, &cfg.layer);
            build_tray(&handle, &cfg)?;
            thread::spawn(move || serve(handle, cfg.addr));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running BC Portrait");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};
    use tungstenite::{connect, Message};

    #[test]
    fn only_the_last_focused_tab_is_shown() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || forward_frames(listener, move |f| tx.send(f.to_string()).unwrap()));
        let frame = |s: &str| Message::text(format!("{FRAME_PREFIX}{s}"));
        let next = || rx.recv_timeout(Duration::from_secs(2)).unwrap().replace(FRAME_PREFIX, "");

        let (mut a, _) = connect(&url).unwrap();
        let (mut b, _) = connect(&url).unwrap();
        assert_eq!(TABS.load(Relaxed), 2); // counted before the handshake completes

        a.send(frame("a1")).unwrap(); // nobody focused yet: shown
        assert_eq!(next(), "a1");
        assert!(LAST_FRAME_MS.load(Relaxed) > 0);

        b.send(Message::text(FOCUS)).unwrap();
        b.send(frame("b1")).unwrap(); // same connection, so focus is applied first
        assert_eq!(next(), "b1");
        a.send(frame("a2")).unwrap(); // a is no longer focused: dropped
        b.send(Message::text("not a frame")).unwrap(); // ignored
        b.send(frame("b2")).unwrap();
        assert_eq!(next(), "b2");

        a.send(Message::text(FOCUS)).unwrap();
        a.send(frame("a3")).unwrap();
        assert_eq!(next(), "a3");
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err(), "a2 must never be shown");
    }
}
