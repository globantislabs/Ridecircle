//! Ride detail: full info, membership actions, invite code, captain controls.

use dioxus::prelude::*;

use crate::components::cards::{MemberRow, StopRow};
use crate::components::icons::{Icon, IconKind};
use crate::components::ui::{Button, Card, Chip, ChipTone, EmptyState, ErrorBanner, SectionTitle, Spinner, StatPill, TextInput};
use crate::domain::{NewStop, RideStatus, formation_order};
use crate::server::api::{add_stop, get_ride, join_ride, leave_ride, set_ride_status, StatusForm};
use crate::session::use_geo;
use crate::views::Route;

#[component]
pub fn RideDetail(id: i64) -> Element {
    // Bump to refetch after mutations.
    let mut version = use_signal(|| 0u64);
    let detail_res = use_resource(move || async move {
        let _v = version();
        get_ride(id).await
    });
    let on_refresh = move |_| version.set(version() + 1);

        let detail_state = detail_res.read().clone();
    match detail_state {
        None => rsx! { Spinner { label: "Loading ride".to_string() } },
        Some(Err(e)) => rsx! {
            div { class: "flex flex-col gap-4",
                ErrorBanner { msg: format!("Could not load this ride: {e}") }
                Link { to: Route::Home {}, class: "text-sm font-bold text-crimson", "Back to home" }
            }
        },
        Some(Ok(detail)) => rsx! {
            RideDetailInner {
                key: "{detail.ride.id}-{version()}",
                detail,
                on_refresh,
            }
        },
    }
}

