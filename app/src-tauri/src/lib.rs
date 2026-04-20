use rusqlite::Connection;
use serde::Serialize;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{TrayIconBuilder, TrayIconEvent, MouseButton};

mod ws_server;
mod db;
mod habitat;
mod encounter;
mod visit;
mod proxy_server;
mod system_proxy;
mod native_overlay;

pub struct AppState {
    db: Arc<Mutex<Connection>>,
    proxy_service: std::sync::Mutex<Option<String>>,
    data_dir: std::path::PathBuf,
}

// ── Tauri commands ──────────────────────────────────────────

#[tauri::command]
fn get_cursor_position(app: tauri::AppHandle) -> Result<(f64, f64), String> {
    use tauri::Manager;
    if let Some(win) = app.get_webview_window("main") {
        let pos = win.cursor_position().map_err(|e| e.to_string())?;
        Ok((pos.x, pos.y))
    } else {
        Err("no window".into())
    }
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn debug_log(source: String, msg: String) {
    println!("[JS:{}] {}", source, msg);
}

#[tauri::command]
fn get_all_species(state: State<AppState>) -> Result<Vec<db::Species>, String> {
    let db = state.db.lock().unwrap();
    db::get_all_species(&db).map_err(|e| e.to_string())
}

#[derive(Debug, Serialize)]
pub struct CatchResult {
    pub success: bool,
    pub instance_id: Option<i64>,
}

#[tauri::command]
fn attempt_catch(
    species_id: String,
    hostname: String,
    state: State<AppState>,
) -> Result<CatchResult, String> {
    let db = state.db.lock().unwrap();
    let species = db::get_all_species(&db)
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|s| s.id == species_id)
        .ok_or_else(|| format!("Unknown species: {}", species_id))?;

    let success = encounter::roll_catch(&species.rarity);
    if success {
        let ts = encounter::current_timestamp();
        let instance_id = db::insert_sprite_instance(&db, &species_id, &hostname, ts)
            .map_err(|e| e.to_string())?;
        Ok(CatchResult {
            success: true,
            instance_id: Some(instance_id),
        })
    } else {
        Ok(CatchResult {
            success: false,
            instance_id: None,
        })
    }
}

#[tauri::command]
fn get_all_instances(state: State<AppState>) -> Result<Vec<db::SpriteInstance>, String> {
    let db = state.db.lock().unwrap();
    db::get_all_instances(&db).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_companion(instance_id: i64, app: tauri::AppHandle, state: State<AppState>) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db::set_companion(&db, instance_id).map_err(|e| e.to_string())?;
    let companion = db::get_companion(&db).map_err(|e| e.to_string())?;
    drop(db);
    app.emit("companion:changed", companion).unwrap_or_default();
    Ok(())
}

#[tauri::command]
fn get_companion(state: State<AppState>) -> Result<Option<db::SpriteInstance>, String> {
    let db = state.db.lock().unwrap();
    db::get_companion(&db).map_err(|e| e.to_string())
}

