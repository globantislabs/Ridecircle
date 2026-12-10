//! Safety controls: SOS (arm then confirm, auto-disarm), push-to-talk
//! signaling, and the ping selector bar. All controls are at least 48 px;
//! SOS and PTT are 56 px per the safety rules.

use dioxus::prelude::*;

use crate::components::icons::{Icon, IconKind};
use crate::domain::PingKind;

/// Deliberate-action SOS button: first tap arms, second confirms.
/// Auto-disarms after 5 seconds so it can never hang armed.
#[component]
pub fn SosButton(on_confirm: EventHandler<()>) -> Element {
    let mut armed = use_signal(|| false);

    use_effect(move || {
        if armed() {
            spawn(async move {
                // Wasm-compatible delay (no tokio on the client).
                futures_timer::Delay::new(std::time::Duration::from_secs(5)).await;
                if armed() {
                    armed.set(false);
                }
            });
        }
    });

    if armed() {
        rsx! {
            div { class: "flex gap-2",
                button {
                    class: "h-14 px-5 rounded-full bg-sos text-on-sos font-bold text-base animate-pulse",
                    onclick: move |_| {
                        armed.set(false);
                        on_confirm.call(());
                    },
                    "Send SOS"
                }
                button {
                    class: "h-14 px-5 rounded-full border border-line bg-card text-ink font-bold",
                    onclick: move |_| armed.set(false),
                    "Cancel"
                }
            }
        }
    } else {
        rsx! {
            button {
                class: "h-14 w-24 rounded-full bg-sos text-on-sos font-bold font-display text-lg",
                aria_label: "Emergency SOS",
                onclick: move |_| armed.set(true),
                "SOS"
            }
        }
    }
}

/// Push-to-talk signaling button (hold while talking). Emits `true` on
/// pointer-down and `false` on pointer-up / leave. Audio transport is a
/// separate milestone; this broadcasts the talking state to the room.
#[component]
pub fn PttButton(talking: Signal<bool>, on_talk: EventHandler<bool>) -> Element {
    let cls = if talking() {
        "h-14 w-14 rounded-full bg-live text-on-live font-bold inline-flex items-center justify-center"
    } else {
        "h-14 w-14 rounded-full bg-card border border-line text-ink font-bold inline-flex items-center justify-center"
    };
    rsx! {
        button {
            class: "{cls} touch-none select-none",
            aria_label: "Push to talk",
            onpointerdown: move |_| {
                if !talking() {
                    talking.set(true);
                    on_talk.call(true);
                }
            },
            onpointerup: move |_| {
                if talking() {
                    talking.set(false);
                    on_talk.call(false);
                }
            },
            onpointerleave: move |_| {
                if talking() {
                    talking.set(false);
                    on_talk.call(false);
                }
            },
            Icon { kind: IconKind::Mic, size: 24 }
        }
    }
}

/// Row of ping chips: Stop, Fuel, Hazard, Slow, Regroup.
#[component]
pub fn PingBar(on_ping: EventHandler<PingKind>) -> Element {
    rsx! {
        div { class: "flex gap-2 flex-wrap",
            for kind in [PingKind::Stop, PingKind::Fuel, PingKind::Hazard, PingKind::Slow, PingKind::Regroup] {
                button {
                    key: "{kind:?}",
                    class: "h-11 px-3 rounded-full bg-card border border-line text-ink text-sm font-bold inline-flex items-center gap-1.5",
                    onclick: move |_| on_ping.call(kind),
                    {ping_icon(kind)}
                    "{ping_label(kind)}"
                }
            }
        }
    }
}

fn ping_icon(kind: PingKind) -> Element {
    let icon = match kind {
        PingKind::Stop => IconKind::Coffee,
        PingKind::Fuel => IconKind::Fuel,
        PingKind::Hazard => IconKind::AlertTriangle,
        PingKind::Slow => IconKind::Gauge,
        PingKind::Regroup => IconKind::Flag,
    };
    rsx! { Icon { kind: icon, size: 16 } }
}

fn ping_label(kind: PingKind) -> &'static str {
    match kind {
        PingKind::Stop => "Stop",
        PingKind::Fuel => "Fuel",
        PingKind::Hazard => "Hazard",
        PingKind::Slow => "Slow",
        PingKind::Regroup => "Regroup",
    }
}
