#!/usr/bin/env python3
"""Batch fix pass 4: token captures, TypedWebsocket, use_id, svg attrs."""
import re

def patch(path, pairs, must=True):
    s = open(path).read()
    for old, new in pairs:
        if old not in s:
            print(f"MISS {path}: {old[:70]!r}")
        s = s.replace(old, new)
    open(path, "w").write(s)
    print("patched", path)

# ── api/live.rs: TypedWebsocket param ─────────────────────────────────────────
patch("src/api/live.rs", [
    ("mut socket: dioxus::fullstack::Websocket<WsOut, WsIn, dioxus::fullstack::JsonEncoding>,",
     "mut socket: dioxus::fullstack::TypedWebsocket<WsIn, WsOut, dioxus::fullstack::JsonEncoding>,"),
])

# ── map.rs: atomic uid, Memo signature, svg attr names ────────────────────────
p = "src/components/map.rs"
s = open(p).read()
s = s.replace(
    "const VB_W: f64 = 1000.0; // internal viewBox width (scaled to px by use_measured_size)\nconst VB_H: f64 = 750.0;",
    "const VB_W: f64 = 1000.0; // internal viewBox width (scaled to px by use_measured_size)\nconst VB_H: f64 = 750.0;\n\n/// Unique per-map instance id for SVG defs (use_id is not available on all\n/// renderers in 0.7, so use a process-wide counter).\nstatic MAP_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);\nfn next_map_id() -> u32 {\n    std::sync::atomic::AtomicU32::fetch_add(&MAP_SEQ, 1, std::sync::atomic::Ordering::Relaxed)\n}")
s = s.replace("let uid = use_id();", "let uid = next_map_id();")
s = s.replace("fn render_waypoint(proj: &Signal<Projector>,", "fn render_waypoint(proj: &Memo<Projector>,")
s = s.replace("fn render_stop(proj: &Signal<Projector>,", "fn render_stop(proj: &Memo<Projector>,")
s = s.replace("fn render_rider(proj: &Signal<Projector>,", "fn render_rider(proj: &Memo<Projector>,")
s = s.replace("fn render_me(proj: &Signal<Projector>,", "fn render_me(proj: &Memo<Projector>,")
s = s.replace('preserveAspectRatio: "none",', 'preserve_aspect_ratio: "none",')
# helper call sites: &Memo passed by &proj — proj is Memo already
open(p, "w").write(s)
print("map.rs pass4")

# ── HashMap label lookups: .cloned() → .map(to_string) ───────────────────────
for p in ["src/screens/home.rs", "src/screens/admin.rs", "src/screens/garage.rs"]:
    s = open(p).read()
    s = s.replace("labels.get(&r.id).cloned().unwrap_or_default()", "labels.get(&r.id).map(|s| s.to_string()).unwrap_or_default()")
    s = s.replace("when_labels.get(&m.ride.id).cloned().unwrap_or_default()", "when_labels.get(&m.ride.id).map(|s| s.to_string()).unwrap_or_default()")
    s = s.replace("maint_labels.get(&entry.id).cloned().unwrap_or_default()", "maint_labels.get(&entry.id).map(|s| s.to_string()).unwrap_or_default()")
    open(p, "w").write(s)
    print(p, "label lookups")

# ── home.rs: drop captured token ──────────────────────────────────────────────
patch("src/screens/home.rs", [
    ("""#[component]
pub fn Home() -> Element {
    let token = session::token();
    let mut mine""",
     """#[component]
pub fn Home() -> Element {
    let mut mine"""),
    ("""    use_effect(move || {
        let token = token.clone();
        spawn(async move {
            now.set(time::device_now().await);
            hour.set(time::local_hour().await);
            if let Ok(v) = rides::list_my_rides(token.clone()).await {""",
     """    use_effect(move || {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);
            hour.set(time::local_hour().await);
            if let Ok(v) = rides::list_my_rides(token.clone()).await {"""),
])

# ── live_map.rs ───────────────────────────────────────────────────────────────
p = "src/screens/live_map.rs"
s = open(p).read()
s = s.replace("""#[component]
pub fn LiveMap() -> Element {
    let token = session::token();

    // ride selection""",
"""#[component]
pub fn LiveMap() -> Element {
    // ride selection""")
s = s.replace("""    use_effect(move || {
        spawn(async move {
            now.set(time::device_now().await);
            if let Ok(v) = rides::list_my_rides(token.clone()).await {""",
"""    use_effect(move || {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);
            if let Ok(v) = rides::list_my_rides(token.clone()).await {""")
s = s.replace("""    use_effect(move || {
        let id = selected();
        let token = token.clone();
        spawn(async move {
            if let Some(id) = id {
                if let Ok(r) = rides::get_ride(id, token).await {""",
"""    use_effect(move || {
        let id = selected();
        spawn(async move {
            if let Some(id) = id {
                if let Ok(r) = rides::get_ride(id, session::token()).await {""")
