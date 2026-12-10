//! Realtime ride rooms: the in-memory broadcast hub. Rooms are keyed by
//! ride id; positions are kept in memory only (ephemeral telemetry) while
//! pings, chat and SOS messages are also persisted to SQLite.

use std::collections::HashMap;
use std::sync::LazyLock;

use dioxus::fullstack::ServerFnError;
use tokio::sync::{broadcast, Mutex};

use crate::domain::{
    ChatMessage, ClientMsg, LiveMember, RideRole, ServerMsg, SosAlert, POSITION_MIN_INTERVAL_MS,
    should_send_position, valid_chat_body, valid_sos_note,
};

use super::db::{member_of, DB, SqlResultExt};
use sqlx::Row;

/// Per-room broadcast channel. Rooms are removed once the last subscriber
/// leaves so the hub never grows unbounded.
struct Room {
    tx: broadcast::Sender<String>,
}

/// The realtime hub: rooms + last known positions per ride.
pub struct LiveHub {
    rooms: Mutex<HashMap<i64, Room>>,
    /// ride_id -> user_id -> (lat, lng, at_ms)
    positions: Mutex<HashMap<i64, HashMap<i64, RiderFix>>>,
}

/// One rider's last known fix: (lat, lng, at_ms).
pub type RiderFix = (f64, f64, i64);

pub static LIVE: LazyLock<LiveHub> = LazyLock::new(|| LiveHub {
    rooms: Mutex::new(HashMap::new()),
    positions: Mutex::new(HashMap::new()),
});

/// Timestamp in milliseconds (used across the wire protocol).
pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

impl LiveHub {
    /// Subscribe to a room, creating it if needed.
    pub async fn subscribe(&self, ride_id: i64) -> broadcast::Receiver<String> {
        let mut rooms = self.rooms.lock().await;
        let room = rooms
            .entry(ride_id)
            .or_insert_with(|| Room { tx: broadcast::channel(512).0 });
        room.tx.subscribe()
    }

    /// Broadcast a message to every member of the room. Removes the room
    /// when nobody is listening anymore.
    pub async fn publish(&self, ride_id: i64, msg: &ServerMsg) {
        let json = match serde_json::to_string(msg) {
            Ok(j) => j,
            Err(_) => return,
        };
        let mut rooms = self.rooms.lock().await;
        if let Some(room) = rooms.get(&ride_id) {
            // Drop stale receivers silently; nobody listening is not an error.
            _ = room.tx.send(json);
            if room.tx.receiver_count() == 0 {
                rooms.remove(&ride_id);
                self.positions.lock().await.remove(&ride_id);
            }
        }
    }

    /// Record a rider's last known position for a ride.
    pub async fn set_position(&self, ride_id: i64, user_id: i64, lat: f64, lng: f64, at_ms: i64) {
        let mut positions = self.positions.lock().await;
        positions
            .entry(ride_id)
            .or_default()
            .insert(user_id, (lat, lng, at_ms));
    }

    /// A rider's last known position, if any.
    pub async fn last_position(&self, ride_id: i64, user_id: i64) -> Option<RiderFix> {
        self.positions
            .lock()
            .await
            .get(&ride_id)
            .and_then(|m| m.get(&user_id))
            .copied()
    }

    /// Drop a rider's position when they leave the room.
    pub async fn remove_member(&self, ride_id: i64, user_id: i64) {
        if let Some(m) = self.positions.lock().await.get_mut(&ride_id) {
            m.remove(&user_id);
        }
    }

    /// Live rooms summary for the admin console: ride id -> connected riders.
    pub async fn admin_room_summary(&self) -> Vec<(i64, usize)> {
        self.rooms
            .lock()
            .await
            .iter()
            .map(|(id, room)| (*id, room.tx.receiver_count()))
            .collect()
    }
}

/// Build the RoomState snapshot from persisted members + live positions.
pub async fn room_snapshot(ride_id: i64) -> Result<ServerMsg, ServerFnError> {
    let rows = sqlx::query(
        r#"SELECT rm.ride_id, rm.user_id, rm.role, rm.joined_at, u.display_name
           FROM ride_members rm JOIN users u ON u.id = rm.user_id
           WHERE rm.ride_id = ? ORDER BY rm.joined_at"#,
    )
    .bind(ride_id)
    .fetch_all(&*DB)
    .await
    .sfe()?;

    let positions = LIVE.positions.lock().await;
    let ride_positions = positions.get(&ride_id);
    let members = rows
        .iter()
        .map(|row| {
            let m = member_of(row);
            let pos = ride_positions.and_then(|p| p.get(&m.user_id)).copied();
            LiveMember {
                user_id: m.user_id,
                display_name: m.display_name,
                role: m.role,
                lat: pos.map(|p| p.0),
                lng: pos.map(|p| p.1),
                last_seen_ms: pos.map(|p| p.2).unwrap_or(0),
            }
        })
        .collect();
    drop(positions);
    Ok(ServerMsg::RoomState { members })
}