// ── App setup ───────────────────────────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            greet,
            debug_log,
            get_all_species,
            attempt_catch,
            get_all_instances,
            set_companion,
            get_companion,
            get_cursor_position,
            native_overlay::overlay_show,
            native_overlay::overlay_hide,
            native_overlay::overlay_set_position,
        ])
        .setup(|app| {
            let data_dir = app
                .path()
                .app_local_data_dir()
                .expect("Failed to get local data directory");
            let conn = db::init_db(&data_dir).expect("Failed to initialize database");

            const SPECIES_JSON: &str = include_str!("../resources/species.json");
            db::load_species_from_str(&conn, SPECIES_JSON)
                .expect("Failed to load species data");
            println!("Species data loaded (embedded)");

            // Clean up stale proxy from previous crash
            system_proxy::cleanup_stale_proxy(&data_dir);

            // Set up system proxy
            let proxy_service = if let Some(service) = system_proxy::detect_network_service() {
                match system_proxy::enable_system_proxy(&service, 17346) {
                    Ok(()) => {
                        let _ = system_proxy::save_proxy_state(&data_dir, &service);
                        Some(service)
                    }
                    Err(e) => {
                        eprintln!("[proxy] Failed to enable system proxy: {}", e);
                        None
                    }
                }
            } else {
                eprintln!("[proxy] No active network service found, proxy not enabled");
                None
            };

            // Signal handler: restore proxy on SIGINT/SIGTERM even if force-killed
            {
                let cleanup_dir = data_dir.clone();
                let cleanup_service = proxy_service.clone();
                ctrlc::set_handler(move || {
                    if let Some(ref service) = cleanup_service {
                        let _ = system_proxy::disable_system_proxy(service);
                    }
                    system_proxy::remove_state_file(&cleanup_dir);
                    std::process::exit(0);
                }).ok();
            }

            app.manage(AppState {
                db: Arc::new(Mutex::new(conn)),
                proxy_service: std::sync::Mutex::new(proxy_service),
                data_dir: data_dir.clone(),
            });

            let windows = app.webview_windows();
            println!("Webview windows at startup ({}):", windows.len());
            for (label, _) in windows.iter() {
                println!("  - {}", label);
            }

            // Global shortcut: Cmd+Shift+P → toggle collection window
            let shortcut: Shortcut = "CmdOrCtrl+Shift+P".parse().unwrap();
            let handle = app.handle().clone();
            app.global_shortcut().on_shortcut(shortcut, move |_app, _shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    println!("[shortcut] Cmd+Shift+P pressed");
                    match handle.get_webview_window("collection") {
                        Some(win) => {
                            let visible = win.is_visible().unwrap_or(false);
                            println!("[shortcut] collection visible={}", visible);
                            if visible {
                                let _ = win.hide();
                                println!("[shortcut] → hidden");
                            } else {
                                let _ = win.show();
                                let _ = win.set_focus();
                                let _ = handle.emit("collection:refresh", ());
                                println!("[shortcut] → shown + focused");
                            }
                        }
                        None => {
                            println!("[shortcut] collection window NOT FOUND");
                        }
                    }
                }
            })?;
            println!("Global shortcut Cmd+Shift+P registered");

            app.manage(native_overlay::OverlayPanels::new());

            #[cfg(target_os = "macos")]
            {
                let panels = app.state::<native_overlay::OverlayPanels>();
                if let Some(w) = app.get_webview_window("encounter") {
                    panels.convert_window("encounter", &w);
                }
                if let Some(w) = app.get_webview_window("pet") {
                    panels.convert_window("pet", &w);
                }
            }

            // Prevent collection window close from destroying it — just hide.
            if let Some(collection_win) = app.get_webview_window("collection") {
                let win_handle = collection_win.clone();
                collection_win.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = win_handle.hide();
                    }
                });
            }

            // System tray icon
            let open_item = MenuItem::with_id(app, "open", "打开仓库", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    match event.id.as_ref() {
                        "open" => {
                            if let Some(win) = app.get_webview_window("collection") {
                                let visible = win.is_visible().unwrap_or(false);
                                if visible {
                                    let _ = win.hide();
                                } else {
                                    let _ = win.show();
                                    let _ = win.set_focus();
                                    let _ = app.emit("collection:refresh", ());
                                }
                            }
                        }
                        "quit" => {
                            let state = app.state::<AppState>();
                            if let Some(service) = state.proxy_service.lock().unwrap().as_ref() {
                                let _ = system_proxy::disable_system_proxy(service);
                            }
                            system_proxy::remove_state_file(&state.data_dir);
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(win) = app.get_webview_window("collection") {
                            let visible = win.is_visible().unwrap_or(false);
                            if visible {
                                let _ = win.hide();
                            } else {
                                let _ = win.show();
                                let _ = win.set_focus();
                                let _ = app.emit("collection:refresh", ());
                            }
                        }
                    }
                })
                .build(app)?;
            println!("System tray initialized");

            // Start WebSocket server
            let ws_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = ws_server::start_websocket_server(ws_handle).await {
                    eprintln!("WebSocket server error: {}", e);
                }
            });

            // Start HTTP proxy server
            let proxy_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = proxy_server::start_proxy_server(proxy_handle).await {
                    eprintln!("Proxy server error: {}", e);
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Exit = event {
                let state = app_handle.state::<AppState>();
                if let Some(service) = state.proxy_service.lock().unwrap().as_ref() {
                    let _ = system_proxy::disable_system_proxy(service);
                }
                system_proxy::remove_state_file(&state.data_dir);
            }
        });
}