s = s.replace("""    let socket = use_websocket(move || {
        let id = room_id;
        let token = token.clone();
        async move {
            match id {
                Some(id) => live::ride_ws(id, token, WebSocketOptions::new()).await,
                None => Err(ServerFnError::new("no ride selected")),
            }
        }
    });""",
"""    let socket = use_websocket(move || {
        let id = room_id;
        async move {
            match id {
                Some(id) => live::ride_ws(id, session::token(), WebSocketOptions::new()).await,
                None => Err(ServerFnError::new("no ride selected")),
            }
        }
    });""")
s = s.replace("""        spawn(async move {
            let (watch, mut eval) = geoloc::watch();
            let mut gps_note = gps_note;
            let mut me = me;
            let socket = socket;""",
"""        spawn(async move {
            let (watch, mut eval) = geoloc::watch();
            let mut gps_note = gps_note;
            let mut me = me;""")
s = s.replace("""    // load the selected ride's info""",
"""    // load the selected ride's info""")
# owned reads for match/if-let that feed rsx + handlers
s = s.replace("match my_rides() {", "match my_rides.read().clone() {")
s = s.replace("let ride_v = ride();", "let ride_v: Option<Ride> = ride.read().clone();")
s = s.replace("if let Some(a) = announcement() {", "if let Some(a) = announcement.read().clone() {")
open(p, "w").write(s)
print("live_map.rs pass4")

# ── chat.rs ───────────────────────────────────────────────────────────────────
patch("src/screens/chat.rs", [
    ("""#[component]
pub fn Chat(id: i64) -> Element {
    let token = session::token();

    let mut msgs""",
     """#[component]
pub fn Chat(id: i64) -> Element {
    let mut msgs"""),
    ("""    use_effect(move || {
        let token = token.clone();
        spawn(async move {
            now.set(time::device_now().await);
            match content::chat_history(id, token.clone()).await {
                Ok(m) => msgs.set(m),
                Err(e) => error.set(Some(e.to_string())),
            }
            if let Ok(r) = crate::api::rides::get_ride(id, token.clone()).await {
                ride.set(Some(r));
            }
            if let Ok(members) = crate::api::rides::members(id, token).await {
                my_role.set(members.iter().find(|m| m.user_id == my_id).map(|m| m.role));
            }
        });
    });""",
     """    use_effect(move || {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);
            match content::chat_history(id, token.clone()).await {
                Ok(m) => msgs.set(m),
                Err(e) => error.set(Some(e.to_string())),
            }
            if let Ok(r) = crate::api::rides::get_ride(id, token.clone()).await {
                ride.set(Some(r));
            }
            if let Ok(members) = crate::api::rides::members(id, token).await {
                my_role.set(members.iter().find(|m| m.user_id == my_id).map(|m| m.role));
            }
        });
    });"""),
    ("""    let socket = use_websocket(move || {
        let token = token.clone();
        async move {
            crate::api::live::ride_ws(id, token, WebSocketOptions::new()).await
        }
    });""",
     """    let socket = use_websocket(move || {
        async move {
            crate::api::live::ride_ws(id, session::token(), WebSocketOptions::new()).await
        }
    });"""),
])

# ── safety.rs: load without token param ───────────────────────────────────────
patch("src/screens/safety.rs", [
    ("""#[component]
pub fn Safety(id: i64) -> Element {
    let token = session::token();
    let mut alerts""",
     """#[component]
pub fn Safety(id: i64) -> Element {
    let mut alerts"""),
    ("""    let load = move |id: i64, token: String| {
        spawn(async move {
            now.set(time::device_now().await);
            match content::list_sos(id, token.clone()).await {
                Ok(a) => alerts.set(a),
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };

    use_effect(move || {
        load(id, token.clone());
    });""",
     """    let load = move |id: i64| {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);
            match content::list_sos(id, token).await {
                Ok(a) => alerts.set(a),
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };

    use_effect(move || {
        load(id);
    });"""),
    ("Ok(_) => {\n                    note.set(String::new());\n                    raising.set(false);\n                    load(id, session::token());\n                }",
     "Ok(_) => {\n                    note.set(String::new());\n                    raising.set(false);\n                    load(id);\n                }"),
    ("Ok(_) => load(id, session::token()),", "Ok(_) => load(id),"),
    ("""            tokio::time::sleep(std::time::Duration::from_secs(8)).await;
            let _ = content::list_sos(id, session::token()).await.map(|a| alerts.set(a));""",
     """            time::delay(8).await;
            let _ = content::list_sos(id, session::token()).await.map(|a| alerts.set(a));"""),
])

