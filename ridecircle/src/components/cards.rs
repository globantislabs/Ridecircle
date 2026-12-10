//! Card components: rides, stops, members, clubs. Max 2-3 data points per card.

use dioxus::prelude::*;

use crate::components::icons::{Icon, IconKind};
use crate::components::ui::{Avatar, Chip, ChipTone, StatPill};
use crate::domain::{Club, Ride, RideMember, RideRole, RideStatus, RideStop, PingKind};

fn status_chip(status: RideStatus) -> Element {
    let (label, tone) = match status {
        RideStatus::Planning => ("Planning", ChipTone::Neutral),
        RideStatus::Scheduled => ("Scheduled", ChipTone::Route),
        RideStatus::Live => ("Live", ChipTone::Live),
        RideStatus::Completed => ("Completed", ChipTone::Neutral),
        RideStatus::Cancelled => ("Cancelled", ChipTone::Danger),
    };
    rsx! { Chip { label: label.to_string(), tone } }
}

fn role_chip(role: RideRole) -> Element {
    let (label, tone) = match role {
        RideRole::Captain => ("Captain", ChipTone::Route),
        RideRole::Rider => ("Rider", ChipTone::Neutral),
        RideRole::Sweep => ("Sweep", ChipTone::Neutral),
        RideRole::Pillion => ("Pillion", ChipTone::Neutral),
    };
    rsx! { Chip { label: label.to_string(), tone } }
}

/// Hero card for a ride: title, 3 stats, status, and an open action.
#[component]
pub fn RideCard(ride: Ride, on_open: EventHandler<i64>) -> Element {
    let id = ride.id;
    let starts = ride.starts_at.format("%a, %d %b · %H:%M").to_string();
    rsx! {
        article { class: "bg-card border border-line rounded-lg p-4 flex flex-col gap-3",
            div { class: "flex items-start justify-between gap-3",
                div { class: "min-w-0",
                    h3 { class: "font-display text-lg font-semibold text-ink truncate", "{ride.title}" }
                    p { class: "text-sm text-muted mt-0.5", "{starts}" }
                }
                {status_chip(ride.status)}
            }
            div { class: "grid grid-cols-3 gap-2",
                StatPill { value: format!("{:.0} km", ride.distance_km), label: "Distance" }
                StatPill {
                    value: format!("{}h {:02}m", ride.duration_min / 60, ride.duration_min % 60),
                    label: "Duration",
                }
                StatPill { value: ride.rider_count.to_string(), label: "Riders" }
            }
            button {
                class: "h-12 rounded-full bg-crimson text-on-crimson font-bold text-[15px] w-full",
                onclick: move |_| on_open.call(id),
                "View ride"
            }
        }
    }
}

/// Compact ride row for lists.
#[component]
pub fn RideRow(ride: Ride, on_open: EventHandler<i64>) -> Element {
    let id = ride.id;
    let starts = ride.starts_at.format("%d %b · %H:%M").to_string();
    let meta = format!(
        "{} · {:.0} km · {} riders",
        starts, ride.distance_km, ride.rider_count
    );
    rsx! {
        button {
            class: "w-full bg-card border border-line rounded-md p-3 flex items-center gap-3 text-left",
            onclick: move |_| on_open.call(id),
            div { class: "h-10 w-10 rounded-full bg-surface-mid flex items-center justify-center text-muted shrink-0",
                Icon { kind: IconKind::Route, size: 20 }
            }
            div { class: "min-w-0 flex-1",
                div { class: "flex items-center gap-2",
                    h3 { class: "font-display text-[15px] font-semibold text-ink truncate", "{ride.title}" }
                    {status_chip(ride.status)}
                }
                p { class: "text-xs text-muted mt-0.5 tabular-nums", "{meta}" }
            }
            Icon { kind: IconKind::ChevronRight, size: 18, class: "text-muted shrink-0".to_string() }
        }
    }
}

/// Waypoint row with its visit order.
#[component]
pub fn StopRow(stop: RideStop, #[props(default = false)] last: bool) -> Element {
    let coords = format!("{:.5}, {:.5}", stop.lat, stop.lng);
    rsx! {
        li { class: "flex gap-3",
            div { class: "flex flex-col items-center",
                div { class: "h-8 w-8 rounded-full bg-secondary-container text-on-secondary-container font-display font-semibold text-sm flex items-center justify-center shrink-0",
                    "{stop.seq}"
                }
                if !last {
                    div { class: "w-px flex-1 bg-line my-1" }
                }
            }
            div { class: "pb-3 min-w-0",
                h4 { class: "text-[15px] font-bold text-ink truncate", "{stop.name}" }
                p { class: "text-xs text-muted font-mono tabular-nums", "{coords}" }
            }
        }
    }
}

/// One ride member with role and formation position.
#[component]
pub fn MemberRow(member: RideMember, position: usize) -> Element {
    rsx! {
        li { class: "flex items-center gap-3 py-2",
            span { class: "w-6 text-center font-display font-semibold text-muted tabular-nums", "{position}" }
            Avatar { name: member.display_name.clone() }
            div { class: "min-w-0 flex-1",
                h4 { class: "text-[15px] font-bold text-ink truncate", "{member.display_name}" }
            }
            {role_chip(member.role)}
        }
    }
}

/// Club card with join / leave action.
#[component]
pub fn ClubCard(club: Club, on_toggle: EventHandler<i64>) -> Element {
    let id = club.id;
    rsx! {
        article { class: "bg-card border border-line rounded-lg p-4 flex flex-col gap-2",
            div { class: "flex items-start justify-between gap-2",
                h3 { class: "font-display text-lg font-semibold text-ink", "{club.name}" }
                Chip { label: format!("{} members", club.member_count), tone: ChipTone::Neutral }
            }
            p { class: "text-sm text-muted", "{club.description}" }
            button {
                class: if club.is_member {
                    "h-11 rounded-full border border-line text-ink font-bold text-sm w-full"
                } else {
                    "h-11 rounded-full bg-crimson text-on-crimson font-bold text-sm w-full"
                },
                onclick: move |_| on_toggle.call(id),
                if club.is_member { "Leave club" } else { "Join" }
            }
        }
    }
}

/// A ping chip row entry used by the ping selector.
#[component]
pub fn PingChip(kind: PingKind, on_select: EventHandler<PingKind>) -> Element {
    let (icon, label) = match kind {
        PingKind::Stop => (IconKind::Coffee, "Stop"),
        PingKind::Fuel => (IconKind::Fuel, "Fuel"),
        PingKind::Hazard => (IconKind::AlertTriangle, "Hazard"),
        PingKind::Slow => (IconKind::Gauge, "Slow"),
        PingKind::Regroup => (IconKind::Flag, "Regroup"),
    };
    rsx! {
        button {
            class: "h-11 px-3 rounded-full bg-card border border-line text-ink text-sm font-bold inline-flex items-center gap-1.5",
            onclick: move |_| on_select.call(kind),
            Icon { kind: icon, size: 16 }
            "{label}"
        }
    }
}
