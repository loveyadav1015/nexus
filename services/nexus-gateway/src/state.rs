use std::collections::HashSet;
use std::sync::Arc;

use axum::extract::ws::Message;
use dashmap::DashMap;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::config::Config;
use crate::protocol::ServerEnvelope;

pub type SharedState = Arc<AppState>;

pub struct ClientSession {
    pub user_id: i64,
    pub username: String,
    pub tx: mpsc::Sender<Message>,
    pub rooms: HashSet<String>,
}

pub struct AppState {
    pub config: Config,
    /// `session_id -> ClientSession`
    pub sessions: DashMap<Uuid, ClientSession>,
    /// `room_name -> Set<session_id>`
    pub rooms: DashMap<String, HashSet<Uuid>>,
    /// `user_id -> active connection count` (multi-tab safe presence)
    pub online_users: DashMap<i64, usize>,
}

impl AppState {
    pub fn new(config: Config) -> SharedState {
        Arc::new(Self {
            config,
            sessions: DashMap::new(),
            rooms: DashMap::new(),
            online_users: DashMap::new(),
        })
    }

    /// Register a newly connected session and return `true` if this is the user's first active socket.
    pub fn register_session(
        &self,
        session_id: Uuid,
        user_id: i64,
        username: String,
        tx: mpsc::Sender<Message>,
    ) -> bool {
        let user_room = format!("user:{user_id}");
        let mut initial_rooms = HashSet::new();
        initial_rooms.insert(user_room.clone());

        self.sessions.insert(
            session_id,
            ClientSession {
                user_id,
                username,
                tx,
                rooms: initial_rooms,
            },
        );

        self.rooms
            .entry(user_room)
            .or_default()
            .insert(session_id);

        let mut count = self.online_users.entry(user_id).or_insert(0);
        *count += 1;
        *count == 1
    }

    /// Unregister a disconnected session and return `Some(user_id)` if the user has no remaining sockets.
    pub fn unregister_session(&self, session_id: Uuid) -> Option<i64> {
        let (_, session) = self.sessions.remove(&session_id)?;

        for room in session.rooms {
            if let Some(mut members) = self.rooms.get_mut(&room) {
                members.remove(&session_id);
                if members.is_empty() {
                    drop(members);
                    self.rooms.remove(&room);
                }
            }
        }

        if let Some(mut count) = self.online_users.get_mut(&session.user_id) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                drop(count);
                self.online_users.remove(&session.user_id);
                return Some(session.user_id);
            }
        }

        None
    }

    pub fn join_room(&self, session_id: Uuid, room: &str) {
        if let Some(mut session) = self.sessions.get_mut(&session_id) {
            session.rooms.insert(room.to_string());
        }
        self.rooms
            .entry(room.to_string())
            .or_default()
            .insert(session_id);
    }

    pub fn leave_room(&self, session_id: Uuid, room: &str) {
        if let Some(mut session) = self.sessions.get_mut(&session_id) {
            session.rooms.remove(room);
        }
        if let Some(mut members) = self.rooms.get_mut(room) {
            members.remove(&session_id);
            if members.is_empty() {
                drop(members);
                self.rooms.remove(room);
            }
        }
    }

    pub fn broadcast_to_room(
        &self,
        room: &str,
        envelope: &ServerEnvelope,
        exclude_session: Option<Uuid>,
    ) -> usize {
        let Ok(payload) = serde_json::to_string(envelope) else {
            return 0;
        };

        let Some(members) = self.rooms.get(room) else {
            return 0;
        };

        let mut delivered = 0;
        for &sid in members.iter() {
            if Some(sid) == exclude_session {
                continue;
            }
            if let Some(session) = self.sessions.get(&sid) {
                if session.tx.try_send(Message::Text(payload.clone())).is_ok() {
                    delivered += 1;
                }
            }
        }
        delivered
    }

    pub fn broadcast_all(
        &self,
        envelope: &ServerEnvelope,
        exclude_session: Option<Uuid>,
    ) -> usize {
        let Ok(payload) = serde_json::to_string(envelope) else {
            return 0;
        };

        let mut delivered = 0;
        for entry in self.sessions.iter() {
            if Some(*entry.key()) == exclude_session {
                continue;
            }
            if entry
                .value()
                .tx
                .try_send(Message::Text(payload.clone()))
                .is_ok()
            {
                delivered += 1;
            }
        }
        delivered
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn test_state() -> SharedState {
        AppState::new(Config {
            port: 8080,
            jwt_secret: "test_secret".to_string(),
            internal_secret: None,
        })
    }

    #[test]
    fn multi_tab_presence_only_marks_offline_on_last_disconnect() {
        let state = test_state();
        let (tx1, _rx1) = mpsc::channel(8);
        let (tx2, _rx2) = mpsc::channel(8);
        let s1 = Uuid::new_v4();
        let s2 = Uuid::new_v4();

        assert!(state.register_session(s1, 10, "alice".to_string(), tx1));
        assert!(!state.register_session(s2, 10, "alice".to_string(), tx2));
        assert_eq!(*state.online_users.get(&10).unwrap(), 2);

        // First tab closes -> user stays online
        assert_eq!(state.unregister_session(s1), None);
        assert_eq!(*state.online_users.get(&10).unwrap(), 1);

        // Second tab closes -> user goes offline
        assert_eq!(state.unregister_session(s2), Some(10));
        assert!(state.online_users.get(&10).is_none());
    }

    #[test]
    fn room_broadcast_delivers_and_respects_exclusion() {
        let state = test_state();
        let (tx1, mut rx1) = mpsc::channel(8);
        let (tx2, mut rx2) = mpsc::channel(8);
        let s1 = Uuid::new_v4();
        let s2 = Uuid::new_v4();

        state.register_session(s1, 1, "alice".to_string(), tx1);
        state.register_session(s2, 2, "bob".to_string(), tx2);

        state.join_room(s1, "channel:5");
        state.join_room(s2, "channel:5");

        let env = ServerEnvelope::new("user_typing", json!({"userId": 1, "channelId": 5}));
        let count = state.broadcast_to_room("channel:5", &env, Some(s1));

        assert_eq!(count, 1);
        assert!(rx1.try_recv().is_err());
        assert!(rx2.try_recv().is_ok());

        state.leave_room(s2, "channel:5");
        let count_after_leave = state.broadcast_to_room("channel:5", &env, Some(s1));
        assert_eq!(count_after_leave, 0);
    }
}
