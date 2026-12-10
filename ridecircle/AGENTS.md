# AGENTS.md — RideCircle contributor guide

RideCircle is a pure-Rust fullstack app: Dioxus 0.7 (web client + Axum server
+ server functions), SQLite (WAL), argon2 auth, WebSocket ride rooms.

## Layout

```
assets/            fonts (self-hosted woff2), favicon, theme boot script
migrations/        embedded SQL migrations (run once on first DB use)
src/
  main.rs          entrypoint, route tree, providers (theme, session, GPS)
  domain/          shared models + pure logic (client & server), unit tests
  server/
    api.rs         REST server functions (auth, rides, SOS, clubs, garage, admin)
    live.rs        WebSocket endpoint for ride rooms
    hub.rs         in-memory realtime hub (rooms, positions)
    auth.rs        argon2 hashing + cookie sessions
    db.rs          pool (Lazy), row mappers, migrations
  session.rs       client app state: signed-in user + device GPS
  components/      design system (ui, cards, icons, map, controls, theme, nav)
  views/           the ten screens + admin console
tailwind.css       root Tailwind v4 input (dx compiles it to assets/tailwind.css)
```

## Commands

```bash
dx serve --platform web        # dev server (client + server, hot reload)
dx build --web                 # production web bundle in dist/
cargo check                    # lint the web client
cargo check --no-default-features --features server   # lint the server
cargo clippy                   # lints (clean on both targets)
cargo test                     # domain unit tests
```

Windows users run `install_and_run.bat` instead (auto-installs Rust, the
linker and dx, then serves; `prod` and `check` modes exist — see README).

## Conventions

- Dioxus 0.7 APIs only (`#[component]`, signals, `use_resource`); the old
  `cx`/`use_state` API is gone.
- Server-only code (sqlx, argon2, hub) lives in `src/server/` behind
  `#[cfg(feature = "server")]`; server-function bodies are replaced by HTTP
  stubs on the client, so their signatures must stay serializable.
- Colors and fonts come from the token stylesheet only — never raw hex in
  `.rs` files. Crimson = action, SOS red = fill-only danger, amber = route,
  teal = live people. Light and dark are both first-class.
- Controls are at least 48 px tall (56 px for SOS/PTT) for gloved hands.
- Class names must be complete literals so Tailwind can see them.
- Safety copy stays honest: no signal means no alert delivery; PTT is
  signaling-only (audio transport is a future milestone).
