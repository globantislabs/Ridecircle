#!/usr/bin/env python3
"""Batch fix pass 6: closures-as-handlers, load-helper free fns, small syntax."""

def patch(path, pairs):
    s = open(path).read()
    for old, new in pairs:
        if old not in s:
            print(f"MISS {path}: {old[:70]!r}")
        s = s.replace(old, new)
    open(path, "w").write(s)
    print("patched", path)

# ── main.rs: router(App) ──────────────────────────────────────────────────────
patch("src/main.rs", [
    ("Ok(dioxus::server::router(app))", "Ok(dioxus::server::router(App))"),
])

# ── formation.rs: import Btn ──────────────────────────────────────────────────
patch("src/screens/formation.rs", [
    ("use crate::components::ui::{Avatar, Card, Chip, HeaderBar, StatusLine};",
     "use crate::components::ui::{Avatar, Btn, Card, Chip, HeaderBar, StatusLine};"),
])

# ── api/mod.rs: ferr param ────────────────────────────────────────────────────
patch("src/api/mod.rs", [
    ("pub(crate) fn ferr(msg: impl Into<String>) -> dioxus::CapturedError {\n    use dioxus::fullstack::ServerFnError;\n    dioxus::CapturedError::from(ServerFnError::new(msg))\n}",
     "pub(crate) fn ferr(msg: impl std::fmt::Display) -> dioxus::CapturedError {\n    use dioxus::fullstack::ServerFnError;\n    dioxus::CapturedError::from(ServerFnError::new(msg.to_string()))\n}"),
    ("pub(crate) fn fail<T>(msg: impl Into<String>) -> Result<T, dioxus::CapturedError> {",
     "pub(crate) fn fail<T>(msg: impl std::fmt::Display) -> Result<T, dioxus::CapturedError> {"),
    ("pub(crate) fn lift<T>(r: Result<T, String>) -> Result<T, dioxus::CapturedError> {\n    r.map_err(ferr)\n}",
     "pub(crate) fn lift<T>(r: Result<T, String>) -> Result<T, dioxus::CapturedError> {\n    r.map_err(|e| ferr(e))\n}"),
])

# ── icons.rs: .into() → .to_string() ──────────────────────────────────────────
p = "src/components/icons.rs"
s = open(p).read()
s = s.replace('"#.into(),', '"#.to_string(),')
s = s.replace('_ => r#"<circle cx="12" cy="12" r="8"/>"#.into(),', '_ => r#"<circle cx="12" cy="12" r="8"/>"#.to_string(),')
open(p, "w").write(s)
print("icons.rs")

# ── map.rs: zoom as free fn, svg attr, key, owned loops ───────────────────────
p = "src/components/map.rs"
s = open(p).read()
s = s.replace('patternUnits: "userSpaceOnUse",', 'pattern_units: "userSpaceOnUse",')
s = s.replace('g { key: "me",', 'g { key: "me-{x:.0}-{y:.0}",')
s = s.replace("""    let center = ((vw) / 2.0, (vh) / 2.0);

    let zoom_by = move |factor: f64| {
        let nz = (z * factor).clamp(1.0, 6.0);
        // keep the center point stable: t' = c - (c - t) * (nz / z)
        let nx = center.0 - (center.0 - tx) * (nz / z);
        let ny = center.1 - (center.1 - ty) * (nz / z);
        zoom.set(nz);
        pan.set((nx, ny));
    };
""", """    let center = ((vw) / 2.0, (vh) / 2.0);
""")
s = s.replace("""                onwheel: move |e| {
                    let dy = e.delta().strip_units().y;
                    zoom_by(if dy > 0.0 { 0.85 } else { 1.15 });
                },""",
"""                onwheel: move |e| {
                    let dy = e.delta().strip_units().y;
                    map_zoom(zoom, pan, if dy > 0.0 { 0.85 } else { 1.15 }, center);
                },""")
s = s.replace("""                MapBtn { icon: "plus", label: "Zoom in", onclick: move |_| zoom_by(1.25) }
                MapBtn { icon: "close", label: "Zoom out", onclick: move |_| zoom_by(0.8) }""",
"""                MapBtn { icon: "plus", label: "Zoom in", onclick: move |_| map_zoom(zoom, pan, 1.25, center) }
                MapBtn { icon: "close", label: "Zoom out", onclick: move |_| map_zoom(zoom, pan, 0.8, center) }""")
s = s.replace("""                // stops
                    for s in stops.iter() {""", """                // stops
                    for s in stops.iter() {""")
s = s.replace("for s in stops.iter() {", "for s in stops.iter() {")
s = s.replace("for r in riders.iter() {", "for r in riders.iter() {")
s = s.replace("for (i, w) in waypoints.iter().enumerate() {", "for (i, w) in waypoints.iter().enumerate() {")
# append free fn at end
s += """
/// Zoom around the viewport center (keeps the middle point stable).
fn map_zoom(zoom: Signal<f64>, pan: Signal<(f64, f64)>, factor: f64, center: (f64, f64)) {
    let z = zoom();
    let (tx, ty) = pan();
    let nz = (z * factor).clamp(1.0, 6.0);
    let nx = center.0 - (center.0 - tx) * (nz / z);
    let ny = center.1 - (center.1 - ty) * (nz / z);
    *zoom.write() = nz;
    *pan.write() = (nx, ny);
}
"""
open(p, "w").write(s)
print("map.rs pass6")

