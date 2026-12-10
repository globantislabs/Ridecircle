//! Live map screen: joins the realtime room of a joined ride, shares the
//! device GPS position (throttled), renders riders/stops on the offline
//! vector map and hosts the ping / push-to-talk / SOS controls plus chat.

use dioxus::prelude::*;
use dioxus::fullstack::{use_websocket, WebSocketOptions};

use crate::components::cards::PingChip;
use crate::components::map_view::{MapMarker, MapPath, MapView, MarkerTone};
use crate::components::ride_controls::{PttButton, SosButton};
use crate::components::ui::{Avatar, Button, Card, Chip, ChipTone, EmptyState, ErrorBanner, SectionTitle, Spinner, TextInput};
use crate::domain::{
    ChatMessage, ClientMsg, LiveMember, PingKind, Ride, RideStatus, SosAlert, ServerMsg,
    POSITION_MIN_INTERVAL_MS, should_send_position,
};
use crate::server::api::{my_rides, raise_sos, ride_chat, ride_sos};
use crate::server::live::ride_ws;
use crate::session::{use_geo, use_session};
use crate::views::Route;

#[component]
pub fn LiveMap() -> Element {
    let session = use_session();
    let nav = navigator();

    if !session.is_signed_in() {
        return rsx! {
            div { class: "p-4 pt-10 text-center",
                h1 { class: "font-display text-xl font-bold text-ink", "Sign in to see the live map" }
                Button { text: "Sign in".to_string(), full: true, onclick: move |_| { nav.push(Route::Login {}); } }
            }
        };
    }

    let rides_res = use_resource(move || async move { my_rides().await });

    // Which ride is on the map right now.
    let mut ride_id = use_signal(|| None::<i64>);

    // Auto-pick a live ride when the list first arrives.
    use_effect(move || {
        if ride_id().is_none() {
            if let Some(Ok(rides)) = rides_res.read().as_ref() {
                if let Some(live) = rides.iter().find(|r| r.status == RideStatus::Live) {
                    ride_id.set(Some(live.id));
                }
            }
        }
    });

    // Clone the resource state out of the signal guard before matching.
    let rides_state = rides_res.read().clone();
    match rides_state {
        None => rsx! { Spinner { label: "Loading your rides".to_string() } },
        Some(Err(e)) => rsx! {
            div { class: "p-4", ErrorBanner { msg: format!("Could not load rides: {e}") } }
        },
        Some(Ok(rides)) => {
            let current = ride_id().and_then(|id| rides.iter().find(|r| r.id == id).cloned());
            rsx! {
                div { class: "p-4 pb-8 flex flex-col gap-4",
                    // Ride selector
                    RideSelector { rides: rides.clone(), selected: ride_id, on_select: move |id| ride_id.set(Some(id)) }

                    match current {
                        None => rsx! {
                            Card {
                                EmptyState {
                                    icon: crate::components::IconKind::Map,
                                    title: "Pick a ride to go live".to_string(),
                                    body: "Choose one of your rides above to open its live room. Create one from the + button.".to_string(),
                                }
                            }
                        },
                        Some(ride) => rsx! {
                            LiveRoom { key: "{ride.id}", ride }
                        },
                    }
                }
            }
        },
    }
}

/// Ride picker row of chips.
#[component]
fn RideSelector(rides: Vec<Ride>, selected: Signal<Option<i64>>, on_select: EventHandler<i64>) -> Element {
    if rides.is_empty() {
        return rsx! {};
    }
    let chips: Vec<(i64, bool, String, bool)> = rides
        .iter()
        .map(|ride| {
            (
                ride.id,
                selected() == Some(ride.id),
                ride.title.clone(),
                ride.status == RideStatus::Live,
            )
        })
        .collect();
    rsx! {
        div { class: "flex gap-2 overflow-x-auto no-scrollbar pb-1",
            for (id, is_active, title, live) in chips {
                button {
                    key: "{id}",
                    class: if is_active {
                        "h-10 px-4 rounded-full bg-crimson text-on-crimson text-sm font-bold whitespace-nowrap"
                    } else {
                        "h-10 px-4 rounded-full bg-card border border-line text-ink text-sm font-bold whitespace-nowrap"
                    },
                    onclick: move |_| on_select.call(id),
                    "{title}"
                    if live {
                        span { class: "ml-2 h-2 w-2 rounded-full bg-live inline-block" }
                    }
                }
            }
        }
    }
}

