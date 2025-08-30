// Clients graph are synchronized with the server using websockets.
// One websocket is created per client. Client can call action, and the server will broadcast the changes to all other clients connected to the same board.
// The execution flow is roughly as follows:
// - Client connects to the websocket endpoint, sending its client ID and board ID.
// - Server registers the client and its board ID, creating a broadcast channel if it doesn't exist.
// - Client sends messages to the server to update the state
// - Server processes the messages, updates the database, and broadcasts the updates to all other clients connected to the same board.
// - Clients receive the updates and update their local state accordingly.
//
// each client message are function calles that map to a function of the sqlx modules (create a board, create a node, etc.)

use anyhow::{Context, Result};
use axum::Router;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{FromRef, State};
use axum::response::IntoResponse;
use axum::routing::get;
use futures_util::stream::SplitStream;
use futures_util::{sink::SinkExt, stream::StreamExt};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{RwLock, broadcast};
use tracing::{error, info, warn};

use crate::domain::{
    ClientMessage, ConnectPayload, DataChanged, Reducer, ServerMessage, ServerMessagesBatch,
    UpdateType, User,
};
use crate::infra::sqlx::{
    create_or_get_board, get_edge_from_board, get_node_from_board, get_user_from_board,
    get_user_name, set_user_online_status,
};

#[derive(Debug, Clone)]
pub struct ClientsState {
    // one broadcast channel per board
    pub tx: Arc<RwLock<HashMap<i64, broadcast::Sender<String>>>>,
    pub db_connection_pool: sqlx::Pool<sqlx::Sqlite>,
}

pub trait ClientStateSyncRoute: Sized {
    fn client_state_sync_route(self) -> Self;
}

impl<S> ClientStateSyncRoute for Router<S>
where
    S: Clone + Send + Sync + 'static,
    ClientsState: FromRef<S>,
{
    fn client_state_sync_route(self) -> Self {
        self.route("/websocket", get(websocket_handler))
    }
}

pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(clients_state): State<ClientsState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| wrapped_handle_socket(socket, clients_state))
}

async fn wrapped_handle_socket(socket: WebSocket, clients_state: ClientsState) {
    if let Err(e) = handle_socket(socket, clients_state).await {
        error!("Error in websocket handling: {}", e);
    }
}

