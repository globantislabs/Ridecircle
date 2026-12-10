# 03. State and hooks (Dioxus 0.7)

## Contents
- Choosing the right tool
- use_signal
- use_memo
- use_resource, use_future, use_action
- use_effect
- use_coroutine
- Context (sharing state down the tree)
- Global signals and stores
- Persistent state
- Rules and pitfalls

## Choosing the right tool

| Need | Use |
|---|---|
| Local value that changes | `use_signal(|| init)` |
| Value computed from other state (sync) | `use_memo(move || a() * 2)` |
| Async load that reruns when inputs change | `use_resource(move || async move { ... })` |
| Async task that runs once, no rerun | `use_future` |
| Run something when state changes | `use_effect` |
| Long-lived message loop (e.g. websocket events) | `use_coroutine` |
| Share state with all children | `use_context_provider` + `use_context` |
| App-wide singleton | `Signal::global` (GlobalSignal) |
| Nested structured state | Stores (`dioxus-stores`, check docs) |
| Survive app restart | `use_persistent` (dioxus-sdk storage) or a file/db |

## use_signal

```rust
let mut count = use_signal(|| 0);
count += 1;                 // operator shortcuts work on Copy-able numbers
count.set(5);
let v = count();            // read (clones)
let r = count.read();       // borrow; drop before writing
count.write().push(...);    // mutate in place (collections)
```

Signals are `Copy`, so they can move into many closures. Their lifetime is tied to the
component that created them. Do not pass a signal created in a child up to a parent.

## use_memo

```rust
let total_km = use_memo(move || rides().iter().map(|r| r.distance_km).sum::<f32>());
```
Reruns when signals read inside change; caches the result; sync only.

## use_resource, use_future, use_action

```rust
let ride_id = use_signal(|| 1u32);
let ride = use_resource(move || async move { get_ride(ride_id()).await });

match &*ride.read_unchecked() {
    Some(Ok(r)) => rsx! { RideCard { ride: r.clone() } },
    Some(Err(_)) => rsx! { p { "Could not load ride." } },
    None => rsx! { p { "Loading..." } },
}
```

- `use_resource` reruns when any signal read inside the future changes. It returns the
  future's result; check `.state()` for pending/finished.
- Prefer `ride.suspend()?` together with a `SuspenseBoundary` for cleaner loading UI.
- `use_future` does not rerun on dependency changes.
- `use_action` (0.7) wraps a server function you call on demand (e.g. button press),
  exposing the result as state. Follow the pattern in the dioxus-server README
  (`let mut x = use_action(...); x.call(...)`), and verify the exact signature in the docs.
- Async work in event handlers: `onclick: move |_| async move { ... }` or `spawn(async move { ... })`.

## use_effect

```rust
use_effect(move || {
    let theme = theme();                 // reading a signal subscribes the effect
    // run side effect, e.g. toggle the root class via document::eval
});
```
Effects run after render. Keep them small. Do not set a signal that the same effect
reads (infinite loop).

## use_coroutine

For a long-running task fed by messages. Typical use: a loop that receives location
updates or websocket events and writes them into signals. Check docs for the current API.

## Context

```rust
#[derive(Clone, Copy)]
struct AppState { theme: Signal<Theme>, user: Signal<Option<User>> }

// in App
use_context_provider(|| AppState { theme: Signal::new(Theme::System), user: Signal::new(None) });

// in any descendant
let state = use_context::<AppState>();
```
Keep context structs small and `Copy` by holding signals inside.

## Global signals and stores

```rust
static CURRENT_RIDE: GlobalSignal<Option<u32>> = Signal::global(|| None);
// read: CURRENT_RIDE() ; write: *CURRENT_RIDE.write() = Some(3);
```
Use sparingly (hard to test). Stores (new in 0.7) give fine-grained reactivity for
nested data like a `Ride` with many riders: read the docs page for `Store` before using.

## Persistent state

Core hooks do not persist. Options:
- `dioxus-sdk` storage: `use_persistent("theme", || Theme::System)` for small settings.
- Mobile/desktop: files or SQLite through a Rust crate (works offline).
- Web: browser storage or IndexedDB via `document::eval` / a crate.
Use this for theme choice, last ride, draft ride plans, offline route packs.

## Rules and pitfalls

- Hooks run in the same order every render: never inside `if`, `match`, loops, closures.
- Do not read and write the same signal at once (`BorrowMutError` panic): clone the value out first.
- Do not create signals inside event handlers; create them at component top level.
- Derived data belongs in `use_memo`, not in a second signal you keep in sync by hand.
- Keep heavy computation out of render; precompute in `use_memo` or on the server.
