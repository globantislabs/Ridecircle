//! Community screen: riding clubs (join/leave) and upcoming public rides.

use dioxus::prelude::*;

use crate::components::cards::{ClubCard, RideRow};
use crate::components::icons::IconKind;
use crate::components::ui::{Button, Card, EmptyState, ErrorBanner, SectionTitle, Spinner};
use crate::server::api::{list_clubs, public_rides, toggle_club};
use crate::session::use_session;
use crate::views::Route;

#[component]
pub fn Community() -> Element {
    let session = use_session();
    let nav = navigator();

    if !session.is_signed_in() {
        return rsx! {
            div { class: "p-4 pt-10 text-center",
                h1 { class: "font-display text-xl font-bold text-ink", "Sign in to join clubs" }
                Button { text: "Sign in".to_string(), full: true, onclick: move |_| { nav.push(Route::Login {}); } }
            }
        };
    }

    let mut clubs_res = use_resource(move || async move { list_clubs().await });
    let rides_res = use_resource(move || async move { public_rides().await });

    let clubs_state = clubs_res.read().clone();
    let rides_state = rides_res.read().clone();

    rsx! {
        div { class: "p-4 pb-8 flex flex-col gap-6",
            div {
                h1 { class: "font-display text-2xl font-bold text-ink", "Community" }
                p { class: "text-sm text-muted mt-1", "Find your people, ride together." }
            }

            SectionTitle { text: "Clubs".to_string() }
            match clubs_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load clubs: {e}") } },
                Some(Ok(clubs)) => {
                    if clubs.is_empty() {
                        rsx! {
                            Card {
                                EmptyState {
                                    icon: IconKind::Users,
                                    title: "No clubs yet".to_string(),
                                    body: "Clubs created by the community will appear here.".to_string(),
                                }
                            }
                        }
                    } else {
                        rsx! {
                            div { class: "flex flex-col gap-3",
                                for club in clubs.iter() {
                                    ClubCard {
                                        key: "{club.id}",
                                        club: club.clone(),
                                        on_toggle: move |id| {
                                            spawn(async move {
                                                let _ = toggle_club(id).await;
                                                clubs_res.restart();
                                            });
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }

            SectionTitle { text: "Upcoming public rides".to_string() }
            match rides_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load rides: {e}") } },
                Some(Ok(rides)) => {
                    if rides.is_empty() {
                        rsx! {
                            Card {
                                EmptyState {
                                    icon: IconKind::Route,
                                    title: "Nothing planned".to_string(),
                                    body: "Public rides from every club will appear here.".to_string(),
                                }
                            }
                        }
                    } else {
                        rsx! {
                            div { class: "flex flex-col gap-3",
                                for ride in rides.iter() {
                                    RideRow {
                                        key: "{ride.id}",
                                        ride: ride.clone(),
                                        on_open: move |id| { nav.push(Route::RideDetail { id }); },
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
