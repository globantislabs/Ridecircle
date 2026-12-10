//! Formation screen: ordered riding formation with captain role assignment.

use dioxus::prelude::*;

use crate::components::ui::{Card, Chip, ChipTone, EmptyState, ErrorBanner, SectionTitle, Spinner};
use crate::domain::{RideRole, formation_order};
use crate::server::api::{get_ride, set_member_role, RoleForm};
use crate::session::use_session;

#[component]
pub fn Formation(ride_id: i64) -> Element {
    let session = use_session();
    let mut version = use_signal(|| 0u64);
    let detail_res = use_resource(move || async move {
        let _v = version();
        get_ride(ride_id).await
    });

    let me_id = session.user().map(|u| u.id).unwrap_or(-1);

        let detail_state = detail_res.read().clone();
    match detail_state {
        None => rsx! { Spinner { label: "Loading formation".to_string() } },
        Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load this ride: {e}") } },
        Some(Ok(detail)) => {
            let is_captain = detail.is_captain;
            let mut members = detail.members.clone();
            formation_order(&mut members);
            let rows: Vec<(usize, i64, String, RideRole, bool)> = members
                .iter()
                .enumerate()
                .map(|(pos, m)| (pos + 1, m.user_id, m.display_name.clone(), m.role, m.user_id == me_id))
                .collect();

            rsx! {
                div { class: "flex flex-col gap-5",
                    SectionTitle { text: "Formation".to_string() }
                    p { class: "text-sm text-muted",
                        "The captain rides first, the sweep rides last. Everyone else holds their place in the line."
                    }

                    if is_captain {
                        p { class: "text-xs font-bold text-crimson uppercase tracking-wide",
                            "You are the captain — tap a rider to change their role"
                        }
                    }

                    if detail.members.is_empty() {
                        Card {
                            EmptyState {
                                icon: crate::components::IconKind::Users,
                                title: "No riders yet".to_string(),
                                body: "Share the invite code so people can join the ride.".to_string(),
                            }
                        }
                    } else {
                        Card {
                            ul { class: "flex flex-col",
                                for (pos, user_id, name, role, is_me) in rows {
                                    MemberRowFormatted {
                                        key: "{user_id}",
                                        position: pos,
                                        user_id,
                                        name,
                                        role,
                                        is_me,
                                        is_captain,
                                        on_set_role: move |r| {
                                            spawn(async move {
                                                let _ = set_member_role(ride_id, RoleForm { user_id, role: r }).await;
                                                version.set(version() + 1);
                                            });
                                        },
                                    }
                                }
                            }
                        }
                    }

                    Card {
                        class: Some("flex flex-col gap-2".to_string()),
                        span { class: "text-xs font-bold text-muted uppercase tracking-wide", "Roles" }
                        div { class: "flex flex-wrap gap-2",
                            Chip { label: "Captain — leads".to_string(), tone: ChipTone::Route }
                            Chip { label: "Sweep — closes the group".to_string(), tone: ChipTone::Neutral }
                            Chip { label: "Pillion — passenger".to_string(), tone: ChipTone::Neutral }
                            Chip { label: "Rider — everyone else".to_string(), tone: ChipTone::Neutral }
                        }
                    }
                }
            }
        }
    }
}

/// One formation row with an optional role picker (captain view).
#[component]
fn MemberRowFormatted(
    position: usize,
    user_id: i64,
    name: String,
    role: RideRole,
    is_me: bool,
    is_captain: bool,
    on_set_role: EventHandler<RideRole>,
) -> Element {
    let role_chip = match role {
        RideRole::Captain => rsx! { Chip { label: "Captain".to_string(), tone: ChipTone::Route } },
        RideRole::Sweep => rsx! { Chip { label: "Sweep".to_string(), tone: ChipTone::Neutral } },
        RideRole::Pillion => rsx! { Chip { label: "Pillion".to_string(), tone: ChipTone::Neutral } },
        RideRole::Rider => rsx! { Chip { label: "Rider".to_string(), tone: ChipTone::Neutral } },
    };

    rsx! {
        li { class: "flex items-center gap-3 py-2",
            span { class: "w-6 text-center font-display font-semibold text-muted tabular-nums", "{position}" }
            div { class: "min-w-0 flex-1",
                h4 { class: "text-[15px] font-bold text-ink truncate",
                    "{name}"
                    if is_me {
                        span { class: "text-xs text-muted font-normal", " (you)" }
                    }
                }
            }
            if is_captain && role != RideRole::Captain {
                div { class: "flex gap-1",
                    for r in [RideRole::Rider, RideRole::Sweep, RideRole::Pillion] {
                        button {
                            key: "{r:?}",
                            class: if role == r {
                                "h-8 px-2 rounded-full bg-crimson text-on-crimson text-xs font-bold"
                            } else {
                                "h-8 px-2 rounded-full border border-line text-muted text-xs font-bold"
                            },
                            onclick: move |_| on_set_role.call(r),
                            {role_short(r)}
                        }
                    }
                }
            } else {
                {role_chip}
            }
        }
    }
}

fn role_short(role: RideRole) -> &'static str {
    match role {
        RideRole::Captain => "C",
        RideRole::Rider => "R",
        RideRole::Sweep => "S",
        RideRole::Pillion => "P",
    }
}
