# 05. Fullstack: server functions, axum, database, realtime

Docs: `/learn/0.7/essentials/fullstack/` (server_functions page), crates `dioxus-fullstack`
and `dioxus-server` on docs.rs, and the repo `examples/` folder.

## Contents
- Setup
- Server functions
- Path, query, body and extractors
- Calling from components
- Database and server-only code
- Auth
- Realtime (websockets)
- Mobile and desktop clients need a server URL
- Custom axum router
- Pitfalls

## Setup

```toml
[dependencies]
dioxus = { version = "0.7", features = ["router", "fullstack"] }
serde = { version = "1", features = ["derive"] }
axum = { version = "0.8", optional = true }
tokio = { version = "1", features = ["full"], optional = true }

[features]
server = ["dioxus/server", "dep:axum", "dep:tokio"]
web = ["dioxus/web"]
```
Add database crates the same way: `optional = true`, enabled only by `server`.
Use `cargo add --optional ...` then add `dep:` entries to the `server` feature.

Dev: `dx serve --platform web` runs client and server together (the CLI proxies the server).

## Server functions

A server function is a normal async Rust function that becomes an HTTP endpoint and a
client call. Requirements: `async`, returns `Result<T, E>` (the prelude `Result` works).

```rust
use dioxus::prelude::*;

#[get("/api/rides/{id}")]
async fn get_ride(id: u32) -> Result<Ride> {
    // runs on the server only
    todo!()
}

#[post("/api/rides")]
async fn create_ride(new_ride: NewRide) -> Result<Ride> {
    todo!()
}
```

Macros: `#[get]`, `#[post]`, `#[put]`, `#[delete]`, `#[patch]` (explicit method and path), and
`#[server]` (anonymous endpoint, older style). Prefer the explicit ones in new code.

Types sent over the wire must derive `Serialize` and `Deserialize`.
These structs should live in shared code (e.g. `domain/`) compiled for both client and server.

## Path, query, body and extractors

```rust
#[get("/api/products/{product}?color&quantity")]
async fn find(product: String, color: String, quantity: Option<i32>) -> Result<Vec<Product>> { todo!() }

#[post("/api/rides", headers: HeaderMap)]          // server-only extractor after the path
async fn create(ride: NewRide) -> Result<Ride> { /* use `headers` */ todo!() }
```
- `{name}` in the path and `?a&b` query names become function arguments.
- Extra extractors (`headers: HeaderMap`, a db handle, etc.) go after the path in the macro,
  and are server-only (not part of the client signature).
- Return types can be `Json<T>`, plain serializable `T`, `Text<String>`, bytes, streams, or any axum `IntoResponse`.

## Calling from components

```rust
let ride = use_resource(move || async move { get_ride(id).await });

rsx! {
    button {
        onclick: move |_| async move {
            if let Ok(r) = create_ride(draft()).await { /* update state, navigate */ }
        },
        "Create ride"
    }
}
```
Errors: show a friendly message; never display raw error strings to riders.

## Database and server-only code

- Put database code in `src/server/` behind `#[cfg(feature = "server")]`.
- Suggested: PostgreSQL with `sqlx` (async, compile-time-checked queries) or SQLite for a prototype.
- Create the pool once at startup and expose it to server functions with a server-side
  extractor/state (see the "axum integration" docs and `examples/`), not a global mutable.
- Migrations: `sqlx migrate` files in `migrations/`; run on server start in dev.
- Secrets (DB url, JWT key, map API keys) come from environment variables on the server only.

## Auth

- Sessions via secure HTTP-only cookies, or tokens in headers for native apps.
- Read them through server-side extractors (`headers: HeaderMap`, cookie jar crates).
- Every server function that touches user data must check the caller first.
- Hash passwords with `argon2`. Never roll your own crypto. Prefer social/phone login via a proven provider if allowed.
- Invite codes like `RIDE-482K`: store server-side, rate-limit join attempts, expire codes.

## Realtime (websockets)

Live group positions, push-to-talk signaling, SOS broadcast need realtime.
Dioxus 0.7 fullstack supports websockets as server functions (`Websocket` type in
`dioxus_fullstack`). Look at the repo's websocket example for exact syntax before writing code.
Design first:
- Message enum (`Position`, `Ping`, `Sos`, `JoinLeave`) shared by client and server.
- Rooms keyed by ride id; broadcast to members only.
- Throttle position updates (e.g. every 2 to 5 seconds) to save battery and data.
- Voice (push-to-talk) audio is a separate concern: use WebRTC or a hosted voice service; plan it as its own milestone.

## Mobile and desktop clients need a server URL

Web builds talk to the same origin. Native builds (Android, iOS, desktop) do not know where
the server is. Set the server base URL at startup for those targets (the fullstack crate
provides a `set_server_url` style API; verify exact name in docs.rs for `dioxus-fullstack`)
and read it from a build-time or config value. Use HTTPS in production. Android blocks plain
HTTP by default.

## Custom axum router

Need extra routes, middleware, CORS or static files? Build your own `axum::Router`, then add
the Dioxus app with `serve_dioxus_application` (`DioxusRouterExt`). In 0.7 there is also a
`dioxus::serve` entrypoint for server apps. Follow the docs page "Axum integration".

## Pitfalls

- Using server-only crates in client code: compile errors about `tokio`/`mio` on wasm. Gate with `cfg(feature = "server")`.
- Non-serializable types in signatures (e.g. `sqlx::PgPool`): keep them inside the server.
- Forgetting CORS when the native app calls a remote server.
- Blocking calls on the async server runtime: use async drivers or `spawn_blocking`.
- Returning huge lists: paginate (`?limit&cursor`).
