use axum::{
    extract::{
        WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::Response,
};
use futures_util::{sink::SinkExt, stream::StreamExt};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;
use tracing::{error, info, warn};
use uuid::Uuid;

// Simple in-memory state store for now
// In a production environment, this would be replaced with a proper database
pub type StateStore = Arc<Mutex<HashMap<String, serde_json::Value>>>;
pub type ClientConnections = Arc<Mutex<HashMap<String, broadcast::Sender<String>>>>;

#[derive(Clone)]
pub struct WebSocketState {
    pub state_store: StateStore,
    pub connections: ClientConnections,
}

impl Default for WebSocketState {
    fn default() -> Self {
        Self::new()
    }
}

impl WebSocketState {
    pub fn new() -> Self {
        Self {
            state_store: Arc::new(Mutex::new(HashMap::new())),
            connections: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    axum::extract::State(ws_state): axum::extract::State<WebSocketState>,
) -> Response {
    ws.on_upgrade(|socket| handle_socket(socket, ws_state))
}

async fn handle_socket(socket: WebSocket, ws_state: WebSocketState) {
    let client_id = Uuid::new_v4().to_string();
    let (tx, _rx) = broadcast::channel(32);

    // Register this client
    {
        let mut connections = ws_state.connections.lock().unwrap();
        connections.insert(client_id.clone(), tx.clone());
    }

    info!("WebSocket client {} connected", client_id);

    let (mut sender, mut receiver) = socket.split();

    // Spawn task to handle incoming messages from this client
    let ws_state_clone = ws_state.clone();
    let client_id_clone = client_id.clone();
    tokio::spawn(async move {
        while let Some(msg) = receiver.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Err(e) =
                        handle_client_message(&text, &ws_state_clone, &client_id_clone).await
                    {
                        error!("Error handling client message: {}", e);
                    }
                }
                Ok(Message::Close(_)) => {
                    info!("WebSocket client {} disconnected", client_id_clone);
                    break;
                }
                Err(e) => {
                    warn!("WebSocket error for client {}: {}", client_id_clone, e);
                    break;
                }
                _ => {}
            }
        }
    });

    // Handle outgoing messages to this client
    let mut rx = tx.subscribe();
    while let Ok(message) = rx.recv().await {
        if sender.send(Message::Text(message.into())).await.is_err() {
            break;
        }
    }

    // Clean up when client disconnects
    {
        let mut connections = ws_state.connections.lock().unwrap();
        connections.remove(&client_id);
    }

    info!("WebSocket client {} handler finished", client_id);
}

async fn handle_client_message(
    text: &str,
    ws_state: &WebSocketState,
    client_id: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let message: serde_json::Value = serde_json::from_str(text)?;

    // Simple message format: {"type": "update", "key": "some_key", "value": {...}}
    if let Some(msg_type) = message.get("type").and_then(|t| t.as_str()) {
        match msg_type {
            "update" => {
                if let (Some(key), Some(value)) = (
                    message.get("key").and_then(|k| k.as_str()),
                    message.get("value"),
                ) {
                    // Update state
                    {
                        let mut state = ws_state.state_store.lock().unwrap();
                        state.insert(key.to_string(), value.clone());
                    }

                    // Broadcast to all other clients
                    let broadcast_message = serde_json::json!({
                        "type": "state_update",
                        "key": key,
                        "value": value,
                        "from": client_id
                    });

                    let connections = ws_state.connections.lock().unwrap();
                    for (id, sender) in connections.iter() {
                        if id != client_id {
                            let _ = sender.send(broadcast_message.to_string());
                        }
                    }
                }
            }
            "get_state" => {
                // Send current state to requesting client
                let state = ws_state.state_store.lock().unwrap();
                let response = serde_json::json!({
                    "type": "full_state",
                    "state": *state
                });

                if let Some(sender) = ws_state.connections.lock().unwrap().get(client_id) {
                    let _ = sender.send(response.to_string());
                }
            }
            _ => {
                warn!("Unknown message type: {}", msg_type);
            }
        }
    }

    Ok(())
}
