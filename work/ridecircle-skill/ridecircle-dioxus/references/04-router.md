# 04. Router (dioxus-router 0.7)

Enable with `dioxus = { features = ["router"] }`. Docs: `/learn/0.7/essentials/router/`.

## Contents
- Route enum
- RideCircle route map
- Layouts and Outlet
- Links and navigation
- Route parameters and query
- 404 page
- Pitfalls

## Route enum

```rust
use dioxus::prelude::*;

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(AppShell)]                      // pages WITH bottom tabs
        #[route("/")]
        Home {},
        #[route("/map")]
        LiveMap {},
        #[route("/community")]
        Community {},
        #[route("/garage")]
        BikeGarage {},
    #[end_layout]

    // task flows: no bottom tabs, own back-button header
    #[layout(TaskShell)]
        #[route("/plan")]
        PlanRide {},
        #[route("/ride/:id")]
        RideDetail { id: u32 },
        #[route("/formation/:ride_id")]
        GroupFormation { ride_id: u32 },
        #[route("/safety")]
        SafetyPings {},
    #[end_layout]

    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}
```

Rules:
- Each variant maps to a component with the **same name** that takes the route fields as props.
  `RideDetail { id: u32 }` means `fn RideDetail(id: u32) -> Element`.
- Route variants need `Clone + PartialEq`. Param types need `FromStr` and `Display` (ints, Strings, Uuid...).
- Mount with `Router::<Route> {}` in `App`.

## Layouts and Outlet

```rust
#[component]
fn AppShell() -> Element {
    rsx! {
        div { class: "min-h-screen bg-surface text-ink pb-20",
            SuspenseBoundary {
                fallback: |_| rsx! { div { class: "p-4 text-muted", "Loading..." } },
                Outlet::<Route> {}               // child route renders here
            }
            BottomNav {}
        }
    }
}
```
Every layout component must contain exactly one `Outlet::<Route> {}`.
Layouts can take params if their nest has dynamic segments (same-named props).

## Links and navigation

```rust
Link { to: Route::Home {}, class: "p-2", active_class: "text-crimson", "Home" }
Link { to: Route::RideDetail { id: ride.id }, "View ride" }

let nav = navigator();
nav.push(Route::PlanRide {});       // go forward
nav.replace(Route::Home {});        // no back entry
nav.go_back();
```
Use `Link` (not `<a>`) for in-app navigation: no full reload, compile-time checked targets.
External URLs: `a { href: "https://...", "text" }`.

## Route parameters and query

- Path param: `#[route("/ride/:id")] RideDetail { id: u32 }`.
- Query: `#[route("/search?:q")] Search { q: String }`.
- Catch-all: `#[route("/:..segments")]` with `Vec<String>`.
- Nested prefix: `#[nest("/club/:club_id")] ... #[end_nest]`.

## 404 page

Always include the catch-all route last. Render a friendly screen with a Link back home.

## Pitfalls

- Missing `#[end_layout]` or `#[end_nest]`: compile errors that look unrelated.
- Component name differs from variant name: "cannot find component".
- Forgetting `SuspenseBoundary` above the `Outlet` when pages use `.suspend()`.
- Calling `navigator()` outside a component or event handler context.
- Deep links on mobile/web: route paths are the deep-link surface; keep them stable.
- Optional: route-based code splitting for web via the `wasm-split` feature (advanced; only when bundle size matters).
