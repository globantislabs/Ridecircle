//! RideCircle domain: shared models and pure logic compiled for both the
//! client and the server. No Dioxus, no database, no I/O in this module.

pub mod admin;
pub mod community;
pub mod garage;
pub mod geo;
pub mod invite;
pub mod live;
pub mod ride;
pub mod user;

pub use admin::*;
pub use community::*;
pub use garage::*;
pub use geo::*;
pub use invite::*;
pub use live::*;
pub use ride::*;
pub use user::*;
