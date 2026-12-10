//! Home screen: greeting, next ride hero, stat pulse, nearby rides,
//! plus a sign-in gate for anonymous visitors.

use dioxus::prelude::*;

use crate::components::cards::{RideCard, RideRow};
use crate::components::icons::{Icon, IconKind};
use crate::components::ui::{Button, Card, EmptyState, ErrorBanner, SectionTitle, Spinner, StatPill};
use crate::domain::Ride;
use crate::server::api::{my_rides, public_rides};
use crate::session::use_session;
use crate::views::{Route, Route as AppRoute};

#[component]
pub fn Home() -> Element {
    let mut session = use_session();
    let nav = navigator();

    if !session.is_signed_in() {
        return rsx! {
            div { class: "p-4 pt-10 flex flex-col gap-4",
                div { class: "text-center",
                    div { class: "mx-auto h-16 w-16 rounded-xl bg-crimson text-on-crimson font-display text-3xl font-bold flex items-center justify-center",
                        "RC"
                    }
                    h1 { class: "font-display text-2xl font-bold text-ink mt-4", "RideCircle" }
                    p { class: "text-sm text-muted mt-1 max-w-[32ch] mx-auto",
                        "Plan group rides, share live positions and stay safe together."
                    }
                }
                Button { text: "Sign in".to_string(), full: true, onclick: move |_| { nav.push(Route::Login {}); } }
            }
        };
    }

    let my = use_resource(move || async move { my_rides().await });
    let public = use_resource(move || async move { public_rides().await });

    let user = session.user();
    let display_name = user.map(|u| u.display_name).unwrap_or_default();

    // Stat pulse: rides joined, upcoming, live, distance planned.
    let stats = my
        .read()
        .as_ref()
        .map(|r| match r {
            Ok(rides) => summarize(rides),
            Err(_) => Stats::default(),
        })
        .unwrap_or_default();

    let my_state = my.read().clone();
    let public_state = public.read().clone();

    rsx! {
        div { class: "p-4 pb-8 flex flex-col gap-6",
            // Greeting + admin shortcut + sign out
            div { class: "flex items-center justify-between",
                div {
                    h1 { class: "font-display text-2xl font-bold text-ink", "Hey {display_name}" }
                    p { class: "text-sm text-muted", "Ready for the next ride?" }
                }
                div { class: "flex items-center gap-2",
                    if session.is_admin() {
                        Link {
                            to: AppRoute::Admin {},
                            class: "h-11 px-4 rounded-full border border-line bg-card text-ink text-sm font-bold inline-flex items-center gap-2",
                            Icon { kind: IconKind::Settings, size: 16 }
                            "Admin"
                        }
                    }
                    button {
                        class: "h-11 w-11 rounded-full border border-line bg-card text-muted flex items-center justify-center",
                        aria_label: "Sign out",
                        onclick: move |_| {
                            spawn(async move {
                                let _ = crate::server::api::logout().await;
                                session.sign_out();
                            });
                        },
                        Icon { kind: IconKind::LogOut, size: 18 }
                    }
                }
            }

            // Stat pulse
            Card {
                div { class: "grid grid-cols-4 gap-2",
                    StatPill { value: stats.rides.to_string(), label: "Rides" }
                    StatPill { value: stats.upcoming.to_string(), label: "Upcoming" }
                    StatPill { value: stats.live.to_string(), label: "Live" }
                    StatPill { value: format!("{:.0} km", stats.km), label: "Planned" }
                }
            }

            // My rides
            SectionTitle { text: "Your rides".to_string() }
            match my_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: friendly_load_error(&e) } },
                Some(Ok(rides)) => {
                    if rides.is_empty() {
                        rsx! {
                            Card {
                                EmptyState {
                                    icon: IconKind::Route,
                                    title: "No rides yet".to_string(),
                                    body: "Plan a ride or join one with an invite code.".to_string(),
                                }
                                Button {
                                    text: "Plan a ride".to_string(),
                                    full: true,
                                    onclick: move |_| { nav.push(AppRoute::PlanRide {}); },
                                }
                            }
                        }
                    } else {
                        rsx! {
                            div { class: "flex flex-col gap-3",
                                for ride in rides.iter().take(4) {
                                    RideRow { key: "{ride.id}", ride: ride.clone(), on_open: move |id| { nav.push(AppRoute::RideDetail { id }); } }
                                }
                            }
                        }
                    }
                }
            }

            // Nearby (public) rides
            SectionTitle { text: "Nearby rides".to_string() }
            match public_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: friendly_load_error(&e) } },
                Some(Ok(rides)) => {
                    if rides.is_empty() {
                        rsx! {
                            Card {
                                EmptyState {
                                    icon: IconKind::Map,
                                    title: "Nothing public yet".to_string(),
                                    body: "Public rides from the community will appear here.".to_string(),
                                }
                            }
                        }
                    } else {
                        rsx! {
                            div { class: "flex flex-col gap-3",
                                for ride in rides.iter().take(4) {
                                    RideCard { key: "{ride.id}", ride: ride.clone(), on_open: move |id| { nav.push(AppRoute::RideDetail { id }); } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Default)]
struct Stats {
    rides: u32,
    upcoming: u32,
    live: u32,
    km: f64,
}

fn summarize(rides: &[Ride]) -> Stats {
    Stats {
        rides: rides.len() as u32,
        upcoming: rides
            .iter()
            .filter(|r| matches!(r.status, crate::domain::RideStatus::Planning | crate::domain::RideStatus::Scheduled))
            .count() as u32,
        live: rides
            .iter()
            .filter(|r| r.status == crate::domain::RideStatus::Live)
            .count() as u32,
        km: rides.iter().map(|r| r.distance_km).sum(),
    }
}

fn friendly_load_error(e: &dioxus::fullstack::ServerFnError) -> String {
    let raw = e.to_string().to_lowercase();
    if raw.contains("sign in") || raw.contains("401") || raw.contains("unauthorized") {
        "Please sign in to see your rides.".into()
    } else if raw.contains("reaching server") || raw.contains("request") {
        "Cannot reach the server. Check your connection.".into()
    } else {
        "Could not load rides. Try again.".into()
    }
}
