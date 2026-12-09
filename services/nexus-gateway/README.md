# nexus-gateway (Rust)

High-throughput WebSocket and presence gateway for **Nexus** (Idea 1 from `scalabe.md`), built with `axum`, `tokio`, `dashmap`, and `jsonwebtoken`.

## Features

- **JWT Authentication:** Validates Nexus HS256 JWTs on `/ws` via `?token=<jwt>` or `Authorization: Bearer <jwt>`.
- **Multi-Tab Safe Presence:** Tracks active connections per `user_id` so `user_status_change` (`online` / `offline`) only fires on the user's first connect and last disconnect.
- **Room Fan-Out:** Supports `channel:<id>`, `dm:<id>`, and `user:<id>` rooms (`join_channel`, `leave_channel`, `typing_start`, `typing_stop`, `ping`).
- **Internal Publish Endpoint:** `POST /internal/publish` lets the Node.js API push `new_message`, `message_edited`, `message_deleted`, `reaction_added`, `reaction_removed`, or `new_dm` events to any room (or `*` globally).
- **Health & Stats:** `GET /health` reports active connections, online users, and room counts.

## Environment Variables

| Variable | Required | Default | Description |
|---|---|---|---|
| `JWT_SECRET` | Yes | — | Shared HS256 secret matching `backend/` |
| `PORT` | No | `8080` | HTTP/WebSocket listen port |
| `INTERNAL_SECRET` | No | — | Optional `x-internal-secret` header guard for `/internal/publish` |
| `RUST_LOG` | No | `info` | Tracing filter (`debug`, `info`, `warn`) |

## Build & Test with Docker

```bash
docker build -t nexus-gateway:dev ./services/nexus-gateway
docker run -p 8080:8080 -e JWT_SECRET=dev_secret nexus-gateway:dev
```
