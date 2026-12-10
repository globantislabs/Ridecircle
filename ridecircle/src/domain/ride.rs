//! Ride model, roles and formation logic.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::geo::MapBounds;
use super::live::PingKind;

/// A member's role within a ride. Meaning is fixed:
/// Captain leads, Sweep rides last, Pillion is a passenger, Rider is everyone else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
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
#[allow(dead_code)]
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

    /// Whether a ride may transition from `self` to `next`.
    pub fn can_transition_to(&self, next: RideStatus) -> bool {
        matches!(
            (self, next),
            (RideStatus::Planning, RideStatus::Scheduled)
                | (RideStatus::Planning, RideStatus::Cancelled)
                | (RideStatus::Scheduled, RideStatus::Live)
                | (RideStatus::Scheduled, RideStatus::Cancelled)
                | (RideStatus::Live, RideStatus::Completed)
                | (RideStatus::Live, RideStatus::Cancelled)
        )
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

/// Everything the ride detail screen needs in one call.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RideDetail {
    pub ride: Ride,
    pub stops: Vec<RideStop>,
    pub members: Vec<RideMember>,
    /// The caller's role, `None` when they have not joined.
    pub my_role: Option<RideRole>,
    pub is_captain: bool,
}

/// Payload for creating a ride with its ordered waypoints.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NewRide {
    pub title: String,
    pub description: String,
    pub starts_at: DateTime<Utc>,
    pub is_public: bool,
    pub stops: Vec<NewStop>,
}

/// A waypoint supplied at creation / edit time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NewStop {
    pub name: String,
    pub lat: f64,
    pub lng: f64,
}

/// A historical ping with the rider's name attached.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PingEvent {
    pub id: i64,
    pub ride_id: i64,
    pub user_id: i64,
    pub name: String,
    pub kind: PingKind,
    pub at_ms: i64,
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

/// Validate WGS84 coordinates.
pub fn valid_coords(lat: f64, lng: f64) -> bool {
    lat.is_finite() && lng.is_finite() && lat.abs() <= 90.0 && lng.abs() <= 180.0
}

/// Recompute `seq` (0,1,2...) after stops were added or removed.
pub fn resequence(stops: &mut [RideStop]) {
    for (i, stop) in stops.iter_mut().enumerate() {
        stop.seq = (i + 1) as u32;
    }
}

/// Route distance in kilometers along the ordered stops.
pub fn route_distance_km(stops: &[NewStop]) -> f64 {
    let pts: Vec<(f64, f64)> = stops.iter().map(|s| (s.lat, s.lng)).collect();
    MapBounds::route_length_km(&pts)
}

/// Estimated ride duration: distance at a 45 km/h touring average plus
/// 10 minutes per intermediate stop. Honest estimate, clearly labeled in UI.
#[allow(dead_code)] // documented estimation model, also used by tests
pub const AVG_SPEED_KMH: f64 = 45.0;
#[allow(dead_code)]
pub const STOP_OVERHEAD_MIN: u32 = 10;

pub fn estimate_duration_min(distance_km: f64, stop_count: usize) -> u32 {
    let riding = crate::domain::geo::eta_minutes(distance_km, AVG_SPEED_KMH).unwrap_or(0);
    riding + (stop_count as u32) * STOP_OVERHEAD_MIN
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

    #[test]
    fn status_transitions() {
        assert!(RideStatus::Planning.can_transition_to(RideStatus::Scheduled));
        assert!(RideStatus::Planning.can_transition_to(RideStatus::Cancelled));
        assert!(RideStatus::Scheduled.can_transition_to(RideStatus::Live));
        assert!(RideStatus::Live.can_transition_to(RideStatus::Completed));
        assert!(RideStatus::Live.can_transition_to(RideStatus::Cancelled));
        assert!(!RideStatus::Planning.can_transition_to(RideStatus::Live));
        assert!(!RideStatus::Completed.can_transition_to(RideStatus::Live));
        assert!(!RideStatus::Cancelled.can_transition_to(RideStatus::Scheduled));
    }

    #[test]
    fn coords_validation() {
        assert!(valid_coords(26.2389, 73.0243));
        assert!(!valid_coords(95.0, 0.0));
        assert!(!valid_coords(0.0, 200.0));
        assert!(!valid_coords(f64::NAN, 0.0));
    }

    #[test]
    fn resequence_renumbers_from_one() {
        let mut stops = vec![
            RideStop { id: 1, ride_id: 1, seq: 3, name: "a".into(), lat: 0.0, lng: 0.0 },
            RideStop { id: 2, ride_id: 1, seq: 9, name: "b".into(), lat: 0.0, lng: 0.0 },
        ];
        resequence(&mut stops);
        assert_eq!(stops[0].seq, 1);
        assert_eq!(stops[1].seq, 2);
    }

    #[test]
    fn distance_and_duration_estimates() {
        let stops = vec![
            NewStop { name: "a".into(), lat: 0.0, lng: 0.0 },
            NewStop { name: "b".into(), lat: 1.0, lng: 0.0 },
        ];
        let d = route_distance_km(&stops);
        assert!((d - 111.19).abs() < 0.2, "got {d}");
        let t = estimate_duration_min(d, 1);
        assert_eq!(t, 148 + 10); // ~148 min riding + 10 stop overhead
    }
}
