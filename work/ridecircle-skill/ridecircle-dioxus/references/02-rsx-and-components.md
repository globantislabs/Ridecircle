# 02. rsx! syntax and components

## Contents
- App entry
- Components and props
- rsx syntax (text, attributes, conditions, loops)
- Events
- Children and composition
- Built-in document components
- Suspense and error boundaries
- Common mistakes

## App entry

```rust
use dioxus::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Stylesheet { href: TAILWIND_CSS }
        Router::<Route> {}
    }
}
```

Match the exact asset names to the project's `dx new` template.

## Components and props

```rust
#[component]
fn RideCard(
    title: String,
    distance_km: f32,
    riders: u32,
    subtitle: Option<String>,                 // Option<T> props are optional
    #[props(default = false)] featured: bool, // explicit default
    on_open: EventHandler<()>,                // callback
    children: Element,                        // nested content
) -> Element {
    rsx! {
        article { class: "bg-card border border-line rounded-2xl p-4",
            h2 { class: "text-ink font-semibold", "{title}" }
            if let Some(s) = subtitle {
                p { class: "text-muted text-sm", "{s}" }
            }
            {children}
            button { onclick: move |_| on_open.call(()), "View ride" }
        }
    }
}
```

Props rules:
- Every prop type must implement `Clone + PartialEq`. For your own structs add
  `#[derive(Clone, PartialEq)]`.
- Components must start with a capital letter and return `Element`.
- Pass reactive values by value (`String`, `Signal<T>`, or `ReadSignal<T>`), not references.
- Use a struct prop (`ride: Ride`) instead of many small props once there are more than ~5.

Usage: `RideCard { title: "Sunday run", distance_km: 86.0, riders: 9, on_open: move |_| {} }`

## rsx syntax

```rust
rsx! {
    div { class: "flex gap-2", id: "top",         // attributes
        "Plain text and {variable} interpolation",
        span { "{count}" }                         // signals print directly
        {format!("{:.1} km", dist)}                // any expression in braces
    }
}
```

Conditional class: `class: if active() { "text-crimson" } else { "text-muted" }`
Class with interpolation: `class: "rounded-full px-4 {extra}"`
Conditional element: `if loading() { Spinner {} } else { Content {} }`
Optional element: `if let Some(x) = maybe { p { "{x}" } }`
Match: `match state { A => rsx!{ ... }, B => rsx!{ ... } }` inside `{ ... }`

Loops (always give a key):
```rust
ul {
    for r in riders() {
        li { key: "{r.id}", "{r.name}" }
    }
}
```

Attribute spreading and `..attributes` exist for wrapper components: check
`/learn/0.7/essentials/ui/attributes` before using.

`dx fmt` formats rsx; run it after edits.

## Events

```rust
button { onclick: move |_| count += 1, "Add" }
input { value: "{name}", oninput: move |e| name.set(e.value()) }
form { onsubmit: move |e| { e.prevent_default(); /* ... */ } }
button { onclick: move |_| async move { save().await; } }   // async handler is fine
```

Common events: `onclick`, `oninput`, `onchange`, `onsubmit`, `onkeydown`,
`onpointerdown`, `onpointerup`, `onmounted`, `onscroll`. Event data has typed methods
(`e.value()`, `e.key()`, `e.client_coordinates()`).

## Children and composition

```rust
#[component]
fn Screen(title: String, children: Element) -> Element {
    rsx! {
        main { class: "min-h-screen bg-surface text-ink p-4 pb-24",
            h1 { class: "text-2xl font-semibold", "{title}" }
            {children}
        }
    }
}
// Screen { title: "Home", RideCard { ... } }
```

Prefer composition (small components, slots via `children`) over giant components.

## Built-in document components (0.7)

`document::Stylesheet { href }`, `document::Link { rel, href }`, `document::Script { src }`,
`document::Title { "text" }`, `document::Meta { name, content }`.
They place tags in the document head from anywhere in the tree.
JavaScript interop: `document::eval(...)` (see file 08).

## Suspense and error boundaries

```rust
SuspenseBoundary {
    fallback: |_| rsx! { div { "Loading..." } },
    RideList {}                    // uses use_resource(...).suspend()? inside
}

ErrorBoundary {
    handle_error: |_errors| rsx! { p { "Something went wrong." } },
    RideList {}
}
```

Router layouts call `.suspend()`: put a `SuspenseBoundary` above the `Outlet`
so one slow page does not blank the whole app.

Components can use `?` on `Result` values (with an `ErrorBoundary` above them).

## Common mistakes

- Lowercase component names (`rideCard {}` is treated as an HTML element).
- Forgetting `key` in loops.
- Writing `{count}` where a `Signal` must be read: use `count()` in code, `"{count}"` in text.
- `let count = use_signal(..); count += 1;` without `mut`.
- Passing `&str` props: use `String` (or `ReadSignal<String>` for reactive input).
- Doing work in the body of a component: it reruns on every render. Use hooks or handlers.
