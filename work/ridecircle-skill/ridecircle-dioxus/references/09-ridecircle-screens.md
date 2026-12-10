# 09. RideCircle screens, components, data model

Skeletons below follow the KISS rules: one hero per screen, 2 to 3 data points per card,
48 px controls, tokens only. Treat them as starting points; adapt to the real project and
run `cargo check` after pasting.

## Contents
- Data model
- Screen map
- Components: StatPill, RideCard, BottomNav, SosButton, PttButton
- Screen recipes
- Accessibility and safety notes

## Data model (shared client/server, in `src/domain/`)

```rust
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ride {
    pub id: u32,
    pub title: String,
    pub distance_km: f32,
    pub duration_min: u32,
    pub rider_count: u32,
    pub starts_at: String,          // switch to a time crate (chrono/time) with serde support
    pub captain_id: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rider { pub id: u32, pub name: String, pub lat: f64, pub lng: f64, pub last_seen_s: u32 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LiveEvent { Position { rider_id: u32, lat: f64, lng: f64 }, Ping { rider_id: u32, kind: PingKind }, Sos { rider_id: u32 } }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum PingKind { Stop, Fuel, Hazard, Slow, Regroup }
```
Pure logic (ETA, formation order, distance between riders) goes in `domain/` with `#[cfg(test)]` unit tests.

## Screen map

| Screen | Route | Hero | Shell |
|---|---|---|---|
| Home | `/` | Featured ride card, 4-stat pulse, Nearby rides | tabs |
| Live Map | `/map` | Map with group positions, next stop, PTT, Ping, SOS | tabs |
| Plan Ride | `/plan` (center "+") | Route and stop builder | task (no tabs) |
| Community | `/community` | Top clubs, join, activity feed | tabs |
| Bike Garage | `/garage` | Overhead bike card, offline packs, checklist, documents | tabs |
| Group Formation, Safety Pings | `/formation/:ride_id`, `/safety` | one task each | task |

## Components

StatPill (value + label, no middle-dot strings):
```rust
#[component]
pub fn StatPill(value: String, label: String) -> Element {
    rsx! {
        div { class: "flex flex-col",
            span { class: "font-display text-2xl font-semibold text-ink tabular-nums", "{value}" }
            span { class: "text-xs text-muted", "{label}" }
        }
    }
}
```

RideCard (max 3 data points):
```rust
#[component]
pub fn RideCard(ride: Ride, on_open: EventHandler<u32>) -> Element {
    let id = ride.id;
    rsx! {
        article { class: "bg-card border border-line rounded-2xl p-4 flex flex-col gap-3",
            h3 { class: "font-display text-xl font-semibold text-ink", "{ride.title}" }
            div { class: "grid grid-cols-3 gap-2",
                StatPill { value: format!("{:.0} km", ride.distance_km), label: "Distance" }
                StatPill { value: format!("{}h {:02}m", ride.duration_min / 60, ride.duration_min % 60), label: "Duration" }
                StatPill { value: ride.rider_count.to_string(), label: "Riders" }
            }
            button {
                class: "h-12 rounded-full bg-crimson text-on-crimson font-medium",
                onclick: move |_| on_open.call(id),
                "View ride"
            }
        }
    }
}
```

BottomNav (4 tabs plus center action; the layout `AppShell` renders it):
```rust
#[component]
pub fn BottomNav() -> Element {
    rsx! {
        nav { class: "fixed inset-x-0 bottom-0 h-16 bg-card border-t border-line grid grid-cols-5 items-center text-muted",
            Link { to: Route::Home {}, active_class: "text-crimson", class: "flex flex-col items-center", "Home" }
            Link { to: Route::LiveMap {}, active_class: "text-crimson", class: "flex flex-col items-center", "Map" }
            Link { to: Route::PlanRide {}, class: "mx-auto h-12 w-12 rounded-full bg-crimson text-on-crimson flex items-center justify-center", "+" }
            Link { to: Route::Community {}, active_class: "text-crimson", class: "flex flex-col items-center", "Community" }
            Link { to: Route::BikeGarage {}, active_class: "text-crimson", class: "flex flex-col items-center", "Bike" }
        }
    }
}
```
Add icons (inline SVG) above each label. Add `pb-[env(safe-area-inset-bottom)]` for phones with a home bar.

SosButton (deliberate action: arm, then confirm; never one accidental tap):
```rust
#[component]
pub fn SosButton(on_confirm: EventHandler<()>) -> Element {
    let mut armed = use_signal(|| false);
    rsx! {
        if armed() {
            div { class: "flex gap-2",
                button { class: "h-12 px-5 rounded-full bg-sos text-white font-medium",
                    onclick: move |_| { armed.set(false); on_confirm.call(()); }, "Send SOS" }
                button { class: "h-12 px-5 rounded-full border border-line text-ink",
                    onclick: move |_| armed.set(false), "Cancel" }
            }
        } else {
            button { class: "h-12 w-20 rounded-full bg-sos text-white font-medium",
                aria_label: "Emergency SOS", onclick: move |_| armed.set(true), "SOS" }
        }
    }
}
```
Improve later: auto-disarm after 5 s, hold-to-confirm, haptic feedback, countdown, send location
with the alert, and an offline fallback (queue + SMS/phone call intent).

PttButton: large (min 56 px) hold-to-talk using `onpointerdown` / `onpointerup`; show a clear
"talking" state with the `live` token; audio transport is a separate milestone (see file 05).

## Screen recipes

Home: `AppShell` > greeting line > featured `RideCard` (hero) > stat row (4 `StatPill`) > "Nearby rides"
list of `RideCard` > "Plan" shortcut. Load with `use_resource(get_nearby_rides)` inside `SuspenseBoundary`.

Live Map: full-height `MapView`, floating top chip "Next stop", bottom bar with PTT, Ping, SOS.
Positions arrive through the realtime channel; update signals at a throttled rate.

Plan Ride: step builder (route, stops, time, invite). Autosave the draft locally. Show an invite code
in `font-mono` (e.g. `RIDE-482K`) with a copy button.

Community: club cards with Join, activity feed list. Keep rows to 2 to 3 data points.

Bike Garage: overhead bike image card, offline map packs list with download state, checklist (Checkbox),
document wallet (store sensitive documents encrypted; ask owner before implementing).

## Accessibility and safety notes

- Minimum 48 px height for controls; 56 px for PTT and SOS. Gloved hands.
- Contrast meets the token table in SKILL.md; test both themes on a real phone outdoors.
- Icon-only buttons need `aria_label`.
- SOS and live location are safety-critical: write unit tests for the logic, test on real devices,
  and be honest in the UI about limits (no signal means no alert delivery). Do not claim emergency-service integration.
