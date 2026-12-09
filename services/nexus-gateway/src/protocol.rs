use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Events sent from a connected WebSocket client to `nexus-gateway`.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "event", content = "data", rename_all = "snake_case")]
pub enum ClientEvent {
    JoinChannel {
        #[serde(rename = "channelId")]
        channel_id: i64,
    },
    LeaveChannel {
        #[serde(rename = "channelId")]
        channel_id: i64,
    },
    TypingStart {
        #[serde(rename = "channelId")]
        channel_id: i64,
    },
    TypingStop {
        #[serde(rename = "channelId")]
        channel_id: i64,
    },
    Ping,
}

/// Events pushed from `nexus-gateway` to connected WebSocket clients.
#[derive(Debug, Clone, Serialize)]
pub struct ServerEnvelope {
    pub event: String,
    pub data: Value,
}

impl ServerEnvelope {
    pub fn new(event: impl Into<String>, data: Value) -> Self {
        Self {
            event: event.into(),
            data,
        }
    }
}

/// Payload accepted by `POST /internal/publish` from the Node.js API.
#[derive(Debug, Deserialize)]
pub struct PublishRequest {
    /// Target room, e.g. `channel:1`, `dm:4`, `user:9`, or `*` for global broadcast.
    pub room: String,
    pub event: String,
    pub data: Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_join_channel_event() {
        let raw = r#"{"event":"join_channel","data":{"channelId":12}}"#;
        let parsed: ClientEvent = serde_json::from_str(raw).expect("valid JSON");
        assert_eq!(parsed, ClientEvent::JoinChannel { channel_id: 12 });
    }

    #[test]
    fn parses_typing_start_event() {
        let raw = r#"{"event":"typing_start","data":{"channelId":5}}"#;
        let parsed: ClientEvent = serde_json::from_str(raw).expect("valid JSON");
        assert_eq!(parsed, ClientEvent::TypingStart { channel_id: 5 });
    }

    #[test]
    fn parses_ping_event() {
        let raw = r#"{"event":"ping"}"#;
        let parsed: ClientEvent = serde_json::from_str(raw).expect("valid JSON");
        assert_eq!(parsed, ClientEvent::Ping);
    }
}
