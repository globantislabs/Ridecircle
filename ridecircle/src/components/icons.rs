//! Inline SVG icon set (stroke style, 24x24 grid, currentColor).
//! Icon-only controls must pass an `aria_label` at the call site.

use dioxus::prelude::*;

// The icon set is a complete library; not every glyph is used by a screen yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum IconKind {
    Home,
    Map,
    Users,
    Bike,
    Plus,
    ChevronLeft,
    ChevronRight,
    AlertTriangle,
    Fuel,
    Coffee,
    Shield,
    Send,
    Copy,
    MapPin,
    Sun,
    Moon,
    Monitor,
    Gauge,
    Clock,
    Check,
    X,
    Mic,
    Route,
    Download,
    User,
    LogOut,
    Settings,
    Search,
    WifiOff,
    Refresh,
    FileText,
    Package,
    Flag,
    Info,
    Trash,
}

#[component]
pub fn Icon(kind: IconKind, #[props(default = 24)] size: u32, class: Option<String>) -> Element {
    let stroke = "currentColor";
    let common = "inline-block shrink-0";
    rsx! {
        svg {
            width: "{size}",
            height: "{size}",
            "viewBox": "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            "stroke-width": "2",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            class: match class {
                Some(c) => format!("{common} {c}"),
                None => common.to_string(),
            },
            "aria-hidden": "true",
            {icon_paths(kind)}
        }
    }
}

