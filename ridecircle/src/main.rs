use dioxus::prelude::*;

mod components;
// On client-only builds the server bodies (which consume most of the domain
// toolkit) are compiled out, so silence the resulting unused warnings there.
#[cfg_attr(not(feature = "server"), allow(dead_code, unused_imports))]
mod domain;
#[cfg_attr(not(feature = "server"), allow(dead_code, unused_imports))]
mod server;
mod session;
mod views;

use components::ThemeProvider;
use session::AppStateProvider;
use views::Route;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
const THEME_BOOT_JS: Asset = asset!("/assets/theme_boot.js");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        // Theme boot script must run before anything paints to avoid a flash
        // of the wrong palette; then styles, then the app itself.
        document::Script { src: THEME_BOOT_JS }
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        ThemeProvider {
            AppStateProvider {
                Router::<Route> {}
            }
        }
    }
}
