use axum::{
    Router,
    extract::{
        Path, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
    routing::get,
};
use axum_extra::extract::cookie::CookieJar;
use futures_util::{SinkExt, StreamExt};
use sba_shared::{ClientWsMessage, MAX_WS_MESSAGE_BYTES, ServerWsMessage};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::{AppState, auth::authenticate_student, error::AppError};

pub fn ws_routes() -> Router<AppState> {
    Router::new().route("/ws/game/{room_id}", get(game_ws_handler))
}

async fn game_ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    jar: CookieJar,
    Path(room_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let (student, _) = authenticate_student(&state.pool, &jar).await?;
    // Ensure room exists & can accept player before upgrading WebSocket
    let detail = state.rooms.get_room_detail(room_id).await?;
    let already_in = detail.players.iter().any(|p| p.student_id == student.id);
    if !already_in && detail.room.joined_players >= detail.room.max_players as usize {
        return Err(AppError::conflict("Room is full (maximum 20 players)."));
    }

    Ok(ws
        .max_message_size(MAX_WS_MESSAGE_BYTES)
        .on_upgrade(move |socket| handle_ws_socket(socket, state, room_id, student)))
}

async fn handle_ws_socket(
    socket: WebSocket,
    state: AppState,
    room_id: Uuid,
    student: crate::auth::StudentRow,
) {
    let (mut ws_tx, mut ws_rx) = socket.split();
    let (tx, mut rx) = mpsc::channel::<ServerWsMessage>(128);

    let joined_msg = match state.rooms.attach_ws_client(room_id, &student, tx).await {
        Ok(msg) => msg,
        Err(err) => {
            let err_msg = ServerWsMessage::Error {
                code: "JOIN_FAILED".to_string(),
                message: format!("{err:?}"),
            };
            if let Ok(json) = serde_json::to_string(&err_msg) {
                let _ = ws_tx.send(Message::Text(json.into())).await;
            }
            return;
        }
    };

    if let Ok(json) = serde_json::to_string(&joined_msg) {
        if ws_tx.send(Message::Text(json.into())).await.is_err() {
            state.rooms.detach_ws_client(room_id, student.id).await;
            return;
        }
    }

    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let Ok(text) = serde_json::to_string(&msg) else {
                continue;
            };
            if ws_tx.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(frame)) = ws_rx.next().await {
        match frame {
            Message::Text(text) => {
                if text.len() > MAX_WS_MESSAGE_BYTES {
                    continue;
                }
                if let Ok(client_msg) = serde_json::from_str::<ClientWsMessage>(&text) {
                    let is_leave = matches!(client_msg, ClientWsMessage::RoomLeave);
                    state
                        .rooms
                        .handle_client_message(room_id, student.id, client_msg)
                        .await;
                    if is_leave {
                        break;
                    }
                }
            }
            Message::Binary(bytes) => {
                if bytes.len() > MAX_WS_MESSAGE_BYTES {
                    continue;
                }
                if let Ok(client_msg) = serde_json::from_slice::<ClientWsMessage>(&bytes) {
                    let is_leave = matches!(client_msg, ClientWsMessage::RoomLeave);
                    state
                        .rooms
                        .handle_client_message(room_id, student.id, client_msg)
                        .await;
                    if is_leave {
                        break;
                    }
                }
            }
            Message::Close(_) => break,
            Message::Ping(_) | Message::Pong(_) => {}
        }
    }

    send_task.abort();
    state.rooms.detach_ws_client(room_id, student.id).await;
}
