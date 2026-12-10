//! Admin console: platform stats, live room monitor, SOS queue, users.
//! Server functions enforce the admin role; this screen only hides itself
//! from non-admins.

use dioxus::prelude::*;

use crate::components::icons::{Icon, IconKind};
use crate::components::ui::{Button, Card, Chip, ChipTone, EmptyState, ErrorBanner, SectionTitle, Spinner, StatPill};
use crate::domain::{AdminLiveRide, RideStatus, SosAlert, UserProfile, UserRole};
use crate::server::api::{
    admin_force_end_ride, admin_live_rides, admin_resolve_sos, admin_rides, admin_set_user_role,
    admin_sos_queue, admin_stats, admin_users,
};
use crate::session::use_session;
use crate::views::Route;

#[component]
pub fn Admin() -> Element {
    let session = use_session();
    let nav = navigator();

    if !session.is_signed_in() {
        return rsx! {
            div { class: "p-4 pt-10 text-center",
                h1 { class: "font-display text-xl font-bold text-ink", "Sign in as an admin to continue" }
                Button { text: "Sign in".to_string(), full: true, onclick: move |_| { nav.push(Route::Login {}); } }
            }
        };
    }

    if !session.is_admin() {
        return rsx! {
            div { class: "p-4 pt-10",
                Card {
                    EmptyState {
                        icon: IconKind::Shield,
                        title: "Admins only".to_string(),
                        body: "This console is limited to platform administrators.".to_string(),
                    }
                }
            }
        };
    }

    let mut stats_res = use_resource(move || async move { admin_stats().await });
    let mut live_res = use_resource(move || async move { admin_live_rides().await });
    let mut rides_res = use_resource(move || async move { admin_rides().await });
    let mut sos_res = use_resource(move || async move { admin_sos_queue().await });
    let mut users_res = use_resource(move || async move { admin_users().await });

    let stats_state = stats_res.read().clone();
    let live_state = live_res.read().clone();
    let rides_state = rides_res.read().clone();
    let sos_state = sos_res.read().clone();
    let users_state = users_res.read().clone();

    rsx! {
        div { class: "min-h-dvh p-4 pb-10 flex flex-col gap-6",
            header { class: "flex items-center justify-between pt-2",
                div {
                    h1 { class: "font-display text-2xl font-bold text-ink", "RideCircle Admin" }
                    p { class: "text-sm text-muted", "Platform overview and safety queue" }
                }
                Icon { kind: IconKind::Settings, size: 22, class: "text-muted".to_string() }
            }

            // Stats
            match stats_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load stats: {e}") } },
                Some(Ok(stats)) => rsx! {
                    Card {
                        div { class: "grid grid-cols-3 gap-3",
                            StatPill { value: stats.users.to_string(), label: "Users" }
                            StatPill { value: stats.rides.to_string(), label: "Rides" }
                            StatPill { value: stats.clubs.to_string(), label: "Clubs" }
                            StatPill { value: stats.live_rides.to_string(), label: "Live rides" }
                            StatPill { value: stats.connected_riders.to_string(), label: "Connected" }
                            StatPill { value: stats.open_sos.to_string(), label: "Open SOS" }
                        }
                    }
                },
            }

            // Live rooms
            SectionTitle { text: "Live rooms".to_string() }
            match live_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load live rooms: {e}") } },
                Some(Ok(rooms)) => {
                    if rooms.is_empty() {
                        rsx! {
                            Card {
                                EmptyState {
                                    icon: IconKind::Map,
                                    title: "No live rooms".to_string(),
                                    body: "Rooms open when members open the live map of a ride.".to_string(),
                                }
                            }
                        }
                    } else {
                        rsx! {
                            div { class: "flex flex-col gap-3",
                                for room in rooms.iter() {
                                    LiveRoomRow {
                                        key: "{room.ride.id}",
                                        room: room.clone(),
                                        on_force_end: move |id| {
                                            spawn(async move {
                                                let _ = admin_force_end_ride(id).await;
                                                live_res.restart();
                                                rides_res.restart();
                                            });
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // SOS queue
            SectionTitle { text: "SOS queue".to_string() }
            match sos_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load SOS queue: {e}") } },
                Some(Ok(alerts)) => {
                    if alerts.is_empty() {
                        rsx! {
                            Card {
                                EmptyState {
                                    icon: IconKind::Shield,
                                    title: "Queue is empty".to_string(),
                                    body: "SOS alerts raised anywhere on the platform will appear here.".to_string(),
                                }
                            }
                        }
                    } else {
                        rsx! {
                            div { class: "flex flex-col gap-3",
                                for alert in alerts.iter() {
                                    AdminSosRow {
                                        key: "{alert.id}",
                                        alert: alert.clone(),
                                        on_resolve: move |id| {
                                            spawn(async move {
                                                let _ = admin_resolve_sos(id).await;
                                                sos_res.restart();
                                                stats_res.restart();
                                            });
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // All rides
            SectionTitle { text: "All rides".to_string() }
            match rides_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load rides: {e}") } },
                Some(Ok(rides)) => {
                    if rides.is_empty() {
                        rsx! { Card { p { class: "text-sm text-muted", "No rides exist yet." } } }
                    } else {
                        rsx! {
                            Card {
                                div { class: "flex flex-col",
                                    for ride in rides.iter().take(30) {
                                        div { key: "{ride.id}", class: "flex items-center gap-3 py-2 border-b border-line last:border-b-0",
                                            span { class: "text-sm font-bold text-ink truncate flex-1", "{ride.title}" }
                                            match ride.status {
                                                RideStatus::Live => rsx! { Chip { label: "Live".to_string(), tone: ChipTone::Live } },
                                                RideStatus::Cancelled => rsx! { Chip { label: "Cancelled".to_string(), tone: ChipTone::Danger } },
                                                RideStatus::Scheduled => rsx! { Chip { label: "Scheduled".to_string(), tone: ChipTone::Route } },
                                                _ => rsx! { Chip { label: "Planning".to_string(), tone: ChipTone::Neutral } },
                                            }
                                            span { class: "text-xs text-muted tabular-nums", "{ride.rider_count}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Users
            SectionTitle { text: "Users".to_string() }
            match users_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load users: {e}") } },
                Some(Ok(users)) => {
                    rsx! {
                        Card {
                            div { class: "flex flex-col",
                                for user in users.iter() {
                                    UserRow {
                                        key: "{user.id}",
                                        user: user.clone(),
                                        on_toggle_role: move |(uid, is_admin)| {
                                            spawn(async move {
                                                let role = if is_admin { UserRole::Rider } else { UserRole::Admin };
                                                let _ = admin_set_user_role(uid, crate::server::api::AdminRoleForm { role }).await;
                                                users_res.restart();
                                            });
                                        },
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

#[component]
fn LiveRoomRow(room: AdminLiveRide, on_force_end: EventHandler<i64>) -> Element {
    rsx! {
        Card {
            class: Some("flex flex-col gap-3".to_string()),
            div { class: "flex items-center justify-between gap-3",
                div { class: "min-w-0",
                    h4 { class: "font-display text-base font-semibold text-ink truncate", "{room.ride.title}" }
                    p { class: "text-xs text-muted", "{room.connected} connected" }
                }
                Chip { label: "Live".to_string(), tone: ChipTone::Live }
            }
            Button {
                text: "Force finish".to_string(),
                variant: crate::components::ui::BtnVariant::Secondary,
                onclick: move |_| on_force_end.call(room.ride.id),
            }
        }
    }
}

#[component]
fn AdminSosRow(alert: SosAlert, on_resolve: EventHandler<i64>) -> Element {
    let when = chrono::DateTime::from_timestamp_millis(alert.at_ms)
        .map(|d| d.with_timezone(&chrono::Local).format("%d %b %H:%M").to_string())
        .unwrap_or_default();
    let coords = match (alert.lat, alert.lng) {
        (Some(lat), Some(lng)) => format!("{lat:.5}, {lng:.5}"),
        _ => "No position".to_string(),
    };
    rsx! {
        Card {
            class: Some("flex flex-col gap-2".to_string()),
            div { class: "flex items-center justify-between gap-3",
                h4 { class: "font-display text-base font-semibold text-ink", "SOS from {alert.name}" }
                Chip { label: when, tone: ChipTone::Danger }
            }
            if !alert.note.is_empty() {
                p { class: "text-sm text-ink", "{alert.note}" }
            }
            p { class: "text-xs text-muted font-mono tabular-nums", "{coords}" }
            p { class: "text-xs text-muted", "Ride #{alert.ride_id}" }
            Button {
                text: "Resolve".to_string(),
                onclick: move |_| on_resolve.call(alert.id),
            }
        }
    }
}

#[component]
fn UserRow(user: UserProfile, on_toggle_role: EventHandler<(i64, bool)>) -> Element {
    rsx! {
        div { class: "flex items-center gap-3 py-2 border-b border-line last:border-b-0",
            div { class: "min-w-0 flex-1",
                h4 { class: "text-[15px] font-bold text-ink truncate", "{user.display_name}" }
                p { class: "text-xs text-muted truncate", "{user.email}" }
            }
            button {
                class: if user.role == UserRole::Admin {
                    "h-8 px-3 rounded-full bg-crimson text-on-crimson text-xs font-bold"
                } else {
                    "h-8 px-3 rounded-full border border-line text-muted text-xs font-bold"
                },
                onclick: move |_| on_toggle_role.call((user.id, user.role == UserRole::Admin)),
                if user.role == UserRole::Admin { "Admin" } else { "Make admin" }
            }
        }
    }
}