// This function deals with a single websocket connection, i.e., a single
// connected client / user, for which we will spawn two independent tasks (for
// receiving / sending messages).
async fn handle_socket(socket: WebSocket, clients_state: ClientsState) -> Result<()> {
    let (mut sender, mut receiver) = socket.split();

    // wait for the first message to get the client ID and board ID
    // The first message should be a Connect action
    let (client_id, board_name) = get_client_id_and_board_name(&mut receiver).await?;
    info!("Client connected: {} for board {}", client_id, board_name);
    // get or create the board
    let board_id = create_or_get_board(&clients_state.db_connection_pool, &board_name)
        .await
        .unwrap();

    set_user_online_status(&clients_state.db_connection_pool, client_id, board_id, true).await?;

    // if it is a new board_id, then create a new broadcast channel
    if clients_state.tx.read().await.contains_key(&board_id) {
        info!("Broadcast channel already exists for board {}", board_id);
    } else {
        info!("Creating new broadcast channel for board {}", board_id);
        let (tx, mut _rx) = broadcast::channel(100);
        clients_state.tx.write().await.insert(board_id, tx);
    }

    // Send all relevant data to the new connected user
    let nodes = get_node_from_board(&clients_state.db_connection_pool, board_id).await?;
    let edges = get_edge_from_board(&clients_state.db_connection_pool, board_id).await?;
    let users = get_user_from_board(&clients_state.db_connection_pool, board_id).await?;

    sender
        .send(Message::text(serde_json::to_string(
            &ServerMessagesBatch {
                messages: vec![
                    ServerMessage {
                        update_type: UpdateType::New,
                        data_changed: DataChanged::Node,
                        payload: serde_json::to_value(nodes)?,
                    },
                    ServerMessage {
                        update_type: UpdateType::New,
                        data_changed: DataChanged::Edge,
                        payload: serde_json::to_value(edges)?,
                    },
                    ServerMessage {
                        update_type: UpdateType::New,
                        data_changed: DataChanged::User,
                        payload: serde_json::to_value(users)?,
                    },
                ],
            },
        )?))
        .await?;

    // send the "new user connected" message to all subscribers
    let server_message = ServerMessage {
        update_type: UpdateType::New,
        data_changed: DataChanged::User,
        payload: serde_json::to_value(User {
            id: client_id,
            name: get_user_name(&clients_state.db_connection_pool, client_id).await?,
            online: true,
        })?,
    };

    let _ = clients_state
        .tx
        .read()
        .await
        .get(&board_id)
        .context(format!("No broadcast channel for board {board_id}"))?
        .send(serde_json::to_string(&server_message)?);

    // subscribe to the broadcast channel for this client
    let mut rx = clients_state
        .tx
        .read()
        .await
        .get(&board_id)
        .ok_or(anyhow::anyhow!(
            "No broadcast channel for board {}",
            board_id
        ))?
        .subscribe();

    // Spawn the first task that will receive broadcast messages and send text
    // messages over the websocket to our client.
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            // In any websocket error, break loop.
            if sender.send(Message::text(msg)).await.is_err() {
                break;
            }
        }
    });

    // Clone things we want to pass (move) to the receiving task.
    // let tx = state.tx.clone();
    // let name = username.clone();

    // Spawn a task that takes messages from the websocket,
    // update the DB and send modification to all clients
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = receiver.next().await {
            if let Ok(client_message) = serde_json::from_str::<ClientMessage>(&text) {
                // Process the client message
                match client_message.reducer {
                    Reducer::Connect => {
                        // This should not happen, as we already processed the Connect action
                        warn!(
                            "Received unexpected Connect action from client. Payload {}",
                            client_message.payload
                        );
                    }
                    Reducer::CreateNode => {
                        todo!("Handle CreateNode action");
                    }
                }
            } else {
                error!("Failed to parse client message: {}", text);
            }
        }
    });

    // If any one of the tasks run to completion, we abort the other.
    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    };

    // Send "user left" message (similar to "joined" above).
    let server_message = ServerMessage {
        update_type: UpdateType::Update,
        data_changed: DataChanged::User,
        payload: serde_json::to_value(User {
            id: client_id,
            name: get_user_name(&clients_state.db_connection_pool, client_id).await?,
            online: false,
        })?,
    };
    let _ = clients_state
        .tx
        .read()
        .await
        .get(&board_id)
        .context(format!("No broadcast channel for board {board_id}"))?
        .send(serde_json::to_string(&server_message)?);

    Ok(())
}

async fn get_client_id_and_board_name(
    receiver: &mut SplitStream<WebSocket>,
) -> Result<(i64, String)> {
    if let Some(Ok(message)) = receiver.next().await {
        match message {
            Message::Text(text) => {
                if let Ok(client_message) = serde_json::from_str::<ClientMessage>(&text) {
                    if client_message.reducer != Reducer::Connect {
                        return Err(anyhow::anyhow!("First message must be a Connect action"));
                    }
                    let payload = serde_json::from_value::<ConnectPayload>(client_message.payload)
                        .map_err(|e| anyhow::anyhow!("Invalid payload: {}", e))?;
                    return Ok((payload.client_id, payload.board_name));
                } else {
                    return Err(anyhow::anyhow!("Received invalid message: {}", text));
                }
            }
            Message::Close(_) => {
                return Err(anyhow::anyhow!("Client disconnected before sending ID"));
            }
            _ => {
                return Err(anyhow::anyhow!("Unexpected message type: {:?}", message));
            }
        }
    }
    Err(anyhow::anyhow!("Client disconnected before sending ID"))
}

#[cfg(test)]
mod tests {

    use crate::infra::{
        axum::run_app_random_local_addr,
        sqlx::{create_connection_pool, create_tables, create_user, tests::tmp_db_path},
    };
    use tokio_tungstenite::tungstenite;

    use super::*;