/// Verify that a user is a member of a ride; return their role.
pub async fn member_role(ride_id: i64, user_id: i64) -> Result<Option<RideRole>, ServerFnError> {
    let row = sqlx::query("SELECT role FROM ride_members WHERE ride_id = ? AND user_id = ?")
        .bind(ride_id)
        .bind(user_id)
        .fetch_optional(&*DB)
        .await
        .sfe()?;
    Ok(row.and_then(|r| {
        let s: String = r.get("role");
        RideRole::parse(&s)
    }))
}

/// Handle one message from a rider. Returns false when the socket should close.
pub async fn handle_client_msg(ride_id: i64, user_id: i64, role: &RideRole, msg: ClientMsg) -> bool {
    match msg {
        ClientMsg::Position { lat, lng } => {
            if !lat.is_finite() || !lng.is_finite() || lat.abs() > 90.0 || lng.abs() > 180.0 {
                _ = LIVE
                    .publish(ride_id, &ServerMsg::Rejected { reason: "Invalid coordinates".into() })
                    .await;
                return true;
            }
            let at = now_ms();
            let last = LIVE.last_position(ride_id, user_id).await.map(|p| p.2);
            if !should_send_position(last, at, POSITION_MIN_INTERVAL_MS) {
                _ = LIVE
                    .publish(ride_id, &ServerMsg::Rejected { reason: "Too frequent".into() })
                    .await;
                return true;
            }
            LIVE.set_position(ride_id, user_id, lat, lng, at).await;
            LIVE.publish(ride_id, &ServerMsg::Position { rider_id: user_id, lat, lng, at_ms: at })
                .await;
        }
        ClientMsg::Ping { kind } => {
            let kind_str = kind.as_str();
            let res = sqlx::query("INSERT INTO pings (ride_id, user_id, kind) VALUES (?, ?, ?)")
                .bind(ride_id)
                .bind(user_id)
                .bind(kind_str)
                .execute(&*DB)
                .await;
            if res.is_ok() {
                let name = display_name(user_id).await;
                LIVE.publish(
                    ride_id,
                    &ServerMsg::Ping { rider_id: user_id, name, kind, at_ms: now_ms() },
                )
                .await;
            }
        }
        ClientMsg::Chat { body } => {
            if !valid_chat_body(&body) {
                _ = LIVE
                    .publish(ride_id, &ServerMsg::Rejected { reason: "Message must be 1-280 characters".into() })
                    .await;
                return true;
            }
            let res = sqlx::query("INSERT INTO chat_messages (ride_id, user_id, body) VALUES (?, ?, ?)")
                .bind(ride_id)
                .bind(user_id)
                .bind(body.trim())
                .execute(&*DB)
                .await;
            if let Ok(res) = res {
                let name = display_name(user_id).await;
                LIVE.publish(
                    ride_id,
                    &ServerMsg::Chat {
                        msg: ChatMessage {
                            id: res.last_insert_rowid(),
                            rider_id: user_id,
                            name,
                            body: body.trim().to_string(),
                            at_ms: now_ms(),
                        },
                    },
                )
                .await;
            }
        }
        ClientMsg::Sos { note } => {
            if !valid_sos_note(&note) {
                _ = LIVE
                    .publish(ride_id, &ServerMsg::Rejected { reason: "SOS note too long".into() })
                    .await;
                return true;
            }
            let pos = LIVE.last_position(ride_id, user_id).await;
            let res = sqlx::query(
                "INSERT INTO sos_alerts (ride_id, user_id, note, lat, lng) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(ride_id)
            .bind(user_id)
            .bind(note.trim())
            .bind(pos.map(|p| p.0))
            .bind(pos.map(|p| p.1))
            .execute(&*DB)
            .await;
            if let Ok(res) = res {
                let name = display_name(user_id).await;
                LIVE.publish(
                    ride_id,
                    &ServerMsg::Sos {
                        alert: SosAlert {
                            id: res.last_insert_rowid(),
                            ride_id,
                            rider_id: user_id,
                            name,
                            note: note.trim().to_string(),
                            lat: pos.map(|p| p.0),
                            lng: pos.map(|p| p.1),
                            at_ms: now_ms(),
                        },
                    },
                )
                .await;
            }
        }
        ClientMsg::Talking { active } => {
            // PTT signaling only; audio transport is a future milestone.
            _ = LIVE.publish(ride_id, &ServerMsg::Talking { rider_id: user_id, active }).await;
        }
    }
    let _ = role;
    true
}

/// Look up a display name once (avoids N queries per broadcast).
pub async fn display_name(user_id: i64) -> String {
    sqlx::query("SELECT display_name FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&*DB)
        .await
        .ok()
        .flatten()
        .and_then(|r| r.try_get::<String, _>("display_name").ok())
        .unwrap_or_else(|| format!("Rider {user_id}"))
}