fn icon_paths(kind: IconKind) -> Element {
    match kind {
        IconKind::Home => rsx! {
            path { d: "M3 10.5 12 3l9 7.5" }
            path { d: "M5 9.5V21h14V9.5" }
            path { d: "M10 21v-6h4v6" }
        },
        IconKind::Map => rsx! {
            path { d: "M9 4 3 6v14l6-2 6 2 6-2V4l-6 2-6-2Z" }
            path { d: "M9 4v14" }
            path { d: "M15 6v14" }
        },
        IconKind::Users => rsx! {
            circle { cx: "9", cy: "8", r: "3.5" }
            path { d: "M3 20c0-3.3 2.7-5.5 6-5.5s6 2.2 6 5.5" }
            path { d: "M16 4.6a3.5 3.5 0 0 1 0 6.8" }
            path { d: "M17.5 14.7c2.1.7 3.5 2.3 3.5 5.3" }
        },
        IconKind::Bike => rsx! {
            circle { cx: "5.5", cy: "17.5", r: "3.5" }
            circle { cx: "18.5", cy: "17.5", r: "3.5" }
            path { d: "M12 17.5 8.5 9H5.5" }
            path { d: "M12 17.5 15 9h4" }
            path { d: "m15 9-2-4h3" }
        },
        IconKind::Plus => rsx! {
            path { d: "M12 5v14" }
            path { d: "M5 12h14" }
        },
        IconKind::ChevronLeft => rsx! {
            path { d: "m15 5-7 7 7 7" }
        },
        IconKind::ChevronRight => rsx! {
            path { d: "m9 5 7 7-7 7" }
        },
        IconKind::AlertTriangle => rsx! {
            path { d: "M12 4 2.5 20h19L12 4Z" }
            path { d: "M12 10v4" }
            path { d: "M12 17.2h.01" }
        },
        IconKind::Fuel => rsx! {
            path { d: "M4 21V6a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v15" }
            path { d: "M2.5 21h13" }
            path { d: "M5.5 9h7" }
            path { d: "M14 11h3a2 2 0 0 1 2 2v5a1.5 1.5 0 0 0 3 0V9l-3-3" }
        },
        IconKind::Coffee => rsx! {
            path { d: "M4 9h12v6a5 5 0 0 1-5 5h-2a5 5 0 0 1-5-5V9Z" }
            path { d: "M16 10h2a3 3 0 0 1 0 6h-2" }
            path { d: "M8 5V3" }
            path { d: "M12 5V3" }
        },
        IconKind::Shield => rsx! {
            path { d: "M12 3 5 6v5c0 5 3 8.3 7 10 4-1.7 7-5 7-10V6l-7-3Z" }
        },
        IconKind::Send => rsx! {
            path { d: "M21 3 10.5 13.5" }
            path { d: "M21 3 14 21l-3.5-7.5L3 10l18-7Z" }
        },
        IconKind::Copy => rsx! {
            rect { x: "9", y: "9", width: "12", height: "12", rx: "2" }
            path { d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" }
        },
        IconKind::MapPin => rsx! {
            path { d: "M12 21s-7-6-7-11a7 7 0 0 1 14 0c0 5-7 11-7 11Z" }
            circle { cx: "12", cy: "10", r: "2.5" }
        },
        IconKind::Sun => rsx! {
            circle { cx: "12", cy: "12", r: "4" }
            path { d: "M12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" }
        },
        IconKind::Moon => rsx! {
            path { d: "M20 13.5A8 8 0 1 1 10.5 4a6.5 6.5 0 0 0 9.5 9.5Z" }
        },
        IconKind::Monitor => rsx! {
            rect { x: "3", y: "4", width: "18", height: "12", rx: "2" }
            path { d: "M8 20h8" }
            path { d: "M12 16v4" }
        },
        IconKind::Gauge => rsx! {
            path { d: "M4 14a8 8 0 1 1 16 0" }
            path { d: "m12 14 4-4" }
            path { d: "M2.5 18h19" }
        },
        IconKind::Clock => rsx! {
            circle { cx: "12", cy: "12", r: "8.5" }
            path { d: "M12 7v5l3 2" }
        },
        IconKind::Check => rsx! {
            path { d: "m4.5 12.5 5 5 10-11" }
        },
        IconKind::X => rsx! {
            path { d: "m6 6 12 12" }
            path { d: "m18 6-12 12" }
        },
        IconKind::Mic => rsx! {
            rect { x: "9", y: "3", width: "6", height: "11", rx: "3" }
            path { d: "M5.5 11.5a6.5 6.5 0 0 0 13 0" }
            path { d: "M12 18v3" }
        },
        IconKind::Route => rsx! {
            circle { cx: "6", cy: "19", r: "2.5" }
            circle { cx: "18", cy: "5", r: "2.5" }
            path { d: "M15.5 5H11a3.5 3.5 0 0 0 0 7h2a3.5 3.5 0 0 1 0 7H8.5" }
        },
        IconKind::Download => rsx! {
            path { d: "M12 4v11" }
            path { d: "m7 11 5 4 5-4" }
            path { d: "M4 19h16" }
        },
        IconKind::User => rsx! {
            circle { cx: "12", cy: "8", r: "4" }
            path { d: "M5 20c0-3.5 3-6 7-6s7 2.5 7 6" }
        },
        IconKind::LogOut => rsx! {
            path { d: "M9 4H5v16h4" }
            path { d: "M13 12h9" }
            path { d: "m18 8 4 4-4 4" }
        },
        IconKind::Settings => rsx! {
            circle { cx: "12", cy: "12", r: "3" }
            path { d: "M12 2.8v3M12 18.2v3M2.8 12h3M18.2 12h3M5.2 5.2l2.1 2.1M16.7 16.7l2.1 2.1M5.2 18.8l2.1-2.1M16.7 7.3l2.1-2.1" }
        },
        IconKind::Search => rsx! {
            circle { cx: "11", cy: "11", r: "6.5" }
            path { d: "m16 16 5 5" }
        },
        IconKind::WifiOff => rsx! {
            path { d: "m3 3 18 18" }
            path { d: "M9.5 9.5A10.5 10.5 0 0 0 5 12.5" }
            path { d: "M14 7.5a14 14 0 0 1 5.5 3" }
            path { d: "M6.7 16.2a7.5 7.5 0 0 1 3.3-2" }
            path { d: "M16 15.5c-1-1-2.3-1.6-3.5-1.9" }
            path { d: "M12 19.5h.01" }
        },
        IconKind::Refresh => rsx! {
            path { d: "M20 11a8 8 0 1 0-2.3 5.6" }
            path { d: "M20 4v7h-7" }
        },
        IconKind::FileText => rsx! {
            path { d: "M6 3h8l4 4v14H6V3Z" }
            path { d: "M14 3v4h4" }
            path { d: "M9 12h6M9 16h6" }
        },
        IconKind::Package => rsx! {
            path { d: "m12 3 8 4.5v9L12 21l-8-4.5v-9L12 3Z" }
            path { d: "m4 7.5 8 4.5 8-4.5" }
            path { d: "M12 12v9" }
        },
        IconKind::Flag => rsx! {
            path { d: "M6 21V4" }
            path { d: "M6 4h12l-3 4.5L18 13H6" }
        },
        IconKind::Info => rsx! {
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "M12 11v5" }
            path { d: "M12 8h.01" }
        },
        IconKind::Trash => rsx! {
            path { d: "M4 7h16" }
            path { d: "M9 7V4h6v3" }
            path { d: "M6.5 7 8 21h8l1.5-14" }
        },
    }
}
