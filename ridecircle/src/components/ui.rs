//! RideCircle design-system primitives. Tokens only — never raw hex here.
//! Controls: minimum 48 px height for gloved hands, 56 px for PTT/SOS.

use dioxus::prelude::*;

use crate::components::icons::{Icon, IconKind};

// ---------------------------------------------------------------- Button

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[allow(dead_code)] // full design-system variant set
pub enum BtnVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[allow(dead_code)] // full design-system variant set
pub enum BtnSize {
    /// 48 px — standard control height.
    #[default]
    Md,
    /// 56 px — SOS / PTT / primary safety actions.
    Lg,
}

#[component]
pub fn Button(
    text: String,
    onclick: EventHandler<()>,
    #[props(default)] variant: BtnVariant,
    #[props(default)] size: BtnSize,
    #[props(default = false)] full: bool,
    #[props(default = false)] disabled: bool,
    class: Option<String>,
) -> Element {
    let variant_cls = match variant {
        BtnVariant::Primary => "bg-crimson text-on-crimson active:opacity-80",
        BtnVariant::Secondary => "bg-card border border-line text-ink active:bg-surface-mid",
        BtnVariant::Ghost => "bg-transparent text-muted active:bg-surface-mid",
        BtnVariant::Danger => "bg-sos text-on-sos active:opacity-80",
    };
    let size_cls = match size {
        BtnSize::Md => "h-12 px-5 text-[15px]",
        BtnSize::Lg => "h-14 px-6 text-base",
    };
    let width_cls = if full { "w-full" } else { "" };
    let disabled_cls = if disabled { "opacity-40 pointer-events-none" } else { "" };
    let base = format!("{variant_cls} {size_cls} {width_cls} {disabled_cls} rounded-full font-bold transition-opacity duration-120 inline-flex items-center justify-center gap-2");
    rsx! {
        button {
            class: match class {
                Some(c) => format!("{base} {c}"),
                None => base,
            },
            disabled,
            onclick: move |_e| onclick.call(()),
            "{text}"
        }
    }
}

// ---------------------------------------------------------------- Card

#[component]
pub fn Card(children: Element, class: Option<String>) -> Element {
    let base = "bg-card border border-line rounded-lg p-4".to_string();
    rsx! {
        div {
            class: match class {
                Some(c) => format!("{base} {c}"),
                None => base,
            },
            {children}
        }
    }
}

// ---------------------------------------------------------------- Chip

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[allow(dead_code)] // full design-system variant set
pub enum ChipTone {
    #[default]
    Neutral,
    Live,
    Route,
    Danger,
    Success,
}

#[component]
pub fn Chip(label: String, #[props(default)] tone: ChipTone, icon: Option<IconKind>) -> Element {
    let tone_cls = match tone {
        ChipTone::Neutral => "bg-surface-mid text-muted",
        ChipTone::Live => "bg-live/10 text-live",
        ChipTone::Route => "bg-secondary-container text-on-secondary-container",
        ChipTone::Danger => "bg-error-container text-on-error-container",
        ChipTone::Success => "bg-success/10 text-success",
    };
    rsx! {
        span { class: "inline-flex items-center gap-1 h-7 px-3 rounded-full text-xs font-bold {tone_cls}",
            if let Some(k) = icon {
                Icon { kind: k, size: 14 }
            }
            "{label}"
        }
    }
}

// ---------------------------------------------------------------- Inputs

#[component]
pub fn TextInput(
    label: String,
    value: Signal<String>,
    placeholder: String,
    #[props(default)] password: bool,
    #[props(default)] mono: bool,
    hint: Option<String>,
) -> Element {
    let input_cls = if mono {
        "h-12 w-full rounded-md border border-line bg-card px-4 font-mono text-[15px] placeholder:text-muted/70 focus:outline-none focus:border-crimson"
    } else {
        "h-12 w-full rounded-md border border-line bg-card px-4 text-[15px] placeholder:text-muted/70 focus:outline-none focus:border-crimson"
    };
    rsx! {
        label { class: "flex flex-col gap-1.5",
            span { class: "text-xs font-bold text-muted uppercase tracking-wide", "{label}" }
            if password {
                input {
                    r#type: "password",
                    class: input_cls,
                    placeholder,
                    value: "{value()}",
                    autocomplete: "current-password",
                    oninput: move |e| value.set(e.value()),
                }
            } else {
                input {
                    r#type: "text",
                    class: input_cls,
                    placeholder,
                    value: "{value()}",
                    oninput: move |e| value.set(e.value()),
                }
            }
            if let Some(h) = hint {
                span { class: "text-xs text-muted", "{h}" }
            }
        }
    }
}

