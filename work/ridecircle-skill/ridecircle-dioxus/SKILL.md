---
name: ridecircle-dioxus
description: >-
  Full-stack skill for building the RideCircle motorcycle ride-club app in Rust
  with Dioxus 0.7 (web, desktop, Android, iOS, fullstack server functions),
  Tailwind v4 and the RideCircle KISS design tokens (light and dark). Covers
  rsx! syntax, components and props, signals and hooks, router and layouts,
  server functions with axum, assets, the dx components library, mobile
  permissions and native plugins, GPS, offline storage, testing and
  troubleshooting. Use this skill whenever the user mentions RideCircle,
  Dioxus, rsx, dx serve, dx new, Rust app, Rust UI, mobile app screens, ride
  cards, live map, SOS, push-to-talk, bottom nav, dark mode, or asks to build,
  restyle, fix or debug any screen, component, route, API or build error in
  this app, even if they never name the framework.
---

# RideCircle on Dioxus 0.7 (full-stack)

The owner builds this app by vibe coding: they describe screens in plain
language and the agent writes all the Rust. Work in small compiling steps,
explain results in plain words, never leave the project broken.

Stable target: **Dioxus 0.7.x**. Version 0.8 is alpha: do not use it unless asked.

## 1. Always do this first

1. Read `AGENTS.md` / `CLAUDE.md` in the project root if present.
2. Check `Cargo.toml` for the dioxus version and enabled features.
3. Dioxus changed its API a lot (0.4 to 0.7). If unsure about any API, do not
   guess. Look it up:
   - Official agent guide: https://raw.githubusercontent.com/DioxusLabs/dioxus/HEAD/AGENTS.md
   - Per-page docs for LLMs: `https://dioxuslabs.com/learn/0.7/<section>/<page>/llms.txt`
     (e.g. `.../essentials/router/layouts/llms.txt`, `.../essentials/ui/attributes/llms.txt`)
   - docs.rs (`dioxus`, `dioxus-hooks`, `dioxus-router`, `dioxus-fullstack`, `manganis`)
   - Repo `examples/` and a fresh `dx new` template (copy its structure)
   - Dioxus 0.7 also ships an MCP server and Cursor rules; use them if connected.
4. Use `cargo add <crate>` instead of typing versions from memory.

## 2. Workflow for every request

1. Restate the request in one line; name the screen or component touched.
2. Change one concern at a time.
3. Run `cargo check` (or `dx check`) after each change; fix all errors and warnings.
4. If the same error repeats twice, stop, read `references/10-troubleshooting.md`
   and the docs, then explain the cause to the user.
5. Finish with: what changed, which files, how to see it
   (`dx serve --platform web`), one suggested next step. Plain words, short.
6. Suggest a `git commit` after each working screen.

## 3. Golden rules (these prevent 90% of failures)

- Component = `#[component] fn PascalCase(props) -> Element { rsx! { ... } }`.
- Props: owned types that are `Clone + PartialEq`. Optional props: `Option<T>`
  or `#[props(default)]`. Callbacks: `EventHandler<T>`, call with `.call(value)`.
- State: `use_signal`, `use_memo`, `use_resource`, `use_effect`,
  `use_context_provider` / `use_context`. Signals are `Copy`; write needs `let mut`.
- Hooks only at the top level of a component (never in `if`, loops, closures).
- Loops in `rsx!` need a stable `key`.
- Never block or `.await` in the component body: use `use_resource`, `spawn`,
  or event handlers.
- Never hold `signal.read()` while calling `signal.write()` (runtime borrow panic).
- Old API that no longer exists: `cx: Scope`, `cx.render`, `use_state`,
  `use_ref`, `use_shared_state`, `inline_props`, `render!`. Never write these.
- Server-only code (database, secrets) lives behind `#[cfg(feature = "server")]`
  or inside server functions. Secrets never reach the client.
- Colors and fonts come only from design tokens (section 5), never raw hex in components.

## 4. Where to read next (load only what the task needs)

| Task | Read |
|---|---|
| New project, features, `dx` commands, Dioxus.toml | `references/01-setup-and-cli.md` |
| rsx syntax, props, events, children, suspense, errors | `references/02-rsx-and-components.md` |
| Signals, memo, resource, context, global state, persistence | `references/03-state-and-hooks.md` |
| Pages, tabs, layouts, route params, navigation | `references/04-router.md` |
| Backend, API, auth, database, websockets, server URL | `references/05-fullstack.md` |
| CSS, Tailwind, fonts, images, `asset!`, CSS modules | `references/06-assets-and-styling.md` |
| Ready-made buttons, dialogs, tabs (`dx components`) | `references/07-component-library.md` |
| Android/iOS/desktop, permissions, GPS, native plugins, maps, offline | `references/08-platforms-mobile-native.md` |
| RideCircle screens, component skeletons, data model | `references/09-ridecircle-screens.md` |
| Compiler errors, runtime panics, blank screen, build failures | `references/10-troubleshooting.md` |

## 5. Design tokens (final, contrast-checked)

Principles: one hero element per screen, at most 2 to 3 data points per card,
primary controls at least 48 px tall for gloved hands, light and dark both first-class.

| Role | Light | Dark |
|---|---|---|
| Surface (canvas) | `#F9F9F8` | `#121414` |
| Card | `#FFFFFF` | `#1E2020` |
| Text | `#1A1C1C` | `#E2E2E2` |
| Muted text | `#555757` | `#A8AAAA` |
| Hairline border | `#D6D6D3` | `#444747` |
| Crimson (CTA, active nav) | `#B70011` | `#FFB4AB` |
| Text on crimson | `#FFFFFF` | `#690005` |
| SOS (fill only, white text) | `#DC2626` | `#DC2626` |
| Route amber | `#B45F06` | `#FFB77D` |
| Live teal (riders, live status) | `#0F766E` | `#5EEAD4` |

Meaning is fixed: crimson = action, SOS red = danger, amber = route, teal = live
people. Never use SOS red for text or small icons. Never use crimson for rider dots.
CSS wiring and Tailwind classes: `references/06-assets-and-styling.md`.

Fonts (default until the owner picks): Barlow Condensed 600/700 for headlines and
big numbers, Inter 400/500 for body, Red Hat Mono 500 only for invite codes and
coordinates. Self-host font files (riders lose signal).

## 6. Definition of done

- [ ] `cargo check`, `dx check`, `cargo clippy` clean
- [ ] Works in light and dark
- [ ] Touch targets at least 48 px; contrast passes
- [ ] No hard-coded colors or fonts outside tokens
- [ ] Runs with `dx serve --platform web`; on device/emulator if mobile-specific
- [ ] Safety features (SOS, pings) tested for real and have an offline fallback
- [ ] Short summary given to the user

## 7. Prompts the owner can say (examples)

- "Build the Home screen with a featured ride card and 4 stats."
- "Add dark mode toggle and remember it."
- "Make the SOS button ask for confirmation, big and red."
- "Add an API to create a ride and save it in the database."
- "The app shows a blank screen on Android, fix it."
- "Add a bottom nav with 5 tabs, center one is Plan Ride."
