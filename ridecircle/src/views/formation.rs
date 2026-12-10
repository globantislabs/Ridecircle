use dioxus::prelude::*;

#[component]
pub fn Formation(ride_id: i64) -> Element {
    rsx! { div { "Formation {ride_id}" } }
}
