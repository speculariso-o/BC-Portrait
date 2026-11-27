// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::{
    fs,
    net::{TcpListener, ToSocketAddrs},
    path::PathBuf,
    thread,
};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_window_state::StateFlags;

const FRAME_PREFIX: &str = "data:image/png;base64,";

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
        .title("BC Portrait 設定")
        .inner_size(360.0, 150.0)
        .resizable(false)
        .build()
    {
        let _ = win.set_focus();
    }
}

fn build_tray(app: &AppHandle, cfg: &Config) -> tauri::Result<()> {
    let top = CheckMenuItem::with_id(app, "top", "置頂", true, cfg.layer == "top", None::<&str>)?;
    let bottom = CheckMenuItem::with_id(app, "bottom", "置底", true, cfg.layer == "bottom", None::<&str>)?;
    let through = CheckMenuItem::with_id(app, "through", "滑鼠穿透", true, false, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &top,
            &bottom,
            &through,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "toggle", "顯示/隱藏", true, None::<&str>)?,
            &MenuItem::with_id(app, "settings", "設定…", true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", "結束", true, None::<&str>)?,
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

/// WebSocket server: forwards PNG data-URL frames from the userscript to the portrait window.
fn serve(app: AppHandle, addr: String) {
    let listener = match TcpListener::bind(&addr) {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("listen on {addr} failed: {e}");
            if let Some(tray) = app.tray_by_id("main") {
                let _ = tray.set_tooltip(Some(format!("監聽失敗 {addr}: {e}")));
            }
            return;
        }
    };
    for stream in listener.incoming().flatten() {
        let app = app.clone();
        thread::spawn(move || {
            let Ok(mut ws) = tungstenite::accept(stream) else { return };
            // ponytail: base64 PNG frames ride the JSON event IPC; switch to binary + a custom URI scheme if animation lags
            while let Ok(msg) = ws.read() {
                // Anyone can connect to this port, so only image data URLs reach the webview.
                if let tungstenite::Message::Text(text) = msg {
                    if text.starts_with(FRAME_PREFIX) {
                        let _ = app.emit_to("main", "frame", text.as_str());
                    }
                }
            }
        });
    }
}

#[tauri::command]
fn get_addr(app: AppHandle) -> String {
    load(&app).addr
}

#[tauri::command]
fn set_addr(app: AppHandle, addr: String) -> Result<(), String> {
    let addr = addr.trim().to_string();
    addr.to_socket_addrs().map_err(|e| format!("無效的位址 {addr}: {e}"))?;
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
        .invoke_handler(tauri::generate_handler![get_addr, set_addr])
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
