use dioxus::prelude::*;

#[component]
pub fn RideDetail(id: i64) -> Element {
    rsx! { div { "RideDetail {id}" } }
}
