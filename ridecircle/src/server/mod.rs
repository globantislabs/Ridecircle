//! Server-only code. Everything in this tree is gated behind the `server`
//! feature and never compiled into the client bundle.

#[cfg(feature = "server")]
pub mod api;
#[cfg(feature = "server")]
pub mod auth;
#[cfg(feature = "server")]
pub mod db;
#[cfg(feature = "server")]
pub mod live;
