mod auth;
mod config;
mod protocol;
mod state;
mod ws;

use std::net::SocketAddr;

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::protocol::{PublishRequest, ServerEnvelope};
use crate::state::{AppState, SharedState};
use crate::ws::ws_handler;

async fn health(State(state): State<SharedState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "nexus-gateway",
        "connections": state.sessions.len(),
        "onlineUsers": state.online_users.len(),
        "rooms": state.rooms.len(),
    }))
}

async fn internal_publish(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(req): Json<PublishRequest>,
) -> Result<Json<Value>, StatusCode> {
    if let Some(expected) = &state.config.internal_secret {
        let provided = headers
            .get("x-internal-secret")
            .and_then(|v| v.to_str().ok());
        if provided != Some(expected.as_str()) {
            return Err(StatusCode::UNAUTHORIZED);
        }
    }

    let envelope = ServerEnvelope::new(req.event, req.data);
    let delivered = if req.room == "*" {
        state.broadcast_all(&envelope, None)
    } else {
        state.broadcast_to_room(&req.room, &envelope, None)
    };

    Ok(Json(json!({ "delivered": delivered })))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env().expect("Failed to load nexus-gateway configuration");
    let port = config.port;
    let state = AppState::new(config);

    let app = Router::new()
        .route("/health", get(health))
        .route("/ws", get(ws_handler))
        .route("/internal/publish", post(internal_publish))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!(%addr, "nexus-gateway listening");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("Server exited unexpectedly");
}
