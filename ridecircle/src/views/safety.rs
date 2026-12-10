//! Safety screen: SOS history, ping history and honest safety notes.
//! Members pick one of their rides; captains can resolve open alerts.

use dioxus::prelude::*;

use crate::components::cards::PingChip;
use crate::components::icons::IconKind;
use crate::components::ui::{Button, Card, Chip, ChipTone, EmptyState, ErrorBanner, SectionTitle, Spinner};
use crate::domain::{RideRole, SosAlert};
use crate::server::api::{get_ride, my_rides, resolve_sos, ride_pings, ride_sos};
use crate::session::use_session;
use crate::views::Route;

#[component]
pub fn Safety() -> Element {
    let session = use_session();
    let nav = navigator();

    if !session.is_signed_in() {
        return rsx! {
            div { class: "p-4 pt-10 text-center",
                h1 { class: "font-display text-xl font-bold text-ink", "Sign in to see safety history" }
                Button { text: "Sign in".to_string(), full: true, onclick: move |_| { nav.push(Route::Login {}); } }
            }
        };
    }

    let rides_res = use_resource(move || async move { my_rides().await });
    let mut selected = use_signal(|| None::<i64>);
    let version = use_signal(|| 0u64);

    use_effect(move || {
        if selected().is_none() {
            if let Some(Ok(rides)) = rides_res.read().as_ref() {
                if let Some(live) = rides.iter().find(|r| r.status == crate::domain::RideStatus::Live) {
                    selected.set(Some(live.id));
                } else if let Some(first) = rides.first() {
                    selected.set(Some(first.id));
                }
            }
        }
    });

    let rides_state = rides_res.read().clone();
    let selected_id = selected();

    rsx! {
        div { class: "flex flex-col gap-5",
            SectionTitle { text: "Safety".to_string() }

            p { class: "text-sm text-muted",
                "SOS alerts reach every rider in your ride room instantly. If you have no signal, the alert cannot be delivered — tell your group your plan before you ride."
            }

            // Ride selector
            match rides_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load rides: {e}") } },
                Some(Ok(rides)) => {
                    if rides.is_empty() {
                        rsx! {
                            Card {
                                EmptyState {
                                    icon: IconKind::Shield,
                                    title: "No rides yet".to_string(),
                                    body: "Join a ride to see its safety history here.".to_string(),
                                }
                            }
                        }
                    } else {
                        let chips: Vec<(i64, String, bool)> = rides
                            .iter()
                            .map(|ride| (ride.id, ride.title.clone(), selected_id == Some(ride.id)))
                            .collect();
                        rsx! {
                            div { class: "flex gap-2 overflow-x-auto no-scrollbar pb-1",
                                for (id, title, active) in chips {
                                    button {
                                        key: "{id}",
                                        class: if active {
                                            "h-10 px-4 rounded-full bg-crimson text-on-crimson text-sm font-bold whitespace-nowrap"
                                        } else {
                                            "h-10 px-4 rounded-full bg-card border border-line text-ink text-sm font-bold whitespace-nowrap"
                                        },
                                        onclick: move |_| selected.set(Some(id)),
                                        "{title}"
                                    }
                                }
                            }
                            if let Some(id) = selected_id {
                                SafetyDetail { key: "{id}-{version()}", ride_id: id }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SafetyDetail(ride_id: i64) -> Element {
    let mut sos_res = use_resource(move || async move { ride_sos(ride_id).await });
    let pings_res = use_resource(move || async move { ride_pings(ride_id).await });

    let is_captain = use_resource(move || async move {
        match get_ride(ride_id).await {
            Ok(detail) => detail.my_role == Some(RideRole::Captain),
            Err(_) => false,
        }
    });

    let sos_state = sos_res.read().clone();
    let pings_state = pings_res.read().clone();
    let can_resolve = *is_captain.read().as_ref().unwrap_or(&false);

    rsx! {
        div { class: "flex flex-col gap-4",
            // SOS history
            SectionTitle { text: "SOS alerts".to_string() }
            match sos_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load alerts: {e}") } },
                Some(Ok(alerts)) => {
                    if alerts.is_empty() {
                        rsx! {
                            Card {
                                EmptyState {
                                    icon: IconKind::Shield,
                                    title: "No alerts".to_string(),
                                    body: "Nothing has gone wrong on this ride. Long may it continue.".to_string(),
                                }
                            }
                        }
                    } else {
                        rsx! {
                            div { class: "flex flex-col gap-3",
                                for alert in alerts.into_iter() {
                                    SosRow {
                                        key: "{alert.id}",
                                        alert,
                                        can_resolve,
                                        on_resolve: move |alert_id| {
                                            spawn(async move {
                                                let _ = resolve_sos(alert_id).await;
                                                sos_res.restart();
                                            });
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Pings
            SectionTitle { text: "Recent pings".to_string() }
            match pings_state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load pings: {e}") } },
                Some(Ok(events)) => {
                    if events.is_empty() {
                        rsx! {
                            Card {
                                EmptyState {
                                    icon: IconKind::Flag,
                                    title: "No pings yet".to_string(),
                                    body: "Stop, fuel, hazard, slow and regroup pings will show up here.".to_string(),
                                }
                            }
                        }
                    } else {
                        rsx! {
                            Card {
                                class: Some("flex flex-col gap-3".to_string()),
                                for ev in events.iter().take(15) {
                                    div { key: "{ev.id}", class: "flex items-center gap-3",
                                        PingChip { kind: ev.kind, on_select: |_| {} }
                                        div { class: "min-w-0 flex-1",
                                            h4 { class: "text-[15px] font-bold text-ink truncate", "{ev.name}" }
                                        }
                                        span { class: "text-xs text-muted tabular-nums", "{fmt_ms(ev.at_ms)}" }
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
fn SosRow(alert: SosAlert, can_resolve: bool, on_resolve: EventHandler<i64>) -> Element {
    let when = fmt_ms(alert.at_ms);
    let coords = match (alert.lat, alert.lng) {
        (Some(lat), Some(lng)) => format!("{lat:.5}, {lng:.5}"),
        _ => "No position shared".to_string(),
    };
    rsx! {
        Card {
            class: Some("flex flex-col gap-2".to_string()),
            div { class: "flex items-center justify-between gap-2",
                h4 { class: "font-display text-base font-semibold text-ink", "SOS from {alert.name}" }
                Chip { label: when, tone: ChipTone::Danger }
            }
            if !alert.note.is_empty() {
                p { class: "text-sm text-ink", "{alert.note}" }
            }
            p { class: "text-xs text-muted font-mono tabular-nums", "{coords}" }
            if can_resolve {
                Button {
                    text: "Mark resolved".to_string(),
                    variant: crate::components::ui::BtnVariant::Secondary,
                    onclick: move |_| on_resolve.call(alert.id),
                }
            }
        }
    }
}

/// Resolve helpers
fn fmt_ms(at_ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(at_ms)
        .map(|d| d.with_timezone(&chrono::Local).format("%d %b %H:%M").to_string())
        .unwrap_or_default()
}
