//! Server code. The `api` and `live` modules define server functions: they
//! compile for BOTH client and server (the macro swaps the body — client gets
//! an HTTP stub). `db`, `auth` and `hub` are server-only implementation
//! modules gated behind the `server` feature.

pub mod api;
pub mod live;

#[cfg(feature = "server")]
pub mod auth;
#[cfg(feature = "server")]
pub mod db;
#[cfg(feature = "server")]
pub mod hub;
