//! Admin console data models (all read-only aggregates + queue items).

use serde::{Deserialize, Serialize};

use crate::domain::Ride;

/// Platform-wide counters for the admin dashboard.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdminStats {
    pub users: u32,
    pub rides: u32,
    pub live_rides: u32,
    pub connected_riders: u32,
    pub open_sos: u32,
    pub clubs: u32,
}

/// A ride currently running with its connected-rider count.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdminLiveRide {
    pub ride: Ride,
    pub connected: u32,
}
