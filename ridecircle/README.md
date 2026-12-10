# RideCircle

Group-riding companion for long-distance riders. Built as a pure-Rust fullstack application with [Dioxus 0.7](https://dioxuslabs.com) — one language for the client, the server, and the server functions that connect them.

## What it does

- **Plan rides** with waypoints, distances and roles (Captain / Rider / Sweep / Pillion)
- **Ride live** — join a ride with an invite code and share positions, pings and chat over WebSocket rooms
- **Stay safe** — SOS broadcasts reach every member and surface in an admin queue
- **Offline-first maps** — self-contained SVG vector map, no external tile servers
- **Admin console** at `/admin` — live ride monitor, SOS queue, platform stats

## Architecture

| Layer | Technology |
|---|---|
| Client | Dioxus 0.7 (web), Poppins / Lato / Red Hat Mono, light+dark themes |
| Server | Dioxus server functions, Axum internals |
| Database | SQLite (WAL mode) with migration runner |
| Auth | argon2 password hashing + server-side sessions |
| Realtime | WebSocket rooms: location, ping, chat, SOS broadcast |
| Maps | Self-hosted SVG vector tiles (offline-first) |

## Repository layout

```
ridecircle/
├─ assets/        # fonts, stylesheets, icons, map data
├─ src/
│  ├─ main.rs     # app entrypoint + router
│  ├─ components/ # shared UI (design system)
│  ├─ views/      # route screens
│  └─ server/     # server functions, db, realtime
```

## Development

```bash
dx serve          # fullstack dev server with hot reload
dx build --web    # production web bundle
cargo test        # domain logic + server tests
```

## Status

Work in progress — see commit history for milestones.
