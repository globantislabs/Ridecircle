//! Realtime room protocol: messages exchanged over the ride WebSocket
//! plus the shared throttle rules. These types cross the wire, so every
//! field must be plain serializable data.

use serde::{Deserialize, Serialize};

/// How often a rider may push a position update to the room (milliseconds).
pub const POSITION_MIN_INTERVAL_MS: i64 = 3_000;

/// What a rider signals with the ping button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)] // enum completeness; every kind is sendable
pub enum PingKind {
    Stop,
    Fuel,
    Hazard,
    Slow,
    Regroup,
}

impl PingKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PingKind::Stop => "stop",
            PingKind::Fuel => "fuel",
            PingKind::Hazard => "hazard",
            PingKind::Slow => "slow",
            PingKind::Regroup => "regroup",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "stop" => Some(PingKind::Stop),
            "fuel" => Some(PingKind::Fuel),
            "hazard" => Some(PingKind::Hazard),
            "slow" => Some(PingKind::Slow),
            "regroup" => Some(PingKind::Regroup),
            _ => None,
        }
    }
}

/// Client -> server messages.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Share my current position (throttled by the sender).
    Position { lat: f64, lng: f64 },
    /// Broadcast a ping to the room.
    Ping { kind: PingKind },
    /// Send a chat line to the room.
    Chat { body: String },
    /// Raise an SOS alert with an optional note.
    Sos { note: String },
    /// Push-to-talk signal (who is talking right now; audio transport is out of scope).
    Talking { active: bool },
}

/// Server -> client messages.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    /// Snapshot sent right after joining: everyone currently in the room.
    RoomState { members: Vec<LiveMember> },
    /// A rider's position changed.
    Position { rider_id: i64, lat: f64, lng: f64, at_ms: i64 },
    /// A ping was raised.
    Ping { rider_id: i64, name: String, kind: PingKind, at_ms: i64 },
    /// A chat line arrived.
    Chat { msg: ChatMessage },
    /// An SOS alert was raised.
    Sos { alert: SosAlert },
    /// A rider started or stopped talking (PTT signaling).
    Talking { rider_id: i64, active: bool },
    /// Somebody joined the room.
    MemberJoined { member: LiveMember },
    /// Somebody left the room (closed socket or navigated away).
    MemberLeft { rider_id: i64 },
    /// The server rejected an action (bad input, not a member, throttled).
    Rejected { reason: String },
}

/// A rider as seen by the room: identity, role and last known position.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LiveMember {
    pub user_id: i64,
    pub display_name: String,
    pub role: crate::domain::ride::RideRole,
    #[serde(default)]
    pub lat: Option<f64>,
    #[serde(default)]
    pub lng: Option<f64>,
    pub last_seen_ms: i64,
}

/// A chat line in a ride room.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: i64,
    pub rider_id: i64,
    pub name: String,
    pub body: String,
    pub at_ms: i64,
}

/// An SOS alert raised during a ride. Coordinates are the rider's last
/// known GPS fix and may be absent when they never shared a position.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SosAlert {
    pub id: i64,
    pub ride_id: i64,
    pub rider_id: i64,
    pub name: String,
    pub note: String,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub at_ms: i64,
}

/// Shared throttle rule for position updates: send only if at least
/// `min_interval_ms` elapsed since the last accepted update.
pub fn should_send_position(last_sent_ms: Option<i64>, now_ms: i64, min_interval_ms: i64) -> bool {
    match last_sent_ms {
        None => true,
        Some(last) => now_ms.saturating_sub(last) >= min_interval_ms,
    }
}

/// Validate a chat body: 1..=280 visible chars.
pub fn valid_chat_body(body: &str) -> bool {
    let t = body.trim();
    !t.is_empty() && t.chars().count() <= 280
}

/// Validate an SOS note (optional text, max 200 chars).
pub fn valid_sos_note(note: &str) -> bool {
    note.chars().count() <= 200
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throttle_first_and_interval() {
        assert!(should_send_position(None, 1_000, POSITION_MIN_INTERVAL_MS));
        assert!(should_send_position(Some(0), POSITION_MIN_INTERVAL_MS, POSITION_MIN_INTERVAL_MS));
        assert!(!should_send_position(
            Some(1_000),
            1_000 + POSITION_MIN_INTERVAL_MS - 1,
            POSITION_MIN_INTERVAL_MS
        ));
        assert!(should_send_position(
            Some(1_000),
            1_000 + POSITION_MIN_INTERVAL_MS,
            POSITION_MIN_INTERVAL_MS
        ));
    }

    #[test]
    fn throttle_never_panics_on_backward_clock() {
        assert!(!should_send_position(Some(5_000), 4_000, POSITION_MIN_INTERVAL_MS));
    }

    #[test]
    fn ping_kind_round_trips() {
        for kind in [
            PingKind::Stop,
            PingKind::Fuel,
            PingKind::Hazard,
            PingKind::Slow,
            PingKind::Regroup,
        ] {
            assert_eq!(PingKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(PingKind::parse("nope"), None);
    }

    #[test]
    fn msg_serde_uses_tagged_json() {
        let msg = ClientMsg::Position { lat: 1.0, lng: 2.0 };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains(r#""type":"position""#), "{json}");
        let back: ClientMsg = serde_json::from_str(&json).unwrap();
        assert_eq!(back, msg);

        let msg = ServerMsg::Rejected { reason: "slow down".into() };
        let back: ServerMsg = serde_json::from_str(&serde_json::to_string(&msg).unwrap()).unwrap();
        assert_eq!(back, msg);
    }

    #[test]
    fn chat_and_sos_validation() {
        assert!(valid_chat_body("water stop ahead"));
        assert!(!valid_chat_body("   "));
        assert!(!valid_chat_body(&"a".repeat(281)));
        assert!(valid_sos_note(""));
        assert!(valid_sos_note(&"n".repeat(200)));
        assert!(!valid_sos_note(&"n".repeat(201)));
    }
}