/// The connected live room for one ride.
#[component]
fn LiveRoom(ride: Ride) -> Element {
    let session = use_session();
    let geo = use_geo();
    let me_id = session.user().map(|u| u.id).unwrap_or(-1);

    let mut socket = use_websocket(move || ride_ws(ride.id, WebSocketOptions::new()));

    // ---- room state ----
    let mut members = use_signal(|| Vec::<LiveMember>::new());
    let mut chat = use_signal(|| Vec::<ChatMessage>::new());
    let mut alerts = use_signal(|| Vec::<SosAlert>::new());
    let mut talking_ids = use_signal(|| Vec::<i64>::new());
    let mut my_talking = use_signal(|| false);
    let mut chat_open = use_signal(|| false);
    let mut chat_draft = use_signal(String::new);
    let mut last_sent_ms = use_signal(|| None::<i64>);
    let mut connected_note = use_signal(|| None::<String>);

    // Load persisted history (chat + SOS) for this ride once.
    let ride_id_for_history = ride.id;
    use_effect(move || {
        spawn(async move {
            if let Ok(mut history) = ride_chat(ride_id_for_history).await {
                chat.set(history);
            }
            if let Ok(history) = ride_sos(ride_id_for_history).await {
                alerts.set(history);
            }
        });
    });

    // Receive loop: connect, then keep reading until the ride changes.
    use_future(move || async move {
        loop {
            connected_note.set(None);
            _ = socket.connect().await;
            // Ask for a fresh snapshot each (re)connection by just being here;
            // the server sends RoomState on upgrade.
            while let Ok(msg) = socket.recv().await {
                match msg {
                    ServerMsg::RoomState { members: list } => {
                        members.set(list);
                    }
                    ServerMsg::Position { rider_id, lat, lng, .. } => {
                        members.with_mut(|list| {
                            if let Some(m) = list.iter_mut().find(|m| m.user_id == rider_id) {
                                m.lat = Some(lat);
                                m.lng = Some(lng);
                            }
                        });
                    }
                    ServerMsg::Ping { rider_id, name, kind, at_ms } => {
                        connected_note.set(Some(format!("{name}: {} ping", ping_word(kind))));
                        let _ = (rider_id, at_ms);
                    }
                    ServerMsg::Chat { msg } => {
                        chat.with_mut(|list| list.push(msg));
                    }
                    ServerMsg::Sos { alert } => {
                        alerts.with_mut(|list| list.insert(0, alert));
                    }
                    ServerMsg::Talking { rider_id, active } => {
                        talking_ids.with_mut(|list| {
                            if active && !list.contains(&rider_id) {
                                list.push(rider_id);
                            } else if !active {
                                list.retain(|id| *id != rider_id);
                            }
                        });
                    }
                    ServerMsg::MemberJoined { member } => {
                        members.with_mut(|list| {
                            if !list.iter().any(|m| m.user_id == member.user_id) {
                                list.push(member);
                            }
                        });
                    }
                    ServerMsg::MemberLeft { rider_id } => {
                        members.with_mut(|list| list.retain(|m| m.user_id != rider_id));
                        talking_ids.with_mut(|list| list.retain(|id| *id != rider_id));
                    }
                    ServerMsg::Rejected { reason } => {
                        connected_note.set(Some(reason));
                    }
                }
            }
            // Disconnected: brief pause then reconnect (use_future restarts loop).
            connected_note.set(Some("Live room offline, retrying…".to_string()));
            futures_timer::Delay::new(std::time::Duration::from_secs(2)).await;
        }
    });

    // Share my GPS position, throttled to the shared rule.
    use_effect(move || {
        let fix = geo.coords();
        spawn(async move {
            let now = chrono::Utc::now().timestamp_millis();
            if let Some((lat, lng)) = fix {
                if should_send_position(last_sent_ms(), now, POSITION_MIN_INTERVAL_MS) {
                    last_sent_ms.set(Some(now));
                    _ = socket.send(ClientMsg::Position { lat, lng }).await;
                }
            }
        });
    });

    // ---- map data ----
    let my_pos = geo.coords();
    let mut markers: Vec<MapMarker> = Vec::new();
    if let Some((lat, lng)) = my_pos {
        markers.push(MapMarker {
            id: me_id,
            lat,
            lng,
            label: "You".to_string(),
            tone: MarkerTone::Me,
        });
    }
    for m in members.read().iter() {
        if m.user_id != me_id {
            if let (Some(lat), Some(lng)) = (m.lat, m.lng) {
                let talking = talking_ids.read().contains(&m.user_id);
                markers.push(MapMarker {
                    id: m.user_id,
                    lat,
                    lng,
                    label: if talking { format!("{} (talking)", m.display_name) } else { m.display_name.clone() },
                    tone: MarkerTone::Rider,
                });
            }
        }
    }
    let open_sos = alerts.read().iter().find(|a| a.id > 0 && a.ride_id == ride.id).cloned();
    // The room already filters alerts to this ride's history; mark the newest unresolved one.
    let newest_alert = alerts.read().first().cloned();
    if let Some(alert) = newest_alert {
        if let (Some(lat), Some(lng)) = (alert.lat, alert.lng) {
            markers.push(MapMarker {
                id: 900_000 + alert.id,
                lat,
                lng,
                label: "SOS".to_string(),
                tone: MarkerTone::Sos,
            });
        }
    }

    let path = MapPath::default();

    let online = members.read().len();
    let chat_n = chat.read().len();
    let talking_name: Option<String> = {
        let ids = talking_ids.read();
        let list = members.read();
        ids.iter()
            .find_map(|id| list.iter().find(|m| m.user_id == *id).map(|m| m.display_name.clone()))
    };

    // An alert counts as open for one hour after it was raised.
    let open_banner: Option<String> = alerts
        .read()
        .first()
        .filter(|a| chrono::Utc::now().timestamp_millis() - a.at_ms < 60 * 60 * 1000)
        .map(|a| format!("SOS from {} — open", a.name));

    rsx! {
        div { class: "flex flex-col gap-4",
            // Header: ride + live status
            div { class: "flex items-center justify-between",
                h2 { class: "font-display text-lg font-semibold text-ink truncate", "{ride.title}" }
                Chip { label: format!("{online} online"), tone: ChipTone::Live, icon: None::<crate::components::IconKind> }
            }

            if let Some(note) = connected_note() {
                p { class: "text-xs text-muted", "{note}" }
            }

            // Open SOS banner (raised within the last hour)
            if let Some(banner) = open_banner {
                div { class: "rounded-md bg-error-container text-on-error-container px-4 py-3 text-sm font-bold flex items-center gap-2",
                    "{banner}"
                }
            }

            // The offline map
            MapView { markers, height: 300, empty_label: Some("Waiting for GPS fix…".to_string()) }

            // Who is talking
            if let Some(name) = talking_name {
                p { class: "text-sm font-bold text-live", "{name} is talking…" }
            }

            // Ping bar
            SectionTitle { text: "Pings".to_string() }
            div { class: "flex gap-2 flex-wrap",
                for kind in [PingKind::Stop, PingKind::Fuel, PingKind::Hazard, PingKind::Slow, PingKind::Regroup] {
                    PingChip {
                        key: "{kind:?}",
                        kind,
                        on_select: move |k| {
                            spawn(async move {
                                _ = socket.send(ClientMsg::Ping { kind: k }).await;
                            });
                        },
                    }
                }
            }

            // Control dock: PTT + chat + SOS
            div { class: "flex items-center gap-3 mt-2",
                PttButton {
                    active: my_talking(),
                    on_talk: move |state| {
                        my_talking.set(state);
                        spawn(async move {
                            _ = socket.send(ClientMsg::Talking { active: state }).await;
                        });
                    },
                }
                button {
                    class: "h-14 flex-1 rounded-full bg-card border border-line text-ink font-bold inline-flex items-center justify-center gap-2",
                    onclick: move |_| chat_open.set(!chat_open()),
                    "Chat ({chat_n})"
                }
                SosButton {
                    on_confirm: move |_| {
                        let pos = geo.coords();
                        let ride_id = ride.id;
                        spawn(async move {
                            let (lat, lng) = match pos {
                                Some((a, b)) => (Some(a), Some(b)),
                                None => (None, None),
                            };
                            match raise_sos(ride_id, crate::server::api::SosForm { note: String::new(), lat, lng }).await {
                                Ok(alert) => alerts.with_mut(|list| list.insert(0, alert)),
                                Err(e) => connected_note.set(Some(format!("SOS failed: {e}"))),
                            }
                        });
                    },
                }
            }

            // Chat sheet
            if chat_open() {
                Card {
                    class: Some("max-h-72 overflow-y-auto".to_string()),
                    div { class: "flex flex-col gap-2",
                        for msg in chat.read().iter().rev().take(30) {
                            div { key: "{msg.id}", class: "flex items-start gap-2",
                                Avatar { name: msg.name.clone(), size: 28 }
                                div { class: "min-w-0",
                                    p { class: "text-xs text-muted", "{msg.name}" }
                                    p { class: "text-[15px] text-ink break-words", "{msg.body}" }
                                }
                            }
                        }
                        if chat.read().is_empty() {
                            p { class: "text-sm text-muted py-2", "No messages yet." }
                        }
                    }
                    div { class: "flex gap-2 mt-3",
                        div { class: "flex-1",
                            TextInput { label: String::new(), value: chat_draft, placeholder: "Type a message…" }
                        }
                        button {
                            class: "h-12 w-12 rounded-full bg-crimson text-on-crimson flex items-center justify-center shrink-0",
                            aria_label: "Send chat message",
                            onclick: move |_| {
                                let body = chat_draft().trim().to_string();
                                if body.is_empty() { return; }
                                chat_draft.set(String::new());
                                spawn(async move {
                                    _ = socket.send(ClientMsg::Chat { body }).await;
                                });
                            },
                            crate::components::Icon { kind: crate::components::IconKind::Send, size: 20 }
                        }
                    }
                }
            }
        }
    }
}

fn ping_word(kind: PingKind) -> &'static str {
    match kind {
        PingKind::Stop => "stop",
        PingKind::Fuel => "fuel",
        PingKind::Hazard => "hazard",
        PingKind::Slow => "slow",
        PingKind::Regroup => "regroup",
    }
}
