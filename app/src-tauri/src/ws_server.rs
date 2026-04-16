use tauri::AppHandle;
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

async fn process_visit(
    hostname: &str,
    timestamp: i64,
    app_handle: &AppHandle,
    ws_stream: &mut tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>,
) -> Result<(), BoxError> {
    let spawned = crate::visit::process_visit(hostname, timestamp, app_handle).await?;

    if spawned {
        let msg = serde_json::json!({ "type": "spawned", "hostname": hostname });
        ws_stream.send(Message::Text(msg.to_string())).await?;
    } else {
        let ack = serde_json::json!({ "type": "ack" });
        ws_stream.send(Message::Text(ack.to_string())).await?;
    }
    Ok(())
}