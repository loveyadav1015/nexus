# Scalable Nexus Architecture — Rust Integration Ideas

A practical blueprint for evolving **Nexus** (React + Node.js/Express + Socket.io + PostgreSQL) into a horizontally scalable, low-latency system by introducing **Rust** on the CPU-bound, memory-sensitive, and high-concurrency hot paths.

---

## 1. Where the Current Architecture Bottlenecks

Before adding Rust, it helps to name the exact limits of a single-node Express + Socket.io + PostgreSQL setup:

1. **WebSocket fan-out & memory per connection:** A single Node.js process holds Socket.io state in V8 heap; broadcasting to large channels (1,000+ members) or holding 50k+ idle sockets causes GC pauses and single-core saturation.
2. **Search (`GET /api/search`):** SQL `ILIKE` / sequential scans degrade rapidly once `messages` grows past hundreds of thousands of rows.
3. **Voice & audio processing:** Chunking audio, voice-activity detection (VAD), and streaming STT/TTS in JS competes with the HTTP/Socket event loop.
4. **Offset pagination & unread counts:** `OFFSET` pagination slows down on deep message history; synchronous `channel_reads` updates create write contention on busy channels.
5. **Single-instance state:** In-memory typing maps, presence (`onlineUsers`), and rate-limit counters break as soon as you run 2+ backend replicas.

---

## 2. High-Leverage Things to Build in Rust

### Idea 1: Rust WebSocket & Presence Gateway (Highest Scale Impact)
Build a dedicated real-time gateway in Rust (`nexus-gateway`) that owns all persistent client connections, presence heartbeats, typing indicators, and room fan-out.

- **How it works:**
  - Clients connect to `nexus-gateway` over WebSocket (validating the same JWT issued by Express).
  - Node.js / Express remains the REST API for CRUD (`POST /api/messages`, `POST /api/channels`, auth), publishing events (`new_message`, `reaction_added`, `message_edited`) to **NATS** or **Redis Pub/Sub**.
  - Multiple stateless `nexus-gateway` instances subscribe to room topics (`channel:<id>`, `dm:<id>`, `user:<id>`) and fan out frames to connected sockets with zero GC pauses.
- **Why Rust:** `tokio` + `axum` (or `tokio-tungstenite`) handles tens of thousands of concurrent connections per core with predictable tail latency and ~10x lower memory footprint than Node.js.
- **Key crates:** `tokio`, `axum`, `tokio-tungstenite`, `jsonwebtoken`, `async-nats` or `redis`, `dashmap`, `tracing`.

---

### Idea 2: Sub-10ms Full-Text Search Service (`nexus-search`)
Build a standalone Rust search microservice backed by **Tantivy** (Rust's Lucene equivalent) to power `GET /api/search`.

- **How it works:**
  - On message create/edit/delete, Express writes to Postgres (or an `outbox` table) and emits an event.
  - `nexus-search` consumes the stream (via Redis Streams, NATS, or Postgres `LISTEN/NOTIFY`), indexes `(message_id, channel_id, user_id, content, created_at)` into Tantivy segments, and serves prefix, fuzzy, and phrase queries over HTTP/gRPC.
  - Supports channel-scoped ACL filtering before returning `message_id`s.
- **Why Rust:** Tantivy gives Lucene-grade inverted-index speed in a single static binary with memory-mapped segments and no JVM overhead.
- **Key crates:** `tantivy`, `axum`, `sqlx`, `serde`, `tokio`.

---

### Idea 3: Voice & Audio Pipeline Worker (`nexus-voice-worker`)
Offload real-time audio handling and AI voice orchestration from Node.js into a Rust worker.

- **How it works:**
  - Handles WebSocket/WebRTC audio streams, Voice Activity Detection (VAD), Opus/PCM transcoding, and backpressure-aware streaming to STT/LLM/TTS providers.
  - Enforces confirmation-gated tool execution (`assistant_logs` audit trail) with strict per-user token-bucket rate limits.
- **Why Rust:** Audio framing and real-time streaming require deterministic memory management and zero-copy buffers (`bytes::Bytes`) without event-loop stalls.
- **Key crates:** `tokio`, `bytes`, `webrtc` (or `symphonia` / `opus`), `reqwest`, `serde_json`.

---

### Idea 4: Edge API Gateway & Distributed Rate Limiter (`nexus-edge`)
Put a lightweight Rust reverse proxy in front of Express and the WebSocket gateway.

- **How it works:**
  - Terminates incoming traffic, verifies JWT signatures locally (avoiding unnecessary hits to Node.js for invalid tokens), and enforces per-user / per-IP sliding-window rate limits backed by Redis.
  - Routes `/api/*` to Express replicas and `/ws` / `/socket.io` to `nexus-gateway`.
- **Why Rust:** `pingora` (Cloudflare's Rust proxy framework) or `axum` + `tower` handles tens of thousands of RPS at microsecond overhead.
- **Key crates:** `pingora` or `axum`, `tower`, `jsonwebtoken`, `redis`, `metrics`.

---

### Idea 5: Reliable Outbox & Notification Fan-Out Worker (`nexus-events`)
Decouple side effects (unread badges, @mention notifications, email/push alerts, analytics) from the request path.

- **How it works:**
  - Express inserts the message + an `outbox_events` row in the same Postgres transaction.
  - `nexus-events` polls/streams `outbox_events` using `SELECT ... FOR UPDATE SKIP LOCKED`, batches unread-count updates, dispatches push/email notifications, and retries failures with exponential backoff.
- **Why Rust:** Small memory footprint, fearless concurrency for batched I/O, and safe transactional polling with `sqlx`.
- **Key crates:** `sqlx`, `tokio`, `serde`, `backoff`, `tracing`.

---

## 3. Target Scalable Architecture

```text
                    ┌──────────────────────────┐
                    │   Clients (React / Web)  │
                    └────────────┬─────────────┘
                                 │ HTTPS / WSS
                                 ▼
                    ┌──────────────────────────┐
                    │  nexus-edge (Rust)       │
                    │  JWT check · Rate limit  │
                    └─────┬──────────────┬─────┘
             /api/*       │              │ /ws (real-time)
                          ▼              ▼
             ┌──────────────────┐  ┌──────────────────────────┐
             │ Node.js / Express│  │ nexus-gateway (Rust) x N │
             │ REST API & Auth  │  │ Tokio WS · Presence      │
             └────────┬─────────┘  └────────────▲─────────────┘
                      │                         │
                      │   Publish events        │ Subscribe room:*
                      └──────────►┌─────────────┴─────────────┐
                                  │   NATS / Redis PubSub     │
                                  └──────┬─────────────┬──────┘
                                         │             │
                                         ▼             ▼
                          ┌──────────────────┐  ┌──────────────────┐
                          │ nexus-search     │  │ nexus-events     │
                          │ (Rust + Tantivy) │  │ (Rust Outbox)    │
                          └──────────────────┘  └────────┬─────────┘
                                                         │
                                                         ▼
                                          ┌──────────────────────────┐
                                          │ PostgreSQL (Primary+Read)│
                                          └──────────────────────────┘
```

---

## 4. Database & API Scaling Foundations (Language-Agnostic)

Regardless of which Rust service you build first, pair it with these database upgrades:

1. **Cursor-based pagination:** Replace `OFFSET` in `GET /api/channels/:id/messages` with keyset pagination (`WHERE (created_at, id) < ($1, $2) ORDER BY created_at DESC, id DESC LIMIT 50`).
2. **Table partitioning:** Partition `messages` and `dm_messages` by month (`RANGE (created_at)`) or `HASH (channel_id)` once rows exceed ~10M.
3. **Read replicas:** Route `GET` history and user lookups to a Postgres read replica; keep writes on primary.
4. **Batched read receipts:** Debounce `mark_read` writes in Redis and flush periodically to `channel_reads` instead of writing on every focus event.
5. **Observability:** Emit structured JSON logs (`tracing` in Rust, `pino` in Node) + OpenTelemetry trace IDs across the Node ↔ Rust boundary.

---

## 5. Recommended Build Order (Step-by-Step)

1. **Start small (Week 1–2): `nexus-search` or `nexus-edge`**
   - Low risk: Express keeps working, and you learn `tokio`, `axum`, `serde`, and `sqlx` (or `tantivy`) on a self-contained binary.
   - Add a `services/rust-search/` (or `rust/` Cargo workspace) at the repo root and wire it into `docker-compose.yml`.
2. **Scale real-time (Week 3–4): `nexus-gateway`**
   - Introduce Redis/NATS pub-sub, move typing/presence/broadcasting to Rust, and run 2+ gateway replicas behind `nexus-edge`.
3. **Harden & optimize (Week 5+): `nexus-events` + `nexus-voice-worker` + Postgres partitioning**
   - Move async notifications and audio pipelines to Rust workers and switch message history to cursor pagination.
