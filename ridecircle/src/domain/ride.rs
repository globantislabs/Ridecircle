//! Ride model, roles and formation logic.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A member's role within a ride. Meaning is fixed:
/// Captain leads, Sweep rides last, Pillion is a passenger, Rider is everyone else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RideRole {
    Captain,
    #[default]
    Rider,
    Sweep,
    Pillion,
}

impl RideRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            RideRole::Captain => "captain",
            RideRole::Rider => "rider",
            RideRole::Sweep => "sweep",
            RideRole::Pillion => "pillion",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "captain" => Some(RideRole::Captain),
            "rider" => Some(RideRole::Rider),
            "sweep" => Some(RideRole::Sweep),
            "pillion" => Some(RideRole::Pillion),
            _ => None,
        }
    }

    /// Formation rank: lower sorts earlier. Captain leads, Sweep closes.
    pub fn formation_rank(&self) -> u8 {
        match self {
            RideRole::Captain => 0,
            RideRole::Rider | RideRole::Pillion => 1,
            RideRole::Sweep => 2,
        }
    }
}

/// Lifecycle of a ride.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RideStatus {
    #[default]
    Planning,
    Scheduled,
    Live,
    Completed,
    Cancelled,
}

impl RideStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            RideStatus::Planning => "planning",
            RideStatus::Scheduled => "scheduled",
            RideStatus::Live => "live",
            RideStatus::Completed => "completed",
            RideStatus::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "planning" => Some(RideStatus::Planning),
            "scheduled" => Some(RideStatus::Scheduled),
            "live" => Some(RideStatus::Live),
            "completed" => Some(RideStatus::Completed),
            "cancelled" => Some(RideStatus::Cancelled),
            _ => None,
        }
    }

    /// Members may join before the ride is live or finished.
    pub fn is_joinable(&self) -> bool {
        matches!(self, RideStatus::Planning | RideStatus::Scheduled)
    }
}

/// A planned group ride. This is the wire shape shared by client and server.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ride {
    pub id: i64,
    pub captain_id: i64,
    pub title: String,
    pub description: String,
    pub distance_km: f64,
    pub duration_min: u32,
    pub starts_at: DateTime<Utc>,
    pub invite_code: String,
    pub status: RideStatus,
    pub rider_count: u32,
    pub created_at: DateTime<Utc>,
}

/// A waypoint along a ride's route, in visit order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RideStop {
    pub id: i64,
    pub ride_id: i64,
    pub seq: u32,
    pub name: String,
    pub lat: f64,
    pub lng: f64,
}

/// Membership of one user in one ride.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RideMember {
    pub ride_id: i64,
    pub user_id: i64,
    pub display_name: String,
    pub role: RideRole,
    pub joined_at: DateTime<Utc>,
}

/// Formation order for a live ride: Captain first, Sweep last, everyone else
/// in join order (ties broken by user id for determinism).
pub fn formation_order(members: &mut [RideMember]) {
    members.sort_by(|a, b| {
        a.role
            .formation_rank()
            .cmp(&b.role.formation_rank())
            .then_with(|| a.joined_at.cmp(&b.joined_at))
            .then_with(|| a.user_id.cmp(&b.user_id))
    });
}

/// Validate a ride title at creation time (server re-checks; client previews).
pub fn valid_title(title: &str) -> bool {
    let t = title.trim();
    !t.is_empty() && t.chars().count() <= 80
}

/// Validate a waypoint name.
pub fn valid_stop_name(name: &str) -> bool {
    let n = name.trim();
    !n.is_empty() && n.chars().count() <= 60
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn member(id: i64, role: RideRole, minute: u32) -> RideMember {
        RideMember {
            ride_id: 1,
            user_id: id,
            display_name: format!("rider{id}"),
            role,
            joined_at: Utc.with_ymd_and_hms(2026, 1, 1, 10, minute, 0).unwrap(),
        }
    }

    #[test]
    fn formation_puts_captain_first_and_sweep_last() {
        let mut members = vec![
            member(3, RideRole::Sweep, 5),
            member(4, RideRole::Rider, 1),
            member(1, RideRole::Captain, 0),
            member(2, RideRole::Rider, 3),
        ];
        formation_order(&mut members);
        assert_eq!(members[0].role, RideRole::Captain);
        assert_eq!(members[1].user_id, 4); // rider, joined earlier (min 1)
        assert_eq!(members[2].user_id, 2);
        assert_eq!(members[3].role, RideRole::Sweep);
    }

    #[test]
    fn join_tie_broken_by_user_id() {
        let mut members = vec![member(9, RideRole::Rider, 4), member(5, RideRole::Rider, 4)];
        formation_order(&mut members);
        assert_eq!(members[0].user_id, 5);
        assert_eq!(members[1].user_id, 9);
    }

    #[test]
    fn status_joinability() {
        assert!(RideStatus::Planning.is_joinable());
        assert!(RideStatus::Scheduled.is_joinable());
        assert!(!RideStatus::Live.is_joinable());
        assert!(!RideStatus::Completed.is_joinable());
        assert!(!RideStatus::Cancelled.is_joinable());
    }

    #[test]
    fn role_round_trips_through_str() {
        for role in [
            RideRole::Captain,
            RideRole::Rider,
            RideRole::Sweep,
            RideRole::Pillion,
        ] {
            assert_eq!(RideRole::parse(role.as_str()), Some(role));
        }
        assert_eq!(RideRole::parse("nope"), None);
    }

    #[test]
    fn title_validation() {
        assert!(valid_title("Coast Run"));
        assert!(!valid_title("   "));
        assert!(!valid_title(&"x".repeat(81)));
        assert!(valid_stop_name("Shell Jodhpur"));
        assert!(!valid_stop_name(""));
    }
}
