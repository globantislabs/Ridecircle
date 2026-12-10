# 01. Setup, project layout, dx CLI

## Contents
- Install
- Create a project
- Cargo features per platform
- dx commands
- Dioxus.toml
- Recommended folder layout

## Install

```bash
rustup update stable
cargo install dioxus-cli --locked        # or: cargo binstall dioxus-cli
dx --version                             # must match the dioxus crate (0.7.x)
```

If `dx` and the `dioxus` crate versions differ, builds break in confusing ways.
Fix by installing the matching CLI: `cargo install dioxus-cli@0.7.11 --locked`
(CLI-only patch releases exist, so the CLI patch number can be ahead of the library).

Mobile toolchains:
- Android: Android Studio, SDK + NDK, `rustup target add aarch64-linux-android` (and emulator targets as the template asks).
- iOS: a Mac with Xcode, `rustup target add aarch64-apple-ios aarch64-apple-ios-sim`.
- Windows/Linux machines cannot build iOS.

## Create a project

```bash
dx new ridecircle        # choose the template with router (and fullstack if asked)
cd ridecircle
dx serve --platform web
```

Always start from `dx new` and copy its structure. Do not hand-write Cargo
features from memory; templates are the source of truth for the installed version.

## Cargo features (typical 0.7 shape; confirm against the template)

```toml
[dependencies]
dioxus = { version = "0.7", features = ["router"] }   # add "fullstack" for server functions

[features]
default = ["web"]
web = ["dioxus/web"]
desktop = ["dioxus/desktop"]
mobile = ["dioxus/mobile"]
server = ["dioxus/server"]
```

Rules:
- Exactly one renderer feature is active per build (`web`, `desktop`, `mobile`).
- Fullstack apps add the `server` feature for the server build; server-only crates
  (axum, tokio, sqlx) are `optional = true` and enabled by `server`.
- Use `cargo add` for any extra crate.

## dx commands

| Command | Use |
|---|---|
| `dx serve` / `dx serve --platform web` | dev server with hot reload (fastest UI loop) |
| `dx serve --platform desktop` | native window |
| `dx serve --platform android` / `ios` | emulator or device |
| `dx serve --hotpatch` | experimental Rust hot-patching (Subsecond) |
| `dx build` | build without running |
| `dx bundle --release` | production bundle / installers (check `dx bundle --help` for per-platform flags) |
| `dx check` | lint rsx and common mistakes |
| `dx fmt` | format rsx blocks |
| `dx components list` / `add <name>` | component registry (see file 07) |
| `dx --help` | list everything; prefer this over guessing flags |

`dx serve` starts Tailwind automatically when a `tailwind.css` exists in the project root.
Press `d` in the `dx serve` terminal to attach the debugger (0.7).

## Dioxus.toml (project config)

Controls app title, bundle identifier, icons, and mobile permissions. Typical sections:

```toml
[application]

[web.app]
title = "RideCircle"

[bundle]
identifier = "com.ridecircle.app"
publisher = "RideCircle"

[permissions]
location = { precision = "fine", description = "Show your position to your riding group." }
```

The CLI maps `[permissions]` to Android manifest entries and iOS Info.plist keys.
Check the docs for the full key list before adding others (camera, microphone, notifications).

## Recommended folder layout

```
ridecircle/
  Cargo.toml
  Dioxus.toml
  tailwind.css            # Tailwind input + design tokens (root)
  assets/                 # images, fonts, generated tailwind output, icons
  src/
    main.rs               # launch, App, Route enum
    routes/               # one file per screen
    components/           # small reusable UI pieces
    domain/               # pure Rust models + logic + unit tests
    services/             # api calls, storage, location (platform edges)
    server/               # #[cfg(feature = "server")] db, auth, handlers
```

Keep `domain/` free of UI and platform code so it is easy to test.