#[component]
pub fn TextArea(
    label: String,
    value: Signal<String>,
    placeholder: String,
    #[props(default = 3)] rows: u32,
) -> Element {
    rsx! {
        label { class: "flex flex-col gap-1.5",
            span { class: "text-xs font-bold text-muted uppercase tracking-wide", "{label}" }
            textarea {
                class: "w-full rounded-md border border-line bg-card p-3 text-[15px] placeholder:text-muted/70 focus:outline-none focus:border-crimson resize-none",
                placeholder,
                rows: "{rows}",
                value: "{value()}",
                oninput: move |e| value.set(e.value()),
            }
        }
    }
}

// ---------------------------------------------------------------- StatPill

/// Value + label pair. No middle-dot strings, numbers use tabular figures.
#[component]
pub fn StatPill(value: String, label: String) -> Element {
    rsx! {
        div { class: "flex flex-col gap-0.5 min-w-0",
            span { class: "font-display text-xl font-semibold text-ink tabular-nums leading-tight truncate", "{value}" }
            span { class: "text-xs text-muted", "{label}" }
        }
    }
}

// ---------------------------------------------------------------- Section

#[component]
pub fn SectionTitle(text: String, action: Option<Element>) -> Element {
    rsx! {
        div { class: "flex items-center justify-between mb-3",
            h2 { class: "font-display text-lg font-semibold text-ink", "{text}" }
            if let Some(a) = action {
                {a}
            }
        }
    }
}

// ---------------------------------------------------------------- States

#[component]
pub fn EmptyState(icon: IconKind, title: String, body: String) -> Element {
    rsx! {
        div { class: "flex flex-col items-center text-center gap-2 py-10 px-6",
            div { class: "h-14 w-14 rounded-full bg-surface-mid flex items-center justify-center text-muted",
                Icon { kind: icon, size: 26 }
            }
            h3 { class: "font-display text-base font-semibold text-ink", "{title}" }
            p { class: "text-sm text-muted max-w-[26ch]", "{body}" }
        }
    }
}

#[component]
pub fn ErrorBanner(msg: String) -> Element {
    rsx! {
        div { class: "rounded-md bg-error-container text-on-error-container px-4 py-3 text-sm font-bold flex items-center gap-2",
            Icon { kind: IconKind::AlertTriangle, size: 16 }
            span { "{msg}" }
        }
    }
}

#[component]
pub fn Spinner(label: Option<String>) -> Element {
    rsx! {
        div { class: "flex items-center justify-center gap-3 py-10 text-muted",
            div { class: "h-6 w-6 rounded-full border-2 border-line border-t-crimson animate-spin" }
            if let Some(l) = label {
                span { class: "text-sm", "{l}" }
            }
        }
    }
}

/// Initials avatar with a deterministic tone from the name.
#[component]
pub fn Avatar(name: String, #[props(default = 40)] size: u32) -> Element {
    let initials: String = name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let hues = ["bg-live/15 text-live", "bg-secondary-container text-on-secondary-container", "bg-tertiary/15 text-tertiary", "bg-surface-highest text-ink"];
    let idx = name.chars().map(|c| c as usize).sum::<usize>() % hues.len();
    rsx! {
        div {
            class: "{hues[idx]} rounded-full flex items-center justify-center font-display font-semibold",
            style: "width:{size}px;height:{size}px;font-size:{size/2}px",
            if initials.is_empty() { "?" } else { "{initials}" }
        }
    }
}