# ── formation.rs: load without token param ────────────────────────────────────
patch("src/screens/formation.rs", [
    ("""#[component]
pub fn Formation(id: i64) -> Element {
    let token = session::token();
    let mut members""",
     """#[component]
pub fn Formation(id: i64) -> Element {
    let mut members"""),
    ("""    let load = move |id: i64, token: String| {
        spawn(async move {
            match rides::members(id, token.clone()).await {""",
     """    let load = move |id: i64| {
        spawn(async move {
            let token = session::token();
            match rides::members(id, token.clone()).await {"""),
    ("""    use_effect(move || {
        load(id, token.clone());
    });""",
     """    use_effect(move || {
        load(id);
    });"""),
    ("Ok(_) => load(id, session::token()),", "Ok(_) => load(id),"),
])

# ── ride_detail.rs ────────────────────────────────────────────────────────────
patch("src/screens/ride_detail.rs", [
    ("""#[component]
pub fn RideDetail(id: i64) -> Element {
    let token = session::token();
    let mut ride""",
     """#[component]
pub fn RideDetail(id: i64) -> Element {
    let mut ride"""),
    ("""    let load = move |id: i64, token: String| {
        spawn(async move {
            now.set(time::device_now().await);
            match rides::get_ride(id, token.clone()).await {
                Ok(r) => {
                    ride.set(Some(r));
                    if let Ok(m) = rides::members(id, token).await {
                        members.set(m);
                    }
                }
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };

    use_effect(move || {
        load(id, token.clone());
    });""",
     """    let load = move |id: i64| {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);
            match rides::get_ride(id, token.clone()).await {
                Ok(r) => {
                    ride.set(Some(r));
                    if let Ok(m) = rides::members(id, token).await {
                        members.set(m);
                    }
                }
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };

    use_effect(move || {
        load(id);
    });"""),
    ("""            match ride() {
                Some(r) => match rides::join_ride(session::token(), r.invite_code.clone()).await {
                    Ok(_) => load(id, session::token()),
                    Err(e) => error.set(Some(e.to_string())),
                },
                None => {}
            }""",
     """            match ride.read().clone() {
                Some(r) => match rides::join_ride(session::token(), r.invite_code.clone()).await {
                    Ok(_) => load(id),
                    Err(e) => error.set(Some(e.to_string())),
                },
                None => {}
            }"""),
    ("Ok(_) => load(id, session::token()),", "Ok(_) => load(id),"),
])

# ── admin.rs ──────────────────────────────────────────────────────────────────
patch("src/screens/admin.rs", [
    ("""    let is_admin = me.as_ref().map(|s| s.user.is_admin).unwrap_or(false);
    let token = me.map(|s| s.token).unwrap_or_default();
""",
     """    let is_admin = me.as_ref().map(|s| s.user.is_admin).unwrap_or(false);
"""),
    ("""    use_effect(move || {
        if is_admin {
            load(token.clone());
        }
    });""",
     """    use_effect(move || {
        if is_admin {
            load();
        }
    });"""),
    ("""    let load = move |token: String| {
        spawn(async move {
            now.set(time::device_now().await);""",
     """    let load = move || {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);"""),
    ("Ok(_) => load(session::token()),", "Ok(_) => load(),"),
    ("onclick: move |_| load(session::token()),", "onclick: move |_| load(),"),
])

# ── community.rs: load via session::token inside ──────────────────────────────
patch("src/screens/community.rs", [
    ("""#[component]
pub fn Community() -> Element {
    let token = session::token();
    let mut clubs""",
     """#[component]
pub fn Community() -> Element {
    let mut clubs"""),
    ("""    let load = move |token: String| {
        spawn(async move {
            match community::list_clubs(token.clone()).await {
                Ok(c) => clubs.set(Some(c)),
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };

    use_effect(move || {
        load(token.clone());
    });""",
     """    let load = move || {
        spawn(async move {
            match community::list_clubs(session::token()).await {
                Ok(c) => clubs.set(Some(c)),
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };

    use_effect(move || {
        load();
    });"""),
    ("Ok(_) => load(session::token()),", "Ok(_) => load(),"),
])

# ── garage.rs: token-free load ────────────────────────────────────────────────
patch("src/screens/garage.rs", [
    ("""    let load = move |token: String| {
        spawn(async move {
            if let Ok(b) = community::get_bike(token.clone()).await {
                bike.set(b);
            }
            if let Ok(l) = community::list_maint(token.clone()).await {""",
     """    let load = move || {
        spawn(async move {
            let token = session::token();
            if let Ok(b) = community::get_bike(token.clone()).await {
                bike.set(b);
            }
            if let Ok(l) = community::list_maint(token.clone()).await {"""),
    ("""    use_effect(move || {
        let token = session::token();
        load(token);
    });""",
     """    use_effect(move || {
        load();
    });"""),
])

print("PASS 4 COMPLETE")
