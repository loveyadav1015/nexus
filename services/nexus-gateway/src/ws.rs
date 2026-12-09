use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::mpsc;
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::auth::verify_token;
use crate::protocol::{ClientEvent, ServerEnvelope};
use crate::state::SharedState;

#[derive(Deserialize)]
pub struct WsQuery {
    pub token: Option<String>,
}

fn extract_token(query: &WsQuery, headers: &HeaderMap) -> Option<String> {
    if let Some(t) = &query.token {
        if !t.trim().is_empty() {
            return Some(t.clone());
        }
    }

    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(query): Query<WsQuery>,
    headers: HeaderMap,
    State(state): State<SharedState>,
) -> impl IntoResponse {
    let Some(token) = extract_token(&query, &headers) else {
        return (StatusCode::UNAUTHORIZED, "Authentication required").into_response();
    };

    let claims = match verify_token(&token, &state.config.jwt_secret) {
        Ok(c) => c,
        Err(err) => {
            warn!(error = %err, "Rejected WebSocket connection with invalid JWT");
            return (StatusCode::UNAUTHORIZED, "Invalid token").into_response();
        }
    };

    ws.on_upgrade(move |socket| handle_socket(socket, state, claims.id, claims.username))
        .into_response()
}

async fn handle_socket(
    socket: WebSocket,
    state: SharedState,
    user_id: i64,
    username_claim: Option<String>,
) {
    let session_id = Uuid::new_v4();
    let username = username_claim.unwrap_or_else(|| format!("user-{user_id}"));
    let (mut ws_sender, mut ws_receiver) = socket.split();
    let (tx, mut rx) = mpsc::channel::<Message>(128);

    let went_online = state.register_session(session_id, user_id, username.clone(), tx.clone());
    info!(%session_id, user_id, %username, "WebSocket connected");

    if went_online {
        let online_env = ServerEnvelope::new(
            "user_status_change",
            json!({ "userId": user_id, "status": "online" }),
        );
        state.broadcast_all(&online_env, Some(session_id));
    }

    let welcome = ServerEnvelope::new(
        "connected",
        json!({ "sessionId": session_id.to_string(), "userId": user_id }),
    );
    if let Ok(payload) = serde_json::to_string(&welcome) {
        let _ = tx.try_send(Message::Text(payload));
    }

    let writer_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = ws_receiver.next().await {
        match msg {
            Message::Text(text) => handle_client_text(&state, session_id, user_id, &username, &text),
            Message::Close(_) => break,
            _ => {}
        }
    }

    writer_task.abort();

    if let Some(offline_uid) = state.unregister_session(session_id) {
        let offline_env = ServerEnvelope::new(
            "user_status_change",
            json!({ "userId": offline_uid, "status": "offline" }),
        );
        state.broadcast_all(&offline_env, None);
    }

    info!(%session_id, user_id, "WebSocket disconnected");
}

fn handle_client_text(
    state: &SharedState,
    session_id: Uuid,
    user_id: i64,
    username: &str,
    raw: &str,
) {
    let parsed: ClientEvent = match serde_json::from_str(raw) {
        Ok(ev) => ev,
        Err(err) => {
            debug!(error = %err, "Ignoring malformed client event");
            return;
        }
    };

    match parsed {
        ClientEvent::JoinChannel { channel_id } => {
            let room = format!("channel:{channel_id}");
            state.join_room(session_id, &room);
            let env = ServerEnvelope::new(
                "user_joined_channel",
                json!({
                    "userId": user_id,
                    "username": username,
                    "channelId": channel_id
                }),
            );
            state.broadcast_to_room(&room, &env, Some(session_id));
        }
        ClientEvent::LeaveChannel { channel_id } => {
            let room = format!("channel:{channel_id}");
            state.leave_room(session_id, &room);
        }
        ClientEvent::TypingStart { channel_id } => {
            let room = format!("channel:{channel_id}");
            let env = ServerEnvelope::new(
                "user_typing",
                json!({
                    "userId": user_id,
                    "username": username,
                    "channelId": channel_id
                }),
            );
            state.broadcast_to_room(&room, &env, Some(session_id));
        }
        ClientEvent::TypingStop { channel_id } => {
            let room = format!("channel:{channel_id}");
            let env = ServerEnvelope::new(
                "user_stop_typing",
                json!({
                    "userId": user_id,
                    "channelId": channel_id
                }),
            );
            state.broadcast_to_room(&room, &env, Some(session_id));
        }
        ClientEvent::Ping => {
            if let Some(session) = state.sessions.get(&session_id) {
                let pong = ServerEnvelope::new("pong", json!({}));
                if let Ok(payload) = serde_json::to_string(&pong) {
                    let _ = session.tx.try_send(Message::Text(payload));
                }
            }
        }
    }
}
