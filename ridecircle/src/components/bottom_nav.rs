//! Bottom navigation: 4 tabs + centered Plan action, per the KISS screen map.

use dioxus::prelude::*;

use crate::components::icons::{Icon, IconKind};
use crate::views::Route;

#[component]
pub fn BottomNav() -> Element {
    rsx! {
        nav { class: "sticky bottom-0 z-40 bg-card border-t border-line pb-safe",
            div { class: "grid grid-cols-5 items-end h-16",
                TabLink { to: Route::Home {}, icon: IconKind::Home, label: "Home" }
                TabLink { to: Route::LiveMap {}, icon: IconKind::Map, label: "Map" }
                div { class: "flex justify-center",
                    Link {
                        to: Route::PlanRide {},
                        class: "-mt-5 h-14 w-14 rounded-full bg-crimson text-on-crimson flex items-center justify-center shadow-[0_8px_24px_rgba(0,0,0,0.18)]",
                        aria_label: "Plan a ride",
                        Icon { kind: IconKind::Plus, size: 26 }
                    }
                }
                TabLink { to: Route::Community {}, icon: IconKind::Users, label: "Clubs" }
                TabLink { to: Route::Garage {}, icon: IconKind::Bike, label: "Garage" }
            }
        }
    }
}

#[component]
fn TabLink(to: Route, icon: IconKind, label: &'static str) -> Element {
    rsx! {
        Link {
            to,
            class: "flex flex-col items-center justify-center gap-0.5 h-full text-muted",
            active_class: "text-crimson",
            Icon { kind: icon, size: 22 }
            span { class: "text-[10px] font-bold tracking-wide", "{label}" }
        }
    }
}
