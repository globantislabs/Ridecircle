# 10. Troubleshooting, testing, debugging

## Contents
- Debugging order
- Compiler errors
- Runtime panics
- Blank screen / not updating
- Build and tooling problems
- Mobile-specific problems
- Testing

## Debugging order

1. Read the **first** compiler error, not the last. Fix it, rebuild.
2. `cargo check` for Rust errors; `dx check` for rsx problems; `cargo clippy` for hints.
3. Confirm `dx --version` matches the `dioxus` crate version.
4. For runtime issues open the browser console (web) or device logs (`adb logcat`, Xcode console).
5. Minimize: comment out half the screen to find the broken part.
6. Still stuck after two honest attempts: fetch the relevant docs page (`.../llms.txt`) and the
   repo `examples/`, then explain the cause to the owner.

## Compiler errors

| Message (shape) | Likely cause and fix |
|---|---|
| `cannot find function/component X` | Component not capitalized, not imported, or route variant name differs from component name |
| `the trait PartialEq is not implemented` for props | Add `#[derive(Clone, PartialEq)]` to the prop type |
| `cannot borrow as mutable` / `cannot assign twice` on a signal | Declare `let mut sig = use_signal(...)`; closures need `move` |
| `use of moved value` | Clone before moving into the closure, or use signals (they are `Copy`) |
| `expected Element, found ...` | Missing `rsx! { }` wrapper or trailing semicolon |
| `unresolved import dioxus::...` | Missing feature in `Cargo.toml` (`router`, `fullstack`, `web`...) |
| macro errors pointing into `rsx!` | Missing comma between attributes, unbalanced braces: run `dx fmt` to reveal structure |
| `Send`/`Sync` errors in server functions | Holding non-thread-safe values across `.await`; restructure or clone out |
| wasm build fails with `tokio`/`mio`/`openssl` | Server-only crate compiled for client: gate with `cfg(feature = "server")` and `optional = true` |
| `no method named suspend` | Wrong value type or missing `SuspenseBoundary`; check docs |

## Runtime panics

- `already borrowed` / `BorrowMutError`: reading and writing the same signal at once. Clone the
  value first (`let v = sig();`) then write.
- Hook order panics: a hook is inside `if`, `match`, loop or closure. Move it to the top.
- `ValueDroppedError`: a signal outlived its component. Create it higher up or use context.
- Router panic about `Outlet`: layout missing an `Outlet::<Route> {}` or `Outlet` used outside a router.
- Infinite re-render: an effect or memo writes to a signal it also reads.

## Blank screen or UI not updating

- Blank page on web: open console; usually a panic message. Also check the stylesheet/asset paths.
- UI does not update: you copied a value instead of reading the signal in rsx (use `"{sig}"` or `sig()`).
- Styles missing: Tailwind output not linked, or class names built dynamically.
- Works on web but not on phone: permission missing in `Dioxus.toml`, plain HTTP blocked, or a
  browser-only API used.
- Hot reload stuck: stop `dx serve`, run `cargo check`, restart.

## Build and tooling

- `dx` and crate version mismatch: reinstall the CLI to match.
- First build is slow; later builds are incremental. Use `--platform web` for fast loops.
- Android: confirm `ANDROID_HOME`, NDK installed, emulator running or device authorized (`adb devices`).
- iOS: needs macOS, Xcode command line tools, signing configured for device builds.
- `dx components` network/TLS errors on some alpha releases: stay on stable 0.7 or copy components manually.
- Never "fix" errors by upgrading to 0.8 alpha.

## Mobile-specific

- Location prompt never appears: permission not declared in `Dioxus.toml` or description missing.
- Works in foreground but stops in background: expected for webview geolocation; use a native plugin (file 08).
- Keyboard covers inputs: scroll the focused input into view; use safe-area padding.
- Notch/home bar overlap: add safe-area insets (`env(safe-area-inset-*)`).
- App cannot reach server: native clients need the server URL set (file 05) and HTTPS.

## Testing

- Unit tests: `cargo test` for everything in `domain/` (ETA, formation rules, invite codes, ping logic).
- Server functions: test the inner logic as plain async functions; keep handlers thin.
- Component snapshot checks can render rsx to a string with `dioxus-ssr` for static components.
- Manual device checklist before release: light/dark, offline mode, permission denied, background
  tracking, low battery, small phone (360 px wide), large font setting, SOS flow end to end.
- Add `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` to CI.