# ── home.rs: on_open closures return () ───────────────────────────────────────
p = "src/screens/home.rs"
s = open(p).read()
s = s.replace("on_open: move |_| navigator().push(crate::Route::RideDetail { id: r.id }),",
              "on_open: move |_| {\n                                navigator().push(crate::Route::RideDetail { id: r.id });\n                            },")
s = s.replace("for r in nearby.iter() {", "for r in nearby.clone() {")
s = s.replace("for r in upcoming.iter() {", "for r in upcoming.clone() {")
open(p, "w").write(s)
print("home.rs pass6")

# ── live_map.rs: picker loop owned ────────────────────────────────────────────
patch("src/screens/live_map.rs", [
    ("for r in list.iter() {", "for r in list.clone() {"),
])

# ── ride_detail.rs: hoist ride_for_copy ───────────────────────────────────────
patch("src/screens/ride_detail.rs", [
    ("""                        // invite code (members see it to share)
                        if is_member || r.is_public {
                            let ride_for_copy = r.clone();
                            Card { class: "p-4 flex items-center gap-3",""",
     """                        // invite code (members see it to share)
                        if is_member || r.is_public {
                            Card { class: "p-4 flex items-center gap-3","""),
    ("""                                    onclick: move |_| {
                                        let code = ride_for_copy.invite_code.clone();
                                        let pack = ride_for_copy.clone();""",
     """                                    onclick: move |_| {
                                        let Some(ride_for_copy) = ride_for_copy.as_ref() else { return };
                                        let code = ride_for_copy.invite_code.clone();
                                        let pack = ride_for_copy.clone();"""),
])
# insert hoist before the final rsx! (search for the render rsx)
p = "src/screens/ride_detail.rs"
s = open(p).read()
s = s.replace("""    let status_color = |s: &RideStatus| match s {""",
"""    let ride_for_copy: Option<Ride> = ride_v.clone();

    let status_color = |s: &RideStatus| match s {""")
open(p, "w").write(s)
print("ride_detail.rs pass6")

# ── admin.rs: load as free fn with signal args ────────────────────────────────
patch("src/screens/admin.rs", [
    ("""    let load = move || {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);""",
     """    fn load(
        stats: Signal<Option<PlatformStats>>,
        monitors: Signal<Vec<RideMonitor>>,
        sos: Signal<Vec<SosAlert>>,
        users: Signal<Vec<User>>,
        now: Signal<i64>,
        error: Signal<Option<String>>,
        when_labels: Signal<std::collections::HashMap<i64, String>>,
    ) {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);"""),
])
p = "src/screens/admin.rs"
s = open(p).read()
# close fn: the original closure ended with "});\n    };" — fn ends with "});\n    }"
s = s.replace("""            if let Ok(u) = admin::admin_users(token).await {
                users.set(u);
            }
        });
    }""",
"""            if let Ok(u) = admin::admin_users(token).await {
                users.set(u);
            }
        });
    }""")
# call sites: load() → load(stats, monitors, sos, users, now, error, when_labels)
s = s.replace("            load();\n        }\n    });",
              "            load(stats, monitors, sos, users, now, error, when_labels);\n        }\n    });")
s = s.replace("Ok(_) => load(),", "Ok(_) => load(stats, monitors, sos, users, now, error, when_labels),")
s = s.replace("onclick: move |_| load(),", "onclick: move |_| load(stats, monitors, sos, users, now, error, when_labels),")
# use_future loop refresh: replace inner loads
s = s.replace("""                if let Ok(s) = admin::admin_stats(session::token()).await {
                    stats.set(Some(s));
                }
                if let Ok(q) = admin::admin_sos(session::token()).await {
                    sos.set(q);
                }
                if let Ok(list) = admin::admin_rides(session::token()).await {
                    monitors.set(list);
                }
                now.set(time::device_now().await);""",
"""                if let Ok(s) = admin::admin_stats(session::token()).await {
                    stats.set(Some(s));
                }
                if let Ok(q) = admin::admin_sos(session::token()).await {
                    sos.set(q);
                }
                if let Ok(list) = admin::admin_rides(session::token()).await {
                    monitors.set(list);
                }
                now.set(time::device_now().await);""")
open(p, "w").write(s)
print("admin.rs pass6")

