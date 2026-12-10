//! Garage screen: bike profile and the pre-ride checklist.

use dioxus::prelude::*;

use crate::components::icons::{Icon, IconKind};
use crate::components::ui::{Button, Card, Chip, ChipTone, EmptyState, ErrorBanner, SectionTitle, Spinner, TextInput};
use crate::domain::{Bike, ChecklistItem};
use crate::server::api::{
    add_checklist_item, delete_checklist_item, get_bike, get_checklist, save_bike, NewChecklistItem,
};
use crate::session::use_session;
use crate::views::Route;

#[component]
pub fn Garage() -> Element {
    let session = use_session();
    let nav = navigator();

    if !session.is_signed_in() {
        return rsx! {
            div { class: "p-4 pt-10 text-center",
                h1 { class: "font-display text-xl font-bold text-ink", "Sign in to open your garage" }
                Button { text: "Sign in".to_string(), full: true, onclick: move |_| { nav.push(Route::Login {}); } }
            }
        };
    }

    rsx! {
        div { class: "p-4 pb-8 flex flex-col gap-6",
            div {
                h1 { class: "font-display text-2xl font-bold text-ink", "Garage" }
                p { class: "text-sm text-muted mt-1", "Your bike and your pre-ride ritual." }
            }
            BikeCard {}
            ChecklistCard {}
        }
    }
}

#[component]
fn BikeCard() -> Element {
    let bike_res = use_resource(move || async move { get_bike().await });
    let mut nickname = use_signal(String::new);
    let mut make_model = use_signal(String::new);
    let mut odometer = use_signal(String::new);
    let mut plate = use_signal(String::new);
    let mut loaded = use_signal(|| false);
    let mut saved_note = use_signal(|| None::<String>);
    let mut error = use_signal(|| None::<String>);

    // Sync the form once when the profile arrives.
    use_effect(move || {
        if !loaded() {
            if let Some(Ok(bike)) = bike_res.read().as_ref() {
                nickname.set(bike.nickname.clone());
                make_model.set(bike.make_model.clone());
                odometer.set(if bike.odometer_km == 0 { String::new() } else { bike.odometer_km.to_string() });
                plate.set(bike.plate.clone());
                loaded.set(true);
            }
        }
    });

    let save = move |_| {
        spawn(async move {
            error.set(None);
            saved_note.set(None);
            let km: u32 = odometer().trim().parse().unwrap_or(0);
            let bike = Bike {
                user_id: 0, // server uses the session user
                nickname: nickname().trim().to_string(),
                make_model: make_model().trim().to_string(),
                odometer_km: km,
                plate: plate().trim().to_string(),
            };
            match save_bike(bike).await {
                Ok(_) => saved_note.set(Some("Saved.".to_string())),
                Err(e) => error.set(Some(format!("Could not save: {e}"))),
            }
        });
    };

    rsx! {
        div { class: "flex flex-col gap-3",
            SectionTitle { text: "Your bike".to_string() }
            match bike_res.read().clone() {
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load bike: {e}") } },
                _ => rsx! {},
            }
            Card {
                class: Some("flex flex-col gap-3".to_string()),
                div { class: "flex items-center gap-3",
                    div { class: "h-14 w-14 rounded-lg bg-surface-mid flex items-center justify-center text-muted",
                        Icon { kind: IconKind::Bike, size: 28 }
                    }
                    div { class: "min-w-0",
                        h3 { class: "font-display text-base font-semibold text-ink",
                            if nickname().is_empty() { "Your motorcycle" } else { "{nickname()}" }
                        }
                        p { class: "text-xs text-muted truncate",
                            if make_model().is_empty() { "Add your model below" } else { "{make_model()}" }
                        }
                    }
                }
                TextInput { label: "Nickname", value: nickname, placeholder: "Blackbird" }
                TextInput { label: "Make & model", value: make_model, placeholder: "Royal Enfield Himalayan 450" }
                TextInput { label: "Odometer (km)", value: odometer, placeholder: "12345" }
                TextInput { label: "Plate", value: plate, placeholder: "RJ14 AB 1234" }

                if let Some(msg) = error() {
                    ErrorBanner { msg }
                }
                if let Some(note) = saved_note() {
                    Chip { label: note, tone: ChipTone::Success }
                }
                Button { text: "Save bike".to_string(), full: true, onclick: save }
            }
        }
    }
}

