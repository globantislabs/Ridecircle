//! Client-side app state: signed-in user + device position.
//! The geolocation watch lives at the app root so it survives screen
//! navigation and is shared by the map and the ride planner.

use dioxus::prelude::*;

use crate::server::api::{login, me, register};
use crate::domain::UserProfile;

/// Signed-in state.
#[derive(Clone, Copy)]
pub struct Session {
    pub user: Signal<Option<UserProfile>>,
}

impl Session {
    pub fn is_signed_in(&self) -> bool {
        self.user.read().is_some()
    }

    pub fn is_admin(&self) -> bool {
        self.user()
            .map(|u| u.role == crate::domain::UserRole::Admin)
            .unwrap_or(false)
    }

    pub fn user(&self) -> Option<UserProfile> {
        self.user.read().clone()
    }

    pub fn sign_out(&mut self) {
        self.user.set(None);
    }
}

/// Device GPS fix (browser geolocation), shared app-wide.
#[derive(Clone, Copy)]
pub struct GeoFix {
    pub pos: Signal<Option<(f64, f64)>>,
    pub error: Signal<Option<String>>,
}

impl GeoFix {
    pub fn coords(&self) -> Option<(f64, f64)> {
        *self.pos.read()
    }
}

/// Access the shared device position context.
pub fn use_geo() -> GeoFix {
    use_context::<GeoFix>()
}

/// Access the signed-in session context.
pub fn use_session() -> Session {
    use_context::<Session>()
}

#[component]
pub fn AppStateProvider(children: Element) -> Element {
    let mut user = use_signal(|| None::<UserProfile>);
    let mut pos = use_signal(|| None::<(f64, f64)>);
    let mut error = use_signal(|| None::<String>);

    // Restore the session from the session cookie (if any).
    use_effect(move || {
        spawn(async move {
            if let Ok(profile) = me().await {
                user.set(Some(profile));
            }
        });
    });

    // Start the GPS watch once for the whole app (web only; other renderers
    // simply never receive fixes).
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"if (!navigator.geolocation) {
                       dioxus.send({ err: "Geolocation is not available" });
                   } else {
                       navigator.geolocation.watchPosition(
                           (p) => dioxus.send({ lat: p.coords.latitude, lng: p.coords.longitude }),
                           (e) => dioxus.send({ err: e.message }),
                           { enableHighAccuracy: true, maximumAge: 4000, timeout: 20000 }
                       );
                   }
                   'watch-started';"#,
            );
            loop {
                match eval.recv::<serde_json::Value>().await {
                    Ok(v) => {
                        if let Some(err) = v.get("err").and_then(|s| s.as_str()) {
                            error.set(Some(err.to_string()));
                        } else if let (Some(lat), Some(lng)) = (
                            v.get("lat").and_then(|x| x.as_f64()),
                            v.get("lng").and_then(|x| x.as_f64()),
                        ) {
                            error.set(None);
                            pos.set(Some((lat, lng)));
                        }
                    }
                    Err(_) => break, // app torn down
                }
            }
        });
    });

    use_context_provider(|| Session { user });
    use_context_provider(|| GeoFix { pos, error });

    rsx! { {children} }
}

/// Convenience wrapper that signs in and refreshes the session.
pub async fn sign_in(email: String, password: String, session: &mut Session) -> Result<(), String> {
    match login(crate::domain::LoginForm { email, password }).await {
        Ok(_) => match me().await {
            Ok(profile) => {
                session.user.set(Some(profile));
                Ok(())
            }
            Err(e) => Err(e.to_string()),
        },
        Err(e) => Err(e.to_string()),
    }
}

/// Convenience wrapper that registers and refreshes the session.
pub async fn sign_up(
    email: String,
    display_name: String,
    password: String,
    session: &mut Session,
) -> Result<(), String> {
    match register(crate::domain::RegisterForm { email, display_name, password }).await {
        Ok(_) => match me().await {
            Ok(profile) => {
                session.user.set(Some(profile));
                Ok(())
            }
            Err(e) => Err(e.to_string()),
        },
        Err(e) => Err(e.to_string()),
    }
}
