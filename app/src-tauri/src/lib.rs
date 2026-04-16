// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use rusqlite::Connection;
use serde::Serialize;
use std::sync::{Arc, Mutex};
use tauri::{Manager, State};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn get_all_species(state: State<AppState>) -> Result<Vec<crate::db::Species>, String> {
    let db = state.db.lock().unwrap();
    db::get_all_species(&db).map_err(|e| e.to_string())
}

#[tauri::command]
fn debug_log(source: String, msg: String) {
    println!("[JS:{}] {}", source, msg);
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

mod ws_server;
mod db;
mod habitat;
mod encounter;

// Struct to hold database connection in Tauri state
pub struct AppState {
    db: Arc<Mutex<Connection>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, get_all_species, attempt_catch, debug_log])
        .setup(|app| {
            // Initialize database in the app's local data directory
            let data_dir = app
                .path()
                .app_local_data_dir()
                .expect("Failed to get local data directory");
            let conn = db::init_db(&data_dir).expect("Failed to initialize database");

            // Species JSON is embedded at compile time, no runtime file lookup needed.
            const SPECIES_JSON: &str = include_str!("../resources/species.json");
            db::load_species_from_str(&conn, SPECIES_JSON)
                .expect("Failed to load species data");
            println!("Species data loaded (embedded)");

            // Store database connection in app state
            app.manage(AppState {
                db: Arc::new(Mutex::new(conn)),
            });

            // Diagnostic: enumerate webview windows created from config.
            let windows = app.webview_windows();
            println!("Webview windows at startup ({}):", windows.len());
            for (label, _) in windows.iter() {
                println!("  - {}", label);
            }

            // Start WebSocket server in a separate async task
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
