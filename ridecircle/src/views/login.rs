//! Login / registration screen. One screen, two modes, real accounts.

use dioxus::prelude::*;

use crate::components::ui::{Button, ErrorBanner, TextInput};
use crate::session::{sign_in, sign_up, use_session};

#[component]
pub fn Login() -> Element {
    let mut session = use_session();
    let mut mode_register = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut name = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let nav = navigator();

    let mut submit = move |_| {
        spawn(async move {
            busy.set(true);
            error.set(None);
            let res = if mode_register() {
                sign_up(email(), name(), password(), &mut session).await
            } else {
                sign_in(email(), password(), &mut session).await
            };
            match res {
                Ok(()) => {
                    let _ = nav.replace(crate::views::Route::Home {});
                }
                Err(msg) => {
                    // Never leak raw server errors to riders.
                    error.set(Some(friendly_error(&msg)));
                }
            }
            busy.set(false);
        });
    };

    rsx! {
        div { class: "min-h-dvh flex flex-col justify-center p-6 gap-6",
            header { class: "text-center",
                div { class: "mx-auto h-16 w-16 rounded-xl bg-crimson text-on-crimson font-display text-3xl font-bold flex items-center justify-center",
                    "RC"
                }
                h1 { class: "font-display text-2xl font-bold text-ink mt-4",
                    if mode_register() { "Create your account" } else { "Welcome back" }
                }
                p { class: "text-sm text-muted mt-1",
                    if mode_register() { "The first account created becomes the admin." } else { "Sign in to ride with your circle" }
                }
            }

            div { class: "flex flex-col gap-4",
                TextInput { label: "Email", value: email, placeholder: "rider@ridecircle.app" }
                if mode_register() {
                    TextInput { label: "Display name", value: name, placeholder: "Ravi Kumar" }
                }
                TextInput { label: "Password", value: password, placeholder: "At least 8 characters", password: true }
                if let Some(msg) = error() {
                    ErrorBanner { msg }
                }
                Button {
                    text: if mode_register() { "Create account".to_string() } else { "Sign in".to_string() },
                    full: true,
                    disabled: busy(),
                    onclick: submit,
                }
                button {
                    class: "text-sm font-bold text-muted",
                    onclick: move |_| {
                        mode_register.set(!mode_register());
                        error.set(None);
                    },
                    if mode_register() { "Have an account? Sign in" } else { "New here? Create an account" }
                }
            }

            p { class: "text-xs text-muted text-center max-w-[40ch] mx-auto",
                "RideCircle shares your live position only inside a ride you joined. Sign out anytime."
            }
        }
    }
}

/// Map raw backend failures to short, rider-friendly sentences.
fn friendly_error(raw: &str) -> String {
    let raw = raw.to_lowercase();
    if raw.contains("wrong email or password") {
        "Wrong email or password.".into()
    } else if raw.contains("already registered") {
        "That email is already registered.".into()
    } else if raw.contains("password must be") {
        "Password must be at least 8 characters.".into()
    } else if raw.contains("valid email") {
        "Enter a valid email address.".into()
    } else if raw.contains("name must be") {
        "Name must be 2-40 characters.".into()
    } else if raw.contains("reaching server") || raw.contains("request") {
        "Cannot reach the server. Check your connection.".into()
    } else {
        "Something went wrong. Try again.".into()
    }
}
