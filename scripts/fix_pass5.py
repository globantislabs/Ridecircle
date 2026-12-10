#!/usr/bin/env python3
"""Batch fix pass 5: icon viewBox, screens import, owned loop iterations."""
import re

def patch(path, pairs):
    s = open(path).read()
    for old, new in pairs:
        if old not in s:
            print(f"MISS {path}: {old[:70]!r}")
        s = s.replace(old, new)
    open(path, "w").write(s)
    print("patched", path)

# 1. icons.rs viewBox
patch("src/components/icons.rs", [('viewBox: "0 0 24 24",', 'view_box: "0 0 24 24",')])

# 2. rides.rs imp: import NewRide
patch("src/api/rides.rs", [
    ("use crate::api::{db, ferr};\n    use crate::domain::{Ride, RideRole, RideStatus, User, Waypoint};",
     "use super::NewRide;\n    use crate::api::{db, ferr};\n    use crate::domain::{Ride, RideRole, RideStatus, User, Waypoint};"),
])

# 3. main.rs: import screens
patch("src/main.rs", [
    ("use components::ui::{Avatar, IconBtn, ThemeToggle};\nuse screens::login::LoginView;",
     "use components::ui::{Avatar, IconBtn, ThemeToggle};\nuse screens::*;"),
    ("use screens::login::LoginView;\n", ""),  # LoginView now via glob (name clash ok: login::LoginView re-exported? screens::login is private mod; glob exports only pub use items — LoginView not re-exported!)
])

# keep explicit import for LoginView (not in screens pub use)
p = "src/main.rs"
s = open(p).read()
if "use screens::login::LoginView;" not in s:
    s = s.replace("use screens::*;", "use screens::login::LoginView;\nuse screens::*;")
    open(p, "w").write(s)

# 4. map.rs: render_waypoint index param + key fix
p = "src/components/map.rs"
s = open(p).read()
s = s.replace(
    "{render_waypoint(&proj, w, i == 0, i == waypoints.len() - 1, &uid)}",
    "{render_waypoint(&proj, w, i == 0, i == waypoints.len() - 1, i)}")
s = s.replace(
    "fn render_waypoint(proj: &Memo<Projector>, w: &Waypoint, first: bool, last: bool, uid: &str) -> Element {",
    "fn render_waypoint(proj: &Memo<Projector>, w: &Waypoint, first: bool, last: bool, idx: usize) -> Element {")
s = s.replace('g { key: "wp-{uid}-{i}",', 'g { key: "wp-{idx}",')
open(p, "w").write(s)
print("map.rs pass5")

# 5. owned loop iterations in admin / formation / garage / live_map
patch("src/screens/admin.rs", [
    ("for a in sos().iter() {", "for a in sos.read().clone() {"),
    ("for m in monitors().iter() {", "for m in monitors.read().clone() {"),
    ("for u in users().iter() {", "for u in users.read().clone() {"),
])
patch("src/screens/formation.rs", [
    ("for (i, m) in members().iter().enumerate() {", "for (i, m) in members.read().clone().into_iter().enumerate() {"),
])
patch("src/screens/garage.rs", [
    ("for r in cached().iter() {", "for r in cached.read().clone() {"),
    ("for entry in log().iter() {", "for entry in log.read().clone() {"),
])

print("PASS 5 COMPLETE")
