//! Theme mode (System / Light / Dark) provider and toggle.
//! The `dark` class on `<html>` drives all token switches; the choice is
//! persisted in localStorage and applied pre-paint by theme_boot.js.

use dioxus::prelude::*;

use crate::components::icons::{Icon, IconKind};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn next(self) -> Self {
        match self {
            ThemeMode::System => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::System,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "system" => Some(ThemeMode::System),
            "light" => Some(ThemeMode::Light),
            "dark" => Some(ThemeMode::Dark),
            _ => None,
        }
    }
}

/// Context handed to every screen that needs theme awareness.
#[derive(Clone, Copy)]
pub struct ThemeCtx {
    pub mode: Signal<ThemeMode>,
    /// What the OS currently prefers (kept in sync via matchMedia).
    pub system_prefers_dark: Signal<bool>,
}

impl ThemeCtx {
    /// The selected mode (not the effective palette).
    pub fn current(&self) -> ThemeMode {
        *self.mode.read()
    }

    /// Whether the effective palette is dark right now.
    #[allow(dead_code)] // exposed for future screens that need palette-aware art
    pub fn is_dark(&self) -> bool {
        match self.current() {
            ThemeMode::System => *self.system_prefers_dark.read(),
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        }
    }

    /// Cycle System -> Light -> Dark and persist the choice.
    pub fn cycle(&mut self) {
        let next = self.current().next();
        self.mode.set(next);
        document::eval(&format!("localStorage.setItem('rc-theme', '{}')", next.as_str()));
        let apply = if next.is_dark(*self.system_prefers_dark.read()) {
            "document.documentElement.classList.add('dark')"
        } else {
            "document.documentElement.classList.remove('dark')"
        };
        document::eval(apply);
    }
}

impl ThemeMode {
    fn is_dark(self, system_dark: bool) -> bool {
        match self {
            ThemeMode::System => system_dark,
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        }
    }
}

#[component]
pub fn ThemeProvider(children: Element) -> Element {
    let mut mode = use_signal(ThemeMode::default);
    let mut system_prefers_dark = use_signal(|| false);

    // Catch up with the choice applied by theme_boot.js, then keep the OS
    // preference in sync through a matchMedia listener bridged by eval.
    use_effect(move || {
        spawn(async move {
            if let Ok(v) = document::eval("localStorage.getItem('rc-theme')")
                .join::<Option<String>>()
                .await
            {
                if let Some(s) = v.as_deref().and_then(ThemeMode::parse) {
                    mode.set(s);
                }
            }

            let mut eval = document::eval(
                r#"const mq = window.matchMedia('(prefers-color-scheme: dark)');
                   dioxus.send(mq.matches);
                   mq.addEventListener('change', (e) => dioxus.send(e.matches));
                   'listener-ok'"#,
            );
            // Read OS theme changes until the page is torn down.
            while let Ok(prefers_dark) = eval.recv::<bool>().await {
                system_prefers_dark.set(prefers_dark);
            }
        });
    });

    // Apply the mode whenever it changes (persistence happens on toggle).
    use_effect(move || {
        let dark = mode().is_dark(system_prefers_dark());
        let js = if dark {
            "document.documentElement.classList.add('dark')"
        } else {
            "document.documentElement.classList.remove('dark')"
        };
        document::eval(js);
    });

    use_context_provider(|| ThemeCtx {
        mode,
        system_prefers_dark,
    });

    rsx! { {children} }
}

/// Access the theme context anywhere below the provider.
pub fn use_theme() -> ThemeCtx {
    use_context::<ThemeCtx>()
}

/// Small cycling toggle: System -> Light -> Dark.
#[component]
pub fn ThemeToggle() -> Element {
    let mut theme = use_theme();
    let label = match theme.current() {
        ThemeMode::System => "System",
        ThemeMode::Light => "Light",
        ThemeMode::Dark => "Dark",
    };
    rsx! {
        button {
            class: "h-10 px-3 rounded-full border border-line bg-card text-muted flex items-center gap-2",
            aria_label: "Cycle color theme",
            title: "Theme: {label}",
            onclick: move |_| theme.cycle(),
            Icon {
                kind: match theme.current() {
                    ThemeMode::System => IconKind::Monitor,
                    ThemeMode::Light => IconKind::Sun,
                    ThemeMode::Dark => IconKind::Moon,
                },
                size: 16,
                class: "text-muted".to_string(),
            }
            span { class: "text-xs font-bold", "{label}" }
        }
    }
}
