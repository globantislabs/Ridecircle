//! Club and community models shared by client and server.

use serde::{Deserialize, Serialize};

/// A riding club (community group).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Club {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub member_count: u32,
    /// Whether the signed-in user is a member.
    pub is_member: bool,
}