#[component]
fn ChecklistCard() -> Element {
    let mut list_res = use_resource(move || async move { get_checklist().await });
    let mut label = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);

    let add = move |_| {
        let text = label().trim().to_string();
        if text.is_empty() {
            error.set(Some("Type an item first.".to_string()));
            return;
        }
        spawn(async move {
            match add_checklist_item(NewChecklistItem { label: text }).await {
                Ok(_) => {
                    label.set(String::new());
                    error.set(None);
                    list_res.restart();
                }
                Err(e) => error.set(Some(format!("Could not add: {e}"))),
            }
        });
    };

    let state = list_res.read().clone();

    rsx! {
        div { class: "flex flex-col gap-3",
            SectionTitle { text: "Pre-ride checklist".to_string() }
            match state {
                None => rsx! { Spinner {} },
                Some(Err(e)) => rsx! { ErrorBanner { msg: format!("Could not load checklist: {e}") } },
                Some(Ok(items)) => {
                    rsx! {
                        Card {
                            class: Some("flex flex-col gap-1".to_string()),
                            if items.is_empty() {
                                EmptyState {
                                    icon: IconKind::Check,
                                    title: "Empty checklist".to_string(),
                                    body: "Add the checks you do before every ride.".to_string(),
                                }
                            }
                            for item in items.iter() {
                                ChecklistRow {
                                    key: "{item.id}",
                                    item: item.clone(),
                                    on_toggle: move |id| {
                                        spawn(async move {
                                            let _ = toggle_item(id).await;
                                            list_res.restart();
                                        });
                                    },
                                    on_delete: move |id| {
                                        spawn(async move {
                                            let _ = delete_checklist_item(id).await;
                                            list_res.restart();
                                        });
                                    },
                                }
                            }
                        }
                    }
                }
            }

            if let Some(msg) = error() {
                ErrorBanner { msg }
            }
            Card {
                class: Some("flex gap-2 items-end".to_string()),
                div { class: "flex-1",
                    TextInput { label: "New item", value: label, placeholder: "Tyre pressure" }
                }
                button {
                    class: "h-12 w-12 rounded-full bg-crimson text-on-crimson flex items-center justify-center shrink-0",
                    aria_label: "Add checklist item",
                    onclick: add,
                    Icon { kind: IconKind::Plus, size: 20 }
                }
            }
        }
    }
}

/// Toggle helper kept tiny so the row component stays declarative.
async fn toggle_item(id: i64) -> Result<ChecklistItem, dioxus::fullstack::ServerFnError> {
    crate::server::api::toggle_checklist_item(id).await
}

#[component]
fn ChecklistRow(item: ChecklistItem, on_toggle: EventHandler<i64>, on_delete: EventHandler<i64>) -> Element {
    rsx! {
        div { class: "flex items-center gap-3 py-2 border-b border-line last:border-b-0",
            button {
                class: if item.done {
                    "h-8 w-8 rounded-full bg-success text-on-success flex items-center justify-center shrink-0"
                } else {
                    "h-8 w-8 rounded-full border border-line text-transparent flex items-center justify-center shrink-0"
                },
                aria_label: if item.done { "Mark as not done" } else { "Mark as done" },
                onclick: move |_| on_toggle.call(item.id),
                Icon { kind: IconKind::Check, size: 16 }
            }
            span { class: if item.done {
                "flex-1 text-[15px] text-muted line-through"
            } else {
                "flex-1 text-[15px] text-ink"
            },
                "{item.label}"
            }
            button {
                class: "h-8 w-8 rounded-full text-muted flex items-center justify-center shrink-0",
                aria_label: "Delete item",
                onclick: move |_| on_delete.call(item.id),
                Icon { kind: IconKind::Trash, size: 15 }
            }
        }
    }
}
