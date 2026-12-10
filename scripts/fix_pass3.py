#!/usr/bin/env python3
"""Batch fix pass 3 for RideCircle compile errors."""
import re

def patch(path, pairs, count_check=True):
    s = open(path).read()
    for old, new in pairs:
        if old not in s:
            print(f"MISS in {path}: {old[:60]!r}")
        s = s.replace(old, new)
    open(path, "w").write(s)
    print("patched", path)

# ── Cargo.toml: futures_timer for cross-platform delays ──────────────────────
p = "Cargo.toml"
s = open(p).read()
if "futures-timer" not in s:
    s = s.replace('serde_json = "1"', 'serde_json = "1"\nfutures-timer = "3"')
    open(p, "w").write(s)
    print("Cargo.toml: added futures-timer")

# ── services: cross-platform delay helper ────────────────────────────────────
p = "src/services/time.rs"
s = open(p).read()
if "pub async fn delay" not in s:
    s = s.replace(
        "/// Device \"now\" in unix seconds (via JS, timezone-independent).",
        """/// Cross-platform sleep: `futures_timer` works on wasm, native and server
/// (tokio's timers don't exist on the client's wasm target).
pub async fn delay(secs: u64) {
    futures_timer::Delay::new(std::time::Duration::from_secs(secs)).await;
}

/// Device "now" in unix seconds (via JS, timezone-independent).""")
    open(p, "w").write(s)
    print("time.rs: delay helper")

for p in ["src/screens/admin.rs", "src/screens/chat.rs", "src/screens/live_map.rs", "src/screens/safety.rs"]:
    s = open(p).read()
    s = re.sub(r"tokio::time::sleep\(std::time::Duration::from_secs\((\d+)\)\)\.await;",
               r"time::delay(\1).await;", s)
    open(p, "w").write(s)
    print(p, "sleep replaced")

# ── live_map.rs ───────────────────────────────────────────────────────────────
p = "src/screens/live_map.rs"
s = open(p).read()
# use_websocket closure: return ServerFnError directly (E: Into<CapturedError>)
s = s.replace("""    let mut socket = use_websocket(move || {
        let id = room_id;
        let token = token.clone();
        async move {
            match id {
                Some(id) => live::ride_ws(id, token, WebSocketOptions::new())
                    .await
                    .map_err(|e| e.to_string()),
                None => Err("no-ride".to_string()),
            }
        }
    });""",
"""    let socket = use_websocket(move || {
        let id = room_id;
        let token = token.clone();
        async move {
            match id {
                Some(id) => live::ride_ws(id, token, WebSocketOptions::new()).await,
                None => Err(ServerFnError::new("no ride selected")),
            }
        }
    });""")
# receive loop: mut binding for recv
s = s.replace("""    // receive loop
    use_future(move || async move {
        loop {""",
"""    // receive loop
    use_future(move || async move {
        let mut socket = socket;
        loop {""")
# gps effect: mut socket for send (send is &self; keep clone for later)
s = s.replace("""            let (watch, mut eval) = geoloc::watch();
            let mut gps_note = gps_note.clone();
            let mut me = me.clone();
            let mut socket = socket.clone();""",
"""            let (watch, mut eval) = geoloc::watch();
            let mut gps_note = gps_note;
            let mut me = me;
            let socket = socket;""")
# send_sos: no let-else; get a fresh fix inside spawn
s = s.replace("""    let mut send_sos = move || {
        show_sos.set(false);
        let Some((lat, lng)) = me() else {
            action_error.set(Some("No GPS fix — SOS still raises at last known area".into()));
            // raise anyway with zeros — the group still gets alerted
        };
        let id = room_id.unwrap_or(0);
        let note = sos_note();
        let kind = sos_kind();
        spawn(async move {
            let (lat, lng) = me().unwrap_or((0.0, 0.0));
            match content::raise_sos(id, session::token(), kind, lat, lng, note).await {
                Ok(_) => sos_note.set(String::new()),
                Err(e) => action_error.set(Some(e.to_string())),
            }
        });
    };""",
"""    let mut send_sos = move || {
        show_sos.set(false);
        let id = room_id.unwrap_or(0);
        let note = sos_note();
        let kind = sos_kind();
        spawn(async move {
            let (lat, lng) = match geoloc::current().await {
                Some(p) => (p.lat, p.lng),
                None => {
                    action_error.set(Some("No GPS fix — alert sent at last known area".into()));
                    (0.0, 0.0)
                }
            };
            match content::raise_sos(id, session::token(), kind, lat, lng, note).await {
                Ok(_) => sos_note.set(String::new()),
                Err(e) => action_error.set(Some(e.to_string())),
            }
        });
    };""")