    async fn init_db() -> sqlx::Pool<sqlx::Sqlite> {
        let db_path = tmp_db_path();
        let pool = create_connection_pool(&db_path).await.unwrap();
        create_tables(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn test_new_user_connect() {
        // When a new client connects, it sends its client ID and board name.
        // Note that the client ID should be provided by the client module, which test is out of scope here.
        // For this test, we will just use a random UUID as client ID.;
        let board_name = "Test Board".to_string();
        let client_name = "Test User".to_string();
        let client_name2 = "Test User2".to_string();

        // init DB
        let pool = init_db().await;
        let client_id = create_user(&pool, &client_name)
            .await
            .expect("Failed to create user");
        let client2_id = create_user(&pool, &client_name2)
            .await
            .expect("Failed to create user");
        assert_eq!(client_id, 1);
        assert_eq!(client2_id, 2);

        // Start the server
        let state = ClientsState {
            tx: Arc::new(RwLock::new(HashMap::new())),
            db_connection_pool: pool,
        };
        let router = Router::new().client_state_sync_route().with_state(state);
        let port = run_app_random_local_addr(router).await.unwrap();

        let ws_url = format!("ws://localhost:{port}/websocket");

        // New connection
        let (mut socket, _) = tokio_tungstenite::connect_async(&ws_url)
            .await
            .expect("Failed to connect");
        let message = ClientMessage {
            reducer: Reducer::Connect,
            payload: serde_json::to_value(ConnectPayload {
                client_id,
                board_name: board_name.clone(),
            })
            .unwrap(),
        };
        let json_message = serde_json::to_string(&message).unwrap();

        socket
            .send(tungstenite::Message::text(json_message))
            .await
            .unwrap();

        let msg = match socket.next().await.unwrap().unwrap() {
            tungstenite::Message::Text(msg) => msg,
            other => panic!("expected a text message but got {other:?}"),
        };

        let response: ServerMessagesBatch = serde_json::from_str(&msg).unwrap();
        assert_eq!(
            response,
            ServerMessagesBatch {
                messages: vec![
                    ServerMessage {
                        update_type: UpdateType::New,
                        data_changed: DataChanged::Node,
                        payload: serde_json::json!([]),
                    },
                    ServerMessage {
                        update_type: UpdateType::New,
                        data_changed: DataChanged::Edge,
                        payload: serde_json::json!([]),
                    },
                    ServerMessage {
                        update_type: UpdateType::New,
                        data_changed: DataChanged::User,
                        payload: serde_json::to_value(vec![User {
                            id: client_id,
                            name: client_name.to_string(),
                            online: true
                        }])
                        .unwrap(),
                    }
                ]
            }
        );

        // A second client connects to the same board
        let message = ClientMessage {
            reducer: Reducer::Connect,
            payload: serde_json::to_value(ConnectPayload {
                client_id: client2_id,
                board_name,
            })
            .unwrap(),
        };
        let json_message = serde_json::to_string(&message).unwrap();
        let (mut socket2, _) = tokio_tungstenite::connect_async(&ws_url)
            .await
            .expect("Failed to connect");

        socket2
            .send(tungstenite::Message::text(json_message))
            .await
            .unwrap();

        let msg = match socket.next().await.unwrap().unwrap() {
            tungstenite::Message::Text(msg) => msg,
            other => panic!("expected a text message but got {other:?}"),
        };
        let response: ServerMessage = serde_json::from_str(&msg).unwrap();
        assert_eq!(
            response,
            ServerMessage {
                update_type: UpdateType::New,
                data_changed: DataChanged::User,
                payload: serde_json::json!({
                    "id": client2_id,
                    "name": "Test User2",
                    "online": true
                }),
            }
        );

        let msg = match socket2.next().await.unwrap().unwrap() {
            tungstenite::Message::Text(msg) => msg,
            other => panic!("expected a text message but got {other:?}"),
        };
        let response: ServerMessagesBatch = serde_json::from_str(&msg).unwrap();
        assert_eq!(
            response,
            ServerMessagesBatch {
                messages: vec![
                    ServerMessage {
                        update_type: UpdateType::New,
                        data_changed: DataChanged::Node,
                        payload: serde_json::json!([]),
                    },
                    ServerMessage {
                        update_type: UpdateType::New,
                        data_changed: DataChanged::Edge,
                        payload: serde_json::json!([]),
                    },
                    ServerMessage {
                        update_type: UpdateType::New,
                        data_changed: DataChanged::User,
                        payload: serde_json::to_value(vec![
                            User {
                                id: client_id,
                                name: client_name.to_string(),
                                online: true
                            },
                            User {
                                id: client2_id,
                                name: client_name2.to_string(),
                                online: true
                            }
                        ])
                        .unwrap(),
                    }
                ]
            }
        );

        // now client 1 disconnect
        socket.close(None).await.unwrap();

        let msg = match socket2.next().await.unwrap().unwrap() {
            tungstenite::Message::Text(msg) => msg,
            other => panic!("expected a text message but got {other:?}"),
        };
        let response: ServerMessage = serde_json::from_str(&msg).unwrap();
        assert_eq!(
            response,
            ServerMessage {
                update_type: UpdateType::Update,
                data_changed: DataChanged::User,
                payload: serde_json::json!({
                    "id": client_id,
                    "name": "Test User",
                    "online": false
                }),
            }
        );
    }
}