#[component]
fn RideDetailInner(detail: crate::domain::RideDetail, on_refresh: EventHandler<()>) -> Element {
    let nav = navigator();
    let geo = use_geo();

    let ride = detail.ride.clone();
    let mut members = detail.members.clone();
    formation_order(&mut members);
    let stops = detail.stops.clone();
    let is_member = detail.my_role.is_some();
    let is_captain = detail.is_captain;

    let join_code = use_signal(String::new);
    let mut stop_name = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut copied = use_signal(|| false);

    let do_join = move |_| {
        spawn(async move {
            busy.set(true);
            error.set(None);
            match join_ride(crate::server::api::JoinForm { code: join_code() }).await {
                Ok(_) => on_refresh.call(()),
                Err(e) => error.set(Some(join_error(&e.to_string()))),
            }
            busy.set(false);
        });
    };

    let do_leave = move |_| {
        spawn(async move {
            busy.set(true);
            match leave_ride(ride.id).await {
                Ok(()) => {
                    let _ = nav.replace(Route::Home {});
                }
                Err(e) => error.set(Some(format!("Could not leave: {e}"))),
            }
            busy.set(false);
        });
    };

    let set_status = move |status: RideStatus| {
        spawn(async move {
            busy.set(true);
            error.set(None);
            match set_ride_status(ride.id, StatusForm { status }).await {
                Ok(_) => on_refresh.call(()),
                Err(e) => error.set(Some(format!("Could not update status: {e}"))),
            }
            busy.set(false);
        });
    };

    let add_stop_here = move |_| {
        let name = stop_name().trim().to_string();
        if name.is_empty() {
            error.set(Some("Name the waypoint first.".to_string()));
            return;
        }
        let Some((lat, lng)) = geo.coords() else {
            error.set(Some("No GPS fix yet — enable location.".to_string()));
            return;
        };
        spawn(async move {
            match add_stop(ride.id, NewStop { name, lat, lng }).await {
                Ok(_) => {
                    stop_name.set(String::new());
                    on_refresh.call(());
                }
                Err(e) => error.set(Some(format!("Could not add stop: {e}"))),
            }
        });
    };

    let starts = ride.starts_at.format("%a, %d %b · %H:%M").to_string();

    rsx! {
        div { class: "flex flex-col gap-5",
            // Hero
            div { class: "flex items-start justify-between gap-3",
                div { class: "min-w-0",
                    h1 { class: "font-display text-xl font-bold text-ink", "{ride.title}" }
                    p { class: "text-sm text-muted mt-1", "{starts}" }
                }
                match ride.status {
                    RideStatus::Planning => rsx! { Chip { label: "Planning".to_string(), tone: ChipTone::Neutral } },
                    RideStatus::Scheduled => rsx! { Chip { label: "Scheduled".to_string(), tone: ChipTone::Route } },
                    RideStatus::Live => rsx! { Chip { label: "Live".to_string(), tone: ChipTone::Live } },
                    RideStatus::Completed => rsx! { Chip { label: "Completed".to_string(), tone: ChipTone::Neutral } },
                    RideStatus::Cancelled => rsx! { Chip { label: "Cancelled".to_string(), tone: ChipTone::Danger } },
                }
            }

            if !ride.description.is_empty() {
                p { class: "text-[15px] text-ink", "{ride.description}" }
            }

            Card {
                div { class: "grid grid-cols-3 gap-2",
                    StatPill { value: format!("{:.0} km", ride.distance_km), label: "Distance" }
                    StatPill {
                        value: format!("{}h {:02}m", ride.duration_min / 60, ride.duration_min % 60),
                        label: "Est. duration",
                    }
                    StatPill { value: ride.rider_count.to_string(), label: "Riders" }
                }
            }

            if let Some(msg) = error() {
                ErrorBanner { msg }
            }

            // Membership actions
            if is_member {
                Card {
                    class: Some("flex flex-col gap-3".to_string()),
                    div {
                        span { class: "text-xs font-bold text-muted uppercase tracking-wide", "Invite code" }
                        div { class: "flex items-center gap-2 mt-1",
                            code { class: "font-mono text-lg text-ink tracking-wider", "{ride.invite_code}" }
                            button {
                                class: "h-9 px-3 rounded-full border border-line text-sm font-bold text-ink",
                                onclick: move |_| {
                                    let code = ride.invite_code.clone();
                                    spawn(async move {
                                        document::eval(&format!(
                                            "navigator.clipboard && navigator.clipboard.writeText('{}'); 'ok'",
                                            code
                                        ));
                                        copied.set(true);
                                    });
                                },
                                if copied() { "Copied" } else { "Copy" }
                            }
                        }
                        p { class: "text-xs text-muted mt-2", "Share this code so riders can join. Only members can see it." }
                    }
                }

                div { class: "grid grid-cols-2 gap-2",
                    Button { text: "Live map".to_string(), onclick: move |_| { nav.push(Route::LiveMap {}); } }
                    Button {
                        text: "Formation".to_string(),
                        variant: crate::components::ui::BtnVariant::Secondary,
                        onclick: move |_| { nav.push(Route::Formation { ride_id: ride.id }); },
                    }
                }

                // Captain controls
                if is_captain {
                    SectionTitle { text: "Captain controls".to_string() }
                    Card {
                        class: Some("flex flex-col gap-3".to_string()),
                        div { class: "flex flex-wrap gap-2",
                            if ride.status == RideStatus::Planning {
                                Button {
                                    text: "Schedule".to_string(),
                                    onclick: move |_| set_status(RideStatus::Scheduled),
                                    disabled: busy(),
                                }
                            }
                            if ride.status == RideStatus::Scheduled {
                                Button { text: "Go live".to_string(), onclick: move |_| set_status(RideStatus::Live), disabled: busy() }
                            }
                            if ride.status == RideStatus::Live {
                                Button {
                                    text: "Finish ride".to_string(),
                                    onclick: move |_| set_status(RideStatus::Completed),
                                    disabled: busy(),
                                }
                            }
                            if ride.status == RideStatus::Planning || ride.status == RideStatus::Scheduled || ride.status == RideStatus::Live {
                                Button {
                                    text: "Cancel ride".to_string(),
                                    variant: crate::components::ui::BtnVariant::Secondary,
                                    onclick: move |_| set_status(RideStatus::Cancelled),
                                    disabled: busy(),
                                }
                            }
                        }
                        if ride.status == RideStatus::Planning {
                            div { class: "flex gap-2 items-end",
                                div { class: "flex-1",
                                    TextInput { label: "New waypoint", value: stop_name, placeholder: "Fuel stop" }
                                }
                                button {
                                    class: "h-12 w-12 rounded-full bg-crimson text-on-crimson flex items-center justify-center shrink-0",
                                    aria_label: "Add waypoint at my position",
                                    onclick: add_stop_here,
                                    Icon { kind: IconKind::Plus, size: 20 }
                                }
                            }
                        }
                    }
                }

                if !is_captain {
                    Button {
                        text: "Leave ride".to_string(),
                        variant: crate::components::ui::BtnVariant::Secondary,
                        full: true,
                        disabled: busy(),
                        onclick: do_leave,
                    }
                }
            } else {
                // Non-member: public rides show a join box (invite code gate).
                if ride.status.is_joinable() {
                    Card {
                        class: Some("flex flex-col gap-3".to_string()),
                        h3 { class: "font-display text-base font-semibold text-ink", "Join this ride" }
                        TextInput { label: "Invite code", value: join_code, placeholder: "RC-482KZ", mono: true }
                        Button {
                            text: if busy() { "Joining…".to_string() } else { "Join".to_string() },
                            full: true,
                            disabled: busy(),
                            onclick: do_join,
                        }
                        p { class: "text-xs text-muted", "Ask the captain for the code. It works until the ride goes live." }
                    }
                } else {
                    Card {
                        EmptyState {
                            icon: IconKind::Info,
                            title: "Not accepting riders".to_string(),
                            body: "This ride is live, completed or cancelled — joining is closed.".to_string(),
                        }
                    }
                }
            }

            // Members
            if is_member {
                SectionTitle { text: "Formation".to_string() }
                Card {
                    ul { class: "flex flex-col",
                        for (pos, member) in members.iter().enumerate() {
                            MemberRow { key: "{member.user_id}", member: member.clone(), position: pos + 1 }
                        }
                    }
                }
            }

            // Route
            SectionTitle { text: "Route".to_string() }
            if stops.is_empty() {
                Card {
                    EmptyState {
                        icon: IconKind::Route,
                        title: "No waypoints".to_string(),
                        body: "The captain has not added waypoints yet.".to_string(),
                    }
                }
            } else {
                Card {
                    ol { class: "flex flex-col",
                        for (idx, stop) in stops.iter().enumerate() {
                            StopRow { key: "{stop.id}", stop: stop.clone(), last: idx + 1 == stops.len() }
                        }
                    }
                }
            }
        }
    }
}

fn join_error(raw: &str) -> String {
    let raw = raw.to_lowercase();
    if raw.contains("no ride with that invite code") {
        "No ride with that invite code.".into()
    } else if raw.contains("no longer accepting") {
        "This ride is no longer accepting riders.".into()
    } else if raw.contains("does not look right") {
        "That invite code does not look right.".into()
    } else if raw.contains("too many rides joined") {
        "You joined too many rides recently — try later.".into()
    } else if raw.contains("sign in") {
        "Please sign in first.".into()
    } else {
        "Could not join. Try again.".into()
    }
}
