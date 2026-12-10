# 08. Platforms, mobile, permissions, GPS, native plugins, maps, offline

## Contents
- Renderers and what each can do
- Platform-specific code
- Permissions (Dioxus.toml)
- JavaScript interop (document::eval)
- Location / GPS
- Native plugins with manganis ffi (Swift / Kotlin)
- Maps
- Offline-first
- Background behavior and battery
- Release builds

## Renderers

| Target | How it renders | Notes |
|---|---|---|
| Web | WASM in the browser | fastest dev loop; browser APIs available |
| Desktop | system webview (wry/tao) | JS interop works |
| Android / iOS | system webview inside a native shell | JS interop works; native features need permissions or plugins |
| Native (experimental) | GPU renderer (Blitz) | no webview: `document::eval` and JS libraries do not work |

For RideCircle use **web for fast iteration**, then verify on **Android/iOS** (webview). Avoid the
experimental native renderer for this app (maps and JS interop rely on a webview).

## Platform-specific code

```rust
#[cfg(target_os = "android")] fn platform_name() -> &'static str { "android" }
#[cfg(target_os = "ios")]     fn platform_name() -> &'static str { "ios" }
#[cfg(target_arch = "wasm32")] fn platform_name() -> &'static str { "web" }
```
Hide platform code behind a small trait or function in `services/` so screens stay clean.
Use `cfg(feature = "server")` for server-only code.

## Permissions

Declare in `Dioxus.toml`; the CLI generates the Android manifest entries and iOS Info.plist strings.

```toml
[permissions]
location = { precision = "fine", description = "Show your position to your riding group." }
```
Android also requires a runtime prompt; iOS shows the system prompt on first use.
Write honest, specific descriptions (stores reject vague ones). Add only the permissions you use.
Other permissions you will likely need: notifications, microphone (push-to-talk), camera (document wallet).
Look up the exact keys in the docs before adding them.

## JavaScript interop

```rust
let mut eval = document::eval(r#"
    const v = 21 * 2;
    dioxus.send(v);
"#);
let value: i32 = eval.recv().await.unwrap();
```
- `dioxus.send(x)` sends from JS to Rust; `eval.send(x)` sends from Rust to JS (`await dioxus.recv()` in JS).
- Works on web, desktop and mobile webviews.
- Use for: theme class toggle, browser APIs, map libraries, clipboard, vibration.
- Keep JS in `assets/*.js` loaded via `asset!` when it grows past a few lines.

## Location / GPS

Option A, webview geolocation (simplest, foreground only):

```rust
#[derive(serde::Deserialize, Clone, PartialEq)]
struct Pos { lat: f64, lng: f64, speed: Option<f64> }

let mut eval = document::eval(r#"
  navigator.geolocation.watchPosition(
    p => dioxus.send({ lat: p.coords.latitude, lng: p.coords.longitude, speed: p.coords.speed }),
    _ => dioxus.send(null),
    { enableHighAccuracy: true, maximumAge: 2000 });
"#);
// in a spawned task / coroutine:
while let Ok(Some(p)) = eval.recv::<Option<Pos>>().await { /* update signal */ }
```
Limits: when the app is in the background the webview is usually throttled or suspended, so live
tracking stops. For rides (phone in a pocket or mounted, screen possibly off) you need Option B.

Option B, native plugin (background-capable, best for a ride app): see next section.
The Dioxus repo contains a `geolocation-native-plugin` example. Community crates that wrap native
features exist (permissions, notifications, geolocation); audit them (maintenance, license, code)
before depending on them.

Design for failure: no GPS fix, permission denied, airplane mode. Show a clear state, never a frozen map.

## Native plugins with manganis ffi

Dioxus 0.7 can bind Rust to Swift (iOS) and Kotlin (Android) code with `#[manganis::ffi]`:

```rust
#[manganis::ffi("/src/ios")]
extern "Swift" {
    pub type GeolocationPlugin;
    pub fn get_position(this: &GeolocationPlugin, high_accuracy: bool) -> Option<String>;
}

#[manganis::ffi("/src/android")]
extern "Kotlin" {
    pub type GeolocationPlugin;
    pub fn get_position(this: &GeolocationPlugin, high_accuracy: bool) -> Option<String>;
}
```
- The path points to a SwiftPM package (with `Package.swift`) or a Gradle project (with `build.gradle.kts`).
- Supported types: primitives, `String`/`&str`, `Option<T>`, and opaque foreign types. Complex data: pass JSON strings and use `serde_json`.
- The CLI compiles the native source during `dx serve/bundle`.
- Needs Xcode (iOS) or Android SDK (Android). This is advanced: start from the official example, change one thing at a time, and test on a real device.
- Background location, foreground service (Android), and push notifications all require native code
  plus store-compliance work. Plan them as separate milestones.

## Maps

Dioxus has no built-in map. Recommended plan (get owner approval before implementing):
1. Use **MapLibre GL JS** (open source) inside the webview, loaded as bundled JS assets, controlled through `document::eval`.
2. Tiles: a hosted tile provider for online; **PMTiles/MBTiles** region packs stored on device for offline.
3. Draw: route as an amber line (`route` token), riders as teal dots (`live` token), next stop marker, user position.
4. Wrap it in a single `MapView` component with a small Rust API: `set_route`, `set_riders`, `follow_user`.
Check map provider terms of service (some forbid offline caching or require attribution).
Keep markers few and update at a throttled rate for performance.

## Offline-first

Riders lose signal in canyons. Treat offline as the normal case.
- Store ride plans, route packs, checklist, documents locally; sync when online.
- Queue writes (joins, pings, edits) locally and replay; use idempotent server endpoints.
- Native: SQLite through a Rust crate (e.g. `rusqlite`) in the app data directory.
- Web: IndexedDB or browser storage through interop, or a crate that wraps it.
- Show clear "offline" and "syncing" states; never lose a user's draft ride.

## Background behavior and battery

- Throttle location updates (every 2 to 5 s while riding; slower when stationary).
- Batch network messages; avoid re-rendering the whole map on each update.
- Request the minimum permission level; explain why in-app before the system prompt.
- Test with the screen off, on low battery mode, and with the app backgrounded.

## Release builds

```bash
dx bundle --release        # add platform flags per `dx bundle --help`
```
- Android: signing key + Play Console; iOS: Apple developer account, provisioning, TestFlight.
- App icons and splash configured in `Dioxus.toml` and platform assets.
- Never commit signing keys or `.env` files. Keep them in CI secrets.
