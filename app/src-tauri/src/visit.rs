use tauri::{AppHandle, Emitter, Manager};
use crate::AppState;
use crate::db;
use crate::habitat;
use crate::encounter;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

pub async fn process_visit(
    hostname: &str,
    timestamp: i64,
    app_handle: &AppHandle,
) -> Result<bool, BoxError> {
    let state = app_handle.state::<AppState>();
    let db_arc = state.db.clone();

    let last_spawn = tokio::task::spawn_blocking({
        let hostname = hostname.to_string();
        let db_arc = db_arc.clone();
        move || {
            let db = db_arc.lock().unwrap();
            db::get_last_spawn_time(&db, &hostname)
        }
    }).await??;

    if !encounter::should_spawn(hostname, last_spawn, timestamp) {
        return Ok(false);
    }

    let all_species = tokio::task::spawn_blocking({
        let db_arc = db_arc.clone();
        move || {
            let db = db_arc.lock().unwrap();
            db::get_all_species(&db)
        }
    }).await??;

    if all_species.is_empty() {
        return Ok(false);
    }

    let pool_json = tokio::task::spawn_blocking({
        let hostname = hostname.to_string();
        let db_arc = db_arc.clone();
        move || {
            let db = db_arc.lock().unwrap();
            db::get_cached_pool(&db, &hostname)
        }
    }).await??;

    let pool_species_ids: Vec<String> = if let Some(json) = pool_json {
        serde_json::from_str(&json).unwrap_or_else(|_| {
            habitat::hostname_to_pool(hostname, &all_species)
        })
    } else {
        let pool = habitat::hostname_to_pool(hostname, &all_species);
        let pool_json = serde_json::to_string(&pool)?;

        tokio::task::spawn_blocking({
            let hostname = hostname.to_string();
            let db_arc = db_arc.clone();
            move || {
                let db = db_arc.lock().unwrap();
                db::cache_pool(&db, &hostname, &pool_json, timestamp)
            }
        }).await??;

        pool
    };

    let pool_species: Vec<db::Species> = pool_species_ids
        .iter()
        .filter_map(|id| all_species.iter().find(|s| s.id == *id).cloned())
        .collect();

    let encountered_species = encounter::roll_encounter(&pool_species)
        .unwrap_or_else(|| all_species[0].clone());

    let payload = serde_json::json!({
        "species_id": encountered_species.id,
        "name": encountered_species.name,
        "rarity": encountered_species.rarity,
        "asset_dir": encountered_species.asset_dir,
        "hostname": hostname,
        "ts": timestamp
    });

    app_handle.emit("encounter:new", payload).unwrap_or_else(|e| {
        eprintln!("Failed to emit encounter:new event: {}", e);
    });

    tokio::task::spawn_blocking({
        let hostname = hostname.to_string();
        let db_arc = db_arc.clone();
        move || {
            let db = db_arc.lock().unwrap();
            db::set_last_spawn_time(&db, &hostname, timestamp)
        }
    }).await??;

    println!("Encounter triggered for {}: {}", hostname, encountered_species.id);
    Ok(true)
}