# status: WebsocketState
s = s.replace("""                div { class: "flex items-center gap-2 text-xs text-muted px-1",
                    match socket.status() {
                        dioxus::fullstack::WebSocketStatus::Connected => rsx! {
                            span { class: "w-2 h-2 rounded-full bg-live inline-block" }
                            "Live room connected"
                        },
                        _ => rsx! {
                            span { class: "w-2 h-2 rounded-full bg-route inline-block" }
                            "Reconnecting to live room… positions use last known"
                        },
                    }
                }""",
"""                div { class: "flex items-center gap-2 text-xs text-muted px-1",
                    match socket.status().read().clone() {
                        dioxus::fullstack::WebsocketState::Open => rsx! {
                            span { class: "w-2 h-2 rounded-full bg-live inline-block" }
                            "Live room connected"
                        },
                        _ => rsx! {
                            span { class: "w-2 h-2 rounded-full bg-route inline-block" }
                            "Reconnecting to live room… positions use last known"
                        },
                    }
                }""")
# drop_ping closure: fix let-else style (also non-diverging)
s = s.replace("""    let mut drop_ping = move |kind: PingKind| {
        show_ping.set(false);
        let Some((lat, lng)) = me() else {
            action_error.set(Some("No GPS fix yet — enable location first".into()));
            return;
        };
        let id = room_id.unwrap_or(0);
        spawn(async move {
            match content::create_ping(id, session::token(), kind, lat, lng, String::new()).await {
                Ok(_) => {}
                Err(e) => action_error.set(Some(e.to_string())),
            }
        });
    };""",
"""    let mut drop_ping = move |kind: PingKind| {
        show_ping.set(false);
        let id = room_id.unwrap_or(0);
        let fix = me();
        spawn(async move {
            let Some((lat, lng)) = fix else {
                action_error.set(Some("No GPS fix yet — enable location first".into()));
                return;
            };
            match content::create_ping(id, session::token(), kind, lat, lng, String::new()).await {
                Ok(_) => {}
                Err(e) => action_error.set(Some(e.to_string())),
            }
        });
    };""")
# SectionRiders prop: pass owned now
s = s.replace("SectionRiders { members: members(), now, my_id }",
              "SectionRiders { members: members(), now: now(), my_id }")
# pointer coordinate destructuring → Point2D fields
s = s.replace("let (x, y) = e.client_coordinates();", "let pt = e.client_coordinates();\n                                    let (x, y) = (pt.x, pt.y);")
open(p, "w").write(s)
print("live_map.rs done")

# ── chat.rs ───────────────────────────────────────────────────────────────────
p = "src/screens/chat.rs"
s = open(p).read()
s = s.replace("""    let mut socket = use_websocket(move || {
        let token = token.clone();
        async move {
            crate::api::live::ride_ws(id, token, WebSocketOptions::new())
                .await
                .map_err(|e| e.to_string())
        }
    });""",
"""    let socket = use_websocket(move || {
        let token = token.clone();
        async move {
            crate::api::live::ride_ws(id, token, WebSocketOptions::new()).await
        }
    });""")
s = s.replace("""    use_future(move || async move {
        loop {
            _ = socket.connect().await;
            while let Ok(msg) = socket.recv().await {
                match msg {
                    WsOut::Chat(m) => {""",
"""    use_future(move || async move {
        let mut socket = socket;
        loop {
            _ = socket.connect().await;
            while let Ok(msg) = socket.recv().await {
                match msg {
                    WsOut::Chat(m) => {""")
s = s.replace("tokio::time::sleep", "time::delay")  # safety net
open(p, "w").write(s)
print("chat.rs done")

# ── plan.rs: navigator replace discards value ────────────────────────────────
p = "src/screens/plan.rs"
s = open(p).read()
s = s.replace("Ok(r) => navigator().replace(crate::Route::RideDetail { id: r.id }),",
              "Ok(r) => {\n                    navigator().replace(crate::Route::RideDetail { id: r.id });\n                }")
open(p, "w").write(s)
print("plan.rs done")

