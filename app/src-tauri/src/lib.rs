use rusqlite::Connection;
use serde::Serialize;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

mod ws_server;
mod db;
mod habitat;
mod encounter;

pub struct AppState {
    db: Arc<Mutex<Connection>>,
}

// ── Tauri commands ──────────────────────────────────────────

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

            app.manage(AppState {
                db: Arc::new(Mutex::new(conn)),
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

            // Start WebSocket server
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = ws_server::start_websocket_server(app_handle).await {
                    eprintln!("WebSocket server error: {}", e);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
