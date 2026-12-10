# RideCircle

Group-riding companion for long-distance riders. Pure-Rust fullstack: one language for the client, the server and the API between them, built on [Dioxus 0.7](https://dioxuslabs.com).

## Features

- **Plan rides** — waypoints with GPS capture, auto-computed distance and duration, public or invite-only
- **Join by invite code** — short unambiguous codes (`RC-482KZ`), rate-limited, accepted with or without the prefix
- **Ride live** — WebSocket rooms per ride: throttled position sharing, stop/fuel/hazard/slow/regroup pings, room chat, push-to-talk signaling
- **Stay safe** — arm-then-confirm SOS with GPS position, persisted alert history, captain and admin resolve flows
- **Formation** — Captain / Rider / Sweep / Pillion roles with captain assignment; captain first, sweep last
- **Community** — riding clubs with join/leave, upcoming public rides
- **Garage** — bike profile and a personal pre-ride checklist
- **Offline-first map** — self-contained SVG vector map, no external tile servers, works with zero signal
- **Admin console** (`/admin`) — platform stats, live room monitor with force-finish, SOS queue, user role management
- **Light & dark themes** — KISS token system (crimson = action, SOS red = danger, amber = route, teal = live), self-hosted Poppins / Lato / Red Hat Mono, pre-paint theme boot (no flash)

## Architecture

| Layer | Technology |
|---|---|
| Client | Dioxus 0.7 web (wasm), Tailwind v4 tokens, offline SVG map |
| Server | Dioxus server functions on Axum |
| Database | SQLite in WAL mode, embedded migrations, 12 tables |
| Auth | argon2id password hashing, HttpOnly session cookies (30 days, purged) |
| Realtime | WebSocket rooms keyed by ride id (tokio broadcast), membership-gated |
| Domain | Shared pure logic with 30 unit tests (geo, invites, formation, protocol) |

Every feature is backed by real data — there are no demo fixtures, seeded
fake rides, or mock users anywhere in the codebase.

### The first account is the admin

The very first user to register becomes the platform admin and can open
`/admin`. Everyone after is a rider; admins can promote users from the
Users panel.

### Safety honesty

- SOS delivery requires connectivity; with no signal nothing can be sent
  (the UI says so). It is not a substitute for emergency services.
- Push-to-talk broadcasts *who is talking* — audio transport is a future
  milestone.
- Positions are ephemeral (in-memory) and only visible inside a joined ride.

## Running

### Windows — one command

```bat
install_and_run.bat
```

Double-click or run it from a terminal: it installs every requirement
automatically (Rust stable + wasm32 target, the MSVC Build Tools linker with
a GNU-toolchain fallback, and dx 0.7.11 from a prebuilt binary, compiling it
from source only as a last resort) and then starts the dev server on
http://localhost:8080. Finished steps are skipped on re-run, so it is safe
to run again after an interrupted install. Modes:

| Command | What it does |
|---|---|
| `install_and_run.bat` / `dev` | install everything, dev server with hot reload |
| `install_and_run.bat prod` | production build via `scripts\deploy.bat`, then run it |
| `install_and_run.bat check` | install everything, run checks + tests, exit |

The **first account you register becomes the platform admin** (`/admin`).

### macOS / Linux

```bash
cargo install dioxus-cli --version 0.7.11   # or use a prebuilt dx binary
dx serve --platform web                     # dev server on http://localhost:8080
```

Production:

```bash
scripts/deploy.sh                           # web bundle + release server (Linux/macOS)
scripts/deploy.bat                          # same on Windows
./target/release/ridecircle                 # serves the app + API
```

The server stores its database in `ridecircle.db` next to the working
directory (WAL mode). For a real deployment, put HTTPS in front of the
server — geolocation and cookies both expect a secure origin.

## Repository layout

```
ridecircle/
├─ assets/        # fonts, favicon, theme boot script
├─ migrations/    # embedded SQL migrations
├─ src/
│  ├─ domain/     # shared models + pure logic + tests
│  ├─ server/     # REST + WebSocket server, db, auth, realtime hub
│  ├─ components/ # design system
│  ├─ views/      # the ten screens + admin
│  └─ session.rs  # client state (session, GPS)
└─ tailwind.css   # root token stylesheet
```

## Verification

- `cargo check` and `cargo clippy` are clean on both the web and server targets
- `cargo test` runs 30 unit tests over the domain layer
- Both themes were screenshot-verified per screen in a real browser

## Status

Milestones are in the commit history; this branch is the complete v1.