# ── formation.rs: i64 arithmetic ──────────────────────────────────────────────
p = "src/screens/formation.rs"
s = open(p).read()
s = s.replace("let to = idx as i64 + dir;", "let to = idx as i64 + dir as i64;")
open(p, "w").write(s)
print("formation.rs done")

# ── garage.rs: storage returns Option ─────────────────────────────────────────
p = "src/screens/garage.rs"
s = open(p).read()
s = s.replace("if let Ok(raw) = storage::get(storage::CACHE_INDEX).await {",
              "if let Some(raw) = storage::get(storage::CACHE_INDEX).await {")
open(p, "w").write(s)
print("garage.rs done")

# ── community.rs: owned list before filter ────────────────────────────────────
p = "src/screens/community.rs"
s = open(p).read()
s = s.replace("""    let list = clubs();
    let joined: Vec<Club> = list.as_ref().map(|v| v.iter().filter(|c| c.joined).cloned().collect()).unwrap_or_default();
    let discover: Vec<Club> = list.as_ref().map(|v| v.iter().filter(|c| !c.joined).cloned().collect()).unwrap_or_default();""",
"""    let list: Vec<Club> = clubs.read().clone().unwrap_or_default();
    let joined: Vec<Club> = list.iter().filter(|c| c.joined).cloned().collect();
    let discover: Vec<Club> = list.iter().filter(|c| !c.joined).cloned().collect();""")
open(p, "w").write(s)
print("community.rs done")

# ── safety.rs: owned alert list ───────────────────────────────────────────────
p = "src/screens/safety.rs"
s = open(p).read()
s = s.replace("for a in alerts().iter() {", "for a in alerts.read().clone().iter() {")
open(p, "w").write(s)
print("safety.rs done")

# ── ride_detail.rs: owned ride + copy closure ─────────────────────────────────
p = "src/screens/ride_detail.rs"
s = open(p).read()
s = s.replace("let ride_v = ride();", "let ride_v: Option<Ride> = ride.read().clone();")
s = s.replace("""                        // invite code (members see it to share)
                        if is_member || r.is_public {
                            Card { class: "p-4 flex items-center gap-3",""",
"""                        // invite code (members see it to share)
                        if is_member || r.is_public {
                            let ride_for_copy = r.clone();
                            Card { class: "p-4 flex items-center gap-3",""")
s = s.replace("""                                    onclick: move |_| {
                                        spawn(async move {
                                            let _ = dioxus::document::eval(
                                                &format!("navigator.clipboard.writeText('{}'); dioxus.send(true);", r.invite_code),
                                            ).recv::<bool>().await;
                                        });
                                        save_offline(r.clone());
                                    },""",
"""                                    onclick: move |_| {
                                        let code = ride_for_copy.invite_code.clone();
                                        let pack = ride_for_copy.clone();
                                        spawn(async move {
                                            let _ = dioxus::document::eval(
                                                &format!("navigator.clipboard.writeText('{}'); dioxus.send(true);", code),
                                            ).recv::<bool>().await;
                                        });
                                        save_offline(pack);
                                    },""")
open(p, "w").write(s)
print("ride_detail.rs done")

# ── map.rs: pointer coords are Point2D ────────────────────────────────────────
p = "src/components/map.rs"
s = open(p).read()
s = s.replace("""                onpointerdown: move |e| {
                    let (x, y) = e.client_coordinates();
                    drag.set(Some((x, y, tx, ty)));
                    moved_px.set(0.0);
                },
                onpointermove: move |e| {
                    if let Some((sx, sy, px, py)) = drag() {
                        let (x, y) = e.client_coordinates();""",
"""                onpointerdown: move |e| {
                    let pt = e.client_coordinates();
                    drag.set(Some((pt.x, pt.y, tx, ty)));
                    moved_px.set(0.0);
                },
                onpointermove: move |e| {
                    if let Some((sx, sy, px, py)) = drag() {
                        let pt = e.client_coordinates();
                        let (x, y) = (pt.x, pt.y);""")
s = s.replace("""                    if pick && was_click {
                        if let Some(f) = &on_pick {
                            let (x, y) = e.element_coordinates();
                            f.call(unproject_at(x, y));
                        }
                    }""",
"""                    if pick && was_click {
                        if let Some(f) = &on_pick {
                            let pt = e.element_coordinates();
                            f.call(unproject_at(pt.x, pt.y));
                        }
                    }""")
open(p, "w").write(s)
print("map.rs done")

print("ALL PASS-3 PATCHES DONE")
