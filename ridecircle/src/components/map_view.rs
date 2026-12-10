//! Offline-first map: a self-contained SVG vector renderer. No external tile
//! servers, so the map keeps working with zero signal — only GPS is needed.
//! The world is drawn as a graticule grid; routes, stops and riders render
//! on top with the fixed token colors (amber = route, teal = riders).

use dioxus::prelude::*;

use crate::components::icons::{Icon, IconKind};
use crate::domain::MapBounds;

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)] // tones are part of the map token set
pub enum MarkerTone {
    /// The current user (crimson ring, teal fill would clash with other riders).
    Me,
    /// Another rider (teal).
    Rider,
    /// A waypoint stop (amber).
    Stop,
    /// An SOS marker (danger red fill).
    Sos,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapMarker {
    pub id: i64,
    pub lat: f64,
    pub lng: f64,
    pub label: String,
    pub tone: MarkerTone,
}

#[derive(Clone, Debug, PartialEq, Default)]
#[allow(dead_code)] // used when routes carry polyline overlays
pub struct MapPath {
    /// Ordered polyline of the route (lat, lng).
    pub points: Vec<(f64, f64)>,
}

#[component]
pub fn MapView(
    markers: Vec<MapMarker>,
    #[props(default)] path: MapPath,
    #[props(default = 320)] height: u32,
    on_marker: Option<EventHandler<i64>>,
    empty_label: Option<String>,
) -> Element {
    let width: f64 = 400.0;
    let height_f: f64 = height as f64;

    // Collect every point so the view auto-fits the current scene.
    let mut all: Vec<(f64, f64)> = path.points.clone();
    for m in &markers {
        all.push((m.lat, m.lng));
    }

    let bounds = MapBounds::from_points(&all)
        .map(|b| b.padded(0.12))
        // Sensible default view (nothing to show): a small window around origin.
        .unwrap_or(MapBounds {
            min_lat: -0.01,
            max_lat: 0.01,
            min_lng: -0.01,
            max_lng: 0.01,
        });

    let proj = move |lat: f64, lng: f64| bounds.project(lat, lng, width, height_f);
    let path_d: Option<String> = if path.points.len() >= 2 {
        let d = path
            .points
            .iter()
            .map(|(lat, lng)| {
                let (x, y) = proj(*lat, *lng);
                format!("{x:.1},{y:.1}")
            })
            .collect::<Vec<_>>()
            .join(" L");
        Some(format!("M{d}"))
    } else {
        None
    };

    // Graticule: 4 vertical + 4 horizontal hairlines for a map-like feel.
    let grid_lines: Vec<String> = {
        let mut lines = Vec::new();
        for i in 1..5 {
            let x = width * i as f64 / 5.0;
            lines.push(format!("M{x:.0},0 V{height_f:.0}"));
            let y = height_f * i as f64 / 5.0;
            lines.push(format!("M0,{y:.0} H{width:.0}"));
        }
        lines
    };

    let empty = markers.is_empty();

    rsx! {
        div { class: "relative w-full overflow-hidden rounded-lg border border-line bg-surface-low",
            svg {
                "viewBox": "0 0 {width} {height_f}",
                width: "100%",
                height: "{height}",
                "role": "img",
                "aria-label": "Offline vector map",
                "preserveAspectRatio": "xMidYMid slice",
                rect { x: "0", y: "0", width: "{width}", height: "{height_f}", fill: "var(--surface-low)" }
                for line in grid_lines {
                    path { d: "{line}", stroke: "var(--line)", "stroke-width": "0.6", fill: "none", opacity: "0.55" }
                }
                if let Some(d) = path_d {
                    path { d: "{d}", stroke: "var(--route)", "stroke-width": "4", fill: "none",
                        "stroke-linecap": "round", "stroke-linejoin": "round", opacity: "0.9" }
                }
                for m in markers {
                    {marker_shape(&proj, m, on_marker)}
                }
            }
            if empty {
                div { class: "absolute inset-0 flex flex-col items-center justify-center gap-2 text-muted pointer-events-none",
                    Icon { kind: IconKind::Map, size: 28 }
                    span { class: "text-sm font-bold",
                        {empty_label.unwrap_or_else(|| "Nothing to show yet".to_string())}
                    }
                }
            }
            div { class: "absolute top-2 right-2 text-[10px] font-bold text-muted bg-card/90 border border-line rounded-full px-2 py-1",
                "OFFLINE MAP"
            }
        }
    }
}

fn marker_shape<F: Fn(f64, f64) -> (f64, f64)>(
    proj: &F,
    m: MapMarker,
    on_marker: Option<EventHandler<i64>>,
) -> Element {
    let (x, y) = proj(m.lat, m.lng);
    let (fill, stroke, r) = match m.tone {
        MarkerTone::Me => ("var(--crimson)", "var(--card)", 7.0),
        MarkerTone::Rider => ("var(--live)", "var(--card)", 6.0),
        MarkerTone::Stop => ("var(--route)", "var(--card)", 6.0),
        MarkerTone::Sos => ("var(--sos)", "var(--on-sos)", 7.0),
    };
    let label_y = (y + r + 12.0).min(399.0);
    rsx! {
        g { cursor: if on_marker.is_some() { "pointer" } else { "default" },
            onclick: move |_| if let Some(h) = on_marker { h.call(m.id) },
            // Hit area
            circle { cx: "{x:.1}", cy: "{y:.1}", r: "16", fill: "transparent" }
            if m.tone == MarkerTone::Sos {
                circle { cx: "{x:.1}", cy: "{y:.1}", r: "12", fill: "var(--sos)", opacity: "0.25" }
            }
            if m.tone == MarkerTone::Me {
                circle { cx: "{x:.1}", cy: "{y:.1}", r: "12", fill: "var(--crimson)", opacity: "0.2" }
            }
            circle { cx: "{x:.1}", cy: "{y:.1}", r: "{r}", fill: "{fill}", stroke: "{stroke}", "stroke-width": "2" }
            text {
                x: "{x:.1}",
                y: "{label_y:.1}",
                "text-anchor": "middle",
                "font-size": "10",
                "font-weight": "700",
                fill: "var(--ink)",
                "font-family": "var(--font-sans)",
                {m.label.clone()}
            }
        }
    }
}
