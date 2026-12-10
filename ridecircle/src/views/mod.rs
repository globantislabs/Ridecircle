//! Route components and shell layouts.

pub mod admin;
pub mod community;
pub mod formation;
pub mod garage;
pub mod home;
pub mod live_map;
pub mod login;
pub mod plan;
pub mod ride_detail;
pub mod safety;

// Screen components must be in this module's scope for the Route macro.
pub use admin::Admin;
pub use community::Community;
pub use formation::Formation;
pub use garage::Garage;
pub use home::Home;
pub use live_map::LiveMap;
pub use login::Login;
pub use plan::PlanRide;
pub use ride_detail::RideDetail;
pub use safety::Safety;

use dioxus::prelude::*;

use crate::components::icons::{Icon, IconKind};
use crate::components::{BottomNav, ThemeToggle};

/// The application route tree. Group order matters: tabbed shell, task shell
/// (no tabs), then blank screens (auth, admin).
#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppShell)]
        #[route("/")]
        Home {},
        #[route("/map")]
        LiveMap {},
        #[route("/community")]
        Community {},
        #[route("/garage")]
        Garage {},
    #[end_layout]

    #[layout(TaskShell)]
        #[route("/plan")]
        PlanRide {},
        #[route("/ride/:id")]
        RideDetail { id: i64 },
        #[route("/formation/:ride_id")]
        Formation { ride_id: i64 },
        #[route("/safety")]
        Safety {},
    #[end_layout]

    #[layout(BlankShell)]
        #[route("/login")]
        Login {},
        #[route("/admin")]
        Admin {},
}

/// Tabbed shell: centered phone column with bottom navigation.
#[component]
fn AppShell() -> Element {
    rsx! {
        div { class: "mx-auto w-full max-w-[430px] min-h-dvh bg-surface flex flex-col",
            Outlet::<Route> {}
            BottomNav {}
        }
    }
}

/// Task shell: top bar with back navigation, no tabs (focused flow).
#[component]
fn TaskShell() -> Element {
    let nav = navigator();
    rsx! {
        div { class: "mx-auto w-full max-w-[430px] min-h-dvh bg-surface flex flex-col",
            header { class: "sticky top-0 z-40 bg-card/95 backdrop-blur border-b border-line",
                div { class: "h-14 flex items-center gap-2 px-2",
                    button {
                        class: "h-11 w-11 rounded-full flex items-center justify-center text-ink",
                        aria_label: "Go back",
                        onclick: move |_| nav.go_back(),
                        Icon { kind: IconKind::ChevronLeft, size: 22 }
                    }
                    div { class: "flex-1" }
                    ThemeToggle {}
                }
            }
            div { class: "flex-1 p-4 pb-safe",
                Outlet::<Route> {}
            }
        }
    }
}

/// Blank shell: nothing but the screen (login, admin).
#[component]
fn BlankShell() -> Element {
    rsx! {
        div { class: "mx-auto w-full max-w-[430px] min-h-dvh bg-surface",
            Outlet::<Route> {}
        }
    }
}
