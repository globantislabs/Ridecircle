# 07. Ready-made components (Dioxus Components and Primitives)

Official shadcn-style library: https://github.com/DioxusLabs/dioxus-components
Docs and previews: https://dioxuslabs.github.io/dioxus-components/docs

## What it is

- `dioxus-primitives`: unstyled, accessible building blocks (ARIA, keyboard behavior), inspired by Radix.
- Styled components: shadcn-style versions that the CLI **copies into your project**. After copying,
  the code is yours; there is no runtime dependency on the registry.

## Install and add

```toml
# Cargo.toml (not on crates.io at time of writing; check the docs page for the current line)
dioxus-primitives = { git = "https://github.com/DioxusLabs/components" }
```

```bash
dx components list          # see what exists
dx components add button    # copies source + CSS into ./src/components and ./assets
```

The first add may ask you to link `/assets/dx-components.css` at the app root (theme file):
`document::Stylesheet { href: asset!("/assets/dx-components.css") }`.

Branch caveat: the registry follows `main`. Keep the registry branch matched to the Dioxus version
(0.7 projects use the 0.7-compatible branch; the CLI 0.7.11 defaults to the v0.7 branch). If `dx components`
fails, copy the component source from the matching branch manually and depend on primitives from that branch.

## Using a component

```rust
use crate::components::button::Button;

Button { "data-style": "outline", "data-size": "default", onclick: move |_| {}, "View ride" }
```
Components are styled through `class` (e.g. `dx-button`) and `data-style` / `data-size` attributes.
Open the copied file to see its exact props before using it.

## Typical components worth adding for RideCircle

Button, Card, Badge, Avatar, Tabs, Dialog / AlertDialog (SOS confirm), Sheet or Drawer (bottom sheets),
Toast, Switch (settings), Checkbox (pre-ride checklist), Progress, Skeleton, Tooltip, Select, Calendar/Date picker (Plan Ride).
Run `dx components list` for the real list; names change between versions.

## Rules for the agent

1. Prefer an existing component over inventing a new one, but check it meets the 48 px touch target and both themes.
2. After `dx components add`, **retheme it with RideCircle tokens**: replace library colors with the token classes
   (`bg-crimson`, `text-on-crimson`, `border-line`, `bg-card`). Do not leave a second color system in the app.
3. Keep copied components in `src/components/ui/` and do not edit them in unrelated tasks.
4. If the primitives lack something (e.g. a map), build a custom component; do not fake it with a div.
5. SOS and Push-to-talk are custom components, never generic buttons (see file 09).

## Alternatives

Third-party crates exist (for example a community `dioxus_components` crate built on Tailwind v4).
Evaluate before use: check last release date, Dioxus 0.7 compatibility, license, and whether it ships its own theme.