# ── safety.rs: load as free fn ────────────────────────────────────────────────
patch("src/screens/safety.rs", [
    ("""    let load = move |id: i64| {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);
            match content::list_sos(id, token).await {
                Ok(a) => alerts.set(a),
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };
""",
     """    fn load(id: i64, alerts: Signal<Vec<SosAlert>>, now: Signal<i64>, error: Signal<Option<String>>) {
        spawn(async move {
            let token = session::token();
            now.set(time::device_now().await);
            match content::list_sos(id, token).await {
                Ok(a) => alerts.set(a),
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    }
"""),
    ("use_effect(move || {\n        load(id);\n    });", "use_effect(move || {\n        load(id, alerts, now, error);\n    });"),
    ("Ok(_) => {\n                    note.set(String::new());\n                    raising.set(false);\n                    load(id);\n                }",
     "Ok(_) => {\n                    note.set(String::new());\n                    raising.set(false);\n                    load(id, alerts, now, error);\n                }"),
    ("Ok(_) => load(id),", "Ok(_) => load(id, alerts, now, error),"),
    ("onclick: move |_| load(id, session::token()),", "onclick: move |_| load(id, alerts, now, error),"),
])

# ── formation.rs: load as free fn ─────────────────────────────────────────────
patch("src/screens/formation.rs", [
    ("""    let load = move |id: i64| {
        spawn(async move {
            let token = session::token();
            match rides::members(id, token.clone()).await {
                Ok(m) => {
                    // remember my role for permission checks
                    let me_id = session::SESSION().map(|s| s.user.id).unwrap_or(0);
                    my_role.set(m.iter().find(|x| x.user_id == me_id).map(|x| x.role));
                    members.set(m);
                }
                Err(e) => error.set(Some(e.to_string())),
            }
            if let Ok(pings) = content::list_pings(id, token).await {
                let names: Vec<String> = pings
                    .iter()
                    .filter(|p| p.kind == PingKind::Regroup)
                    .map(|p| {
                        format!("{} · {:.3}, {:.3}", if p.note.is_empty() { p.kind.label() } else { &p.note }, p.lat, p.lng)
                    })
                    .collect();
                regroups.set(names);
            }
            dirty.set(false);
        });
    };
""",
     """    fn load(
        id: i64,
        members: Signal<Vec<RiderPos>>,
        my_role: Signal<Option<RideRole>>,
        regroups: Signal<Vec<String>>,
        error: Signal<Option<String>>,
        dirty: Signal<bool>,
    ) {
        spawn(async move {
            let token = session::token();
            match rides::members(id, token.clone()).await {
                Ok(m) => {
                    // remember my role for permission checks
                    let me_id = session::SESSION().map(|s| s.user.id).unwrap_or(0);
                    my_role.set(m.iter().find(|x| x.user_id == me_id).map(|x| x.role));
                    members.set(m);
                }
                Err(e) => error.set(Some(e.to_string())),
            }
            if let Ok(pings) = content::list_pings(id, token).await {
                let names: Vec<String> = pings
                    .iter()
                    .filter(|p| p.kind == PingKind::Regroup)
                    .map(|p| {
                        format!("{} · {:.3}, {:.3}", if p.note.is_empty() { p.kind.label() } else { &p.note }, p.lat, p.lng)
                    })
                    .collect();
                regroups.set(names);
            }
            dirty.set(false);
        });
    }
"""),
    ("""    use_effect(move || {
        load(id);
    });""",
     """    use_effect(move || {
        load(id, members, my_role, regroups, error, dirty);
    });"""),
    ("Ok(_) => load(id),", "Ok(_) => load(id, members, my_role, regroups, error, dirty),"),
])

# ── ride_detail.rs: load as free fn ───────────────────────────────────────────
patch("src/screens/ride_detail.rs", [
    ("""    let load = move |id: i64| {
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
    });""",
     """    fn load(id: i64, ride: Signal<Option<Ride>>, members: Signal<Vec<RiderPos>>, now: Signal<i64>, error: Signal<Option<String>>) {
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
    }

    use_effect(move || {
        load(id, ride, members, now, error);
    });"""),
    ("Ok(_) => load(id),", "Ok(_) => load(id, ride, members, now, error),"),
])

# ── garage.rs: load as free fn ────────────────────────────────────────────────
patch("src/screens/garage.rs", [
    ("""    let load = move || {
        spawn(async move {
            let token = session::token();""",
     """    fn load(
        bike: Signal<Bike>,
        name: Signal<String>,
        log: Signal<Vec<MaintEntry>>,
        maint_labels: Signal<std::collections::HashMap<i64, String>>,
        cached: Signal<Vec<Ride>>,
    ) {
        spawn(async move {
            let token = session::token();"""),
    ("""    use_effect(move || {
        load();
    });""",
     """    use_effect(move || {
        load(bike, name, log, maint_labels, cached);
    });"""),
])

# ── community.rs: load as free fn ─────────────────────────────────────────────
patch("src/screens/community.rs", [
    ("""    let load = move || {
        spawn(async move {
            match community::list_clubs(session::token()).await {
                Ok(c) => clubs.set(Some(c)),
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };
""",
     """    fn load(clubs: Signal<Option<Vec<Club>>>, error: Signal<Option<String>>) {
        spawn(async move {
            match community::list_clubs(session::token()).await {
                Ok(c) => clubs.set(Some(c)),
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    }
"""),
    ("use_effect(move || {\n        load();\n    });", "use_effect(move || {\n        load(clubs, error);\n    });"),
    ("Ok(_) => load(),", "Ok(_) => load(clubs, error),"),
])

print("PASS 6 COMPLETE")
