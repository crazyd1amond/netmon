use tauri::{AppHandle, Emitter, Manager};
use crate::AppState;
use crate::db;
use crate::habitat;
use crate::encounter;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::net::TcpListener;
use futures::{StreamExt, SinkExt};
use tokio_tungstenite::{tungstenite::Message, WebSocketStream};

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// WebSocket server message types
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
enum WsMessage {
    #[serde(rename = "hello")]
    Hello { client: String, version: String },
    #[serde(rename = "visit")]
    Visit { hostname: String, ts: Option<i64> },
}

/// Starts the WebSocket server on 127.0.0.1:17345
pub async fn start_websocket_server(app_handle: AppHandle) -> Result<(), BoxError> {
    let listener: tokio::net::TcpListener = TcpListener::bind("127.0.0.1:17345").await?;
    println!("WebSocket server listening on ws://127.0.0.1:17345");

    loop {
        let (stream, addr) = listener.accept().await?;
        println!("New connection from {}", addr);

        let app_handle_clone = app_handle.clone();

        tokio::spawn(async move {
            if let Err(e) = handle_connection(stream, app_handle_clone).await {
                eprintln!("Connection error: {}", e);
            }
        });
    }
}

/// Handle a single WebSocket connection
async fn handle_connection(
    stream: tokio::net::TcpStream,
    app_handle: AppHandle,
) -> Result<(), BoxError> {
    use tokio_tungstenite::accept_async;

    // Upgrade the TCP stream to a WebSocket stream
    let mut ws_stream: WebSocketStream<tokio::net::TcpStream> = accept_async(stream).await?;

    while let Some(msg) = ws_stream.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                println!("Received message: {}", text);

                // Parse the JSON message
                match serde_json::from_str::<WsMessage>(&text) {
                    Ok(WsMessage::Hello { client, version }) => {
                        println!("Hello from {} version {}", client, version);
                        // Send acknowledgment
                        let ack = serde_json::json!({ "type": "ack" });
                        ws_stream.send(Message::Text(ack.to_string())).await?;
                    }
                    Ok(WsMessage::Visit { hostname, ts }) => {
                        let timestamp = ts.unwrap_or_else(|| {
                            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
                        });
                        println!("Visit to {} at {}", hostname, timestamp);

                        // Process encounter logic
                        if let Err(e) = process_visit(&hostname, timestamp, &app_handle, &mut ws_stream).await {
                            eprintln!("Failed to process visit: {}", e);
                            let error = serde_json::json!({ "type": "error", "message": "Internal server error" });
                            ws_stream.send(Message::Text(error.to_string())).await?;
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to parse message: {}", e);
                        let error = serde_json::json!({ "type": "error", "message": "Invalid JSON" });
                        ws_stream.send(Message::Text(error.to_string())).await?;
                    }
                }
            }
            Ok(Message::Close(_)) => {
                println!("Client disconnected");
                break;
            }
            Ok(_) => {
                // Ignore binary/ping/pong messages
            }
            Err(e) => {
                eprintln!("WebSocket error: {}", e);
                break;
            }
        }
    }

    Ok(())
}

/// Process a visit message and trigger encounter logic
async fn process_visit(
    hostname: &str,
    timestamp: i64,
    app_handle: &AppHandle,
    ws_stream: &mut WebSocketStream<tokio::net::TcpStream>,
) -> Result<(), BoxError> {
    // Get app state and clone the Arc to the database
    let state = app_handle.state::<AppState>();
    let db_arc = state.db.clone();

    // Check cooldown
    let last_spawn = tokio::task::spawn_blocking({
        let hostname = hostname.to_string();
        let db_arc = db_arc.clone();
        move || {
            let db = db_arc.lock().unwrap();
            db::get_last_spawn_time(&db, &hostname)
        }
    }).await??;

    let should_spawn = encounter::should_spawn(hostname, last_spawn, timestamp);

    if !should_spawn {
        // Still send ack but not spawned
        let ack = serde_json::json!({ "type": "ack" });
        ws_stream.send(Message::Text(ack.to_string())).await?;
        return Ok(());
    }

    // Get all species
    let all_species = tokio::task::spawn_blocking({
        let db_arc = db_arc.clone();
        move || {
            let db = db_arc.lock().unwrap();
            db::get_all_species(&db)
        }
    }).await??;

    if all_species.is_empty() {
        eprintln!("No species available in database");
        let ack = serde_json::json!({ "type": "ack" });
        ws_stream.send(Message::Text(ack.to_string())).await?;
        return Ok(());
    }

    // Get or compute habitat pool
    let pool_json = tokio::task::spawn_blocking({
        let hostname = hostname.to_string();
        let db_arc = db_arc.clone();
        move || {
            let db = db_arc.lock().unwrap();
            db::get_cached_pool(&db, &hostname)
        }
    }).await??;

    let pool_species_ids: Vec<String> = if let Some(json) = pool_json {
        // Use cached pool
        serde_json::from_str(&json).unwrap_or_else(|_| {
            // Fallback to compute new pool if cache is invalid
            habitat::hostname_to_pool(&hostname, &all_species)
        })
    } else {
        // Compute new pool and cache it
        let pool = habitat::hostname_to_pool(&hostname, &all_species);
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

    // Convert species IDs to actual species objects
    let pool_species: Vec<db::Species> = pool_species_ids
        .iter()
        .filter_map(|id| all_species.iter().find(|s| s.id == *id).cloned())
        .collect();

    // Roll encounter
    let encountered_species = encounter::roll_encounter(&pool_species)
        .unwrap_or_else(|| all_species[0].clone());

    // Emit encounter:new event to frontend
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

    // Update cooldown
    tokio::task::spawn_blocking({
        let hostname = hostname.to_string();
        let db_arc = db_arc.clone();
        move || {
            let db = db_arc.lock().unwrap();
            db::set_last_spawn_time(&db, &hostname, timestamp)
        }
    }).await??;

    // Send spawned acknowledgment to extension
    let spawned = serde_json::json!({
        "type": "spawned",
        "hostname": hostname
    });
    ws_stream.send(Message::Text(spawned.to_string())).await?;

    println!("Encounter triggered for {}: {}", hostname, encountered_species.id);
    Ok(())
}