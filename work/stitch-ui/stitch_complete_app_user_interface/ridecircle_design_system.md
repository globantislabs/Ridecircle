---
name: "RideCircle — KISS Touring UI"
description: "Clean, minimalist Light & Dark design system for RideCircle, inspired by modern editorial ride-club and telemetry interfaces."
---

## Overview

RideCircle follows a **KISS (Keep It Simple & Structured)** mobile design language: generous whitespace, crisp rounded cards, real route photography, and zero visual clutter. Both **Light** (daylight alabaster `#F9F9F8`) and **Dark** (obsidian `#121414`) themes are first-class, paired with **Rally Crimson** (`#DC2626`) for primary ride actions and **Route Amber** (`#D97707`) for live telemetry and map paths.

## Colors

Light mode uses pure white `#FFFFFF` cards over `#F9F9F8` alabaster with neutral `#E2E2E2` hairline borders. Dark mode uses `#1E2020` elevated surfaces over `#121414` obsidian with `#333535` borders. Every screen supports seamless `dark:` mode switching.

```yaml
colors:
  safety-orange: "#B45F06"
  sos-fill: "#DC2626"
  on-sos-fill: "#FFFFFF"
  success: "#15803D"
  on-success: "#FFFFFF"
  warning: "#B45309"
  on-warning: "#FFFFFF"
  light:
    primary: "#B70011"
    on-primary: "#FFFFFF"
    primary-container: "#DC2626"
    on-primary-container: "#FFF6F5"
    secondary: "#904D00"
    on-secondary: "#FFFFFF"
    secondary-container: "#FFEDD5"
    on-secondary-container: "#663500"
    route-amber: "#B45F06"
    on-route-amber: "#FFFFFF"
    live-riders: "#0F766E"
    on-live-riders: "#FFFFFF"
    tertiary: "#005E8D"
    on-tertiary: "#FFFFFF"
    error: "#BA1A1A"
    on-error: "#FFFFFF"
    error-container: "#FFDAD6"
    on-error-container: "#93000A"
    background: "#F9F9F8"
    on-background: "#1A1C1C"
    surface: "#F9F9F8"
    surface-dim: "#DADAD9"
    surface-bright: "#FFFFFF"
    surface-container-lowest: "#FFFFFF"
    surface-container-low: "#F3F4F3"
    surface-container: "#EEEEED"
    surface-container-high: "#E8E8E7"
    surface-container-highest: "#E2E2E2"
    on-surface: "#1A1C1C"
    surface-variant: "#FFEDEA"
    on-surface-variant: "#555757"
    outline: "#767777"
    outline-variant: "#D6D6D3"
    inverse-surface: "#18181B"
    inverse-on-surface: "#F4F4F5"
  dark:
    primary: "#FFB4AB"
    on-primary: "#690005"
    primary-container: "#DC2626"
    on-primary-container: "#FFF6F5"
    secondary: "#FFB77D"
    on-secondary: "#4D2600"
    secondary-container: "#D97707"
    on-secondary-container: "#2A2A2A"
    route-amber: "#FFB77D"
    on-route-amber: "#4D2600"
    live-riders: "#5EEAD4"
    on-live-riders: "#003731"
    tertiary: "#90CDFF"
    on-tertiary: "#003450"
    error: "#FFB4AB"
    on-error: "#690005"
    error-container: "#93000A"
    on-error-container: "#FFDAD6"
    background: "#121414"
    on-background: "#E2E2E2"
    surface: "#121414"
    surface-dim: "#0C0F0E"
    surface-bright: "#282A2A"
    surface-container-lowest: "#0C0F0E"
    surface-container-low: "#1A1C1C"
    surface-container: "#1E2020"
    surface-container-high: "#282A2A"
    surface-container-highest: "#333535"
    on-surface: "#E2E2E2"
    surface-variant: "#2F1918"
    on-surface-variant: "#A8AAAA"
    outline: "#909190"
    outline-variant: "#444747"
    inverse-surface: "#FFFFFF"
    inverse-on-surface: "#18181B"
```

## Typography

**Poppins** delivers neat, geometric clarity for headlines and route titles. **Lato** keeps all UI copy, ride metadata, and community posts effortless to scan. **Red Hat Mono** formats ride invite codes and GPS coordinates cleanly.

```yaml
typography:
  display-lg:
    fontFamily: "Poppins"
    fontSize: 40px
    fontWeight: 700
    lineHeight: 44px
    letterSpacing: -0.5px
  display-lg-mobile:
    fontFamily: "Poppins"
    fontSize: 28px
    fontWeight: 700
    lineHeight: 34px
    letterSpacing: -0.3px
  headline-lg:
    fontFamily: "Poppins"
    fontSize: 34px
    fontWeight: 600
    lineHeight: 40px
    letterSpacing: -0.3px
  headline-lg-mobile:
    fontFamily: "Poppins"
    fontSize: 24px
    fontWeight: 600
    lineHeight: 30px
    letterSpacing: -0.2px
  headline-md:
    fontFamily: "Poppins"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 26px
    letterSpacing: -0.1px
  title-lg:
    fontFamily: "Poppins"
    fontSize: 18px
    fontWeight: 600
    lineHeight: 24px
    letterSpacing: -0.1px
  title-md:
    fontFamily: "Lato"
    fontSize: 15px
    fontWeight: 700
    lineHeight: 20px
    letterSpacing: 0px
  body-lg:
    fontFamily: "Lato"
    fontSize: 15px
    fontWeight: 400
    lineHeight: 22px
    letterSpacing: 0px
  body-md:
    fontFamily: "Lato"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 19px
    letterSpacing: 0px
  label-lg:
    fontFamily: "Lato"
    fontSize: 14px
    fontWeight: 700
    lineHeight: 20px
    letterSpacing: 0.1px
  label-md:
    fontFamily: "Lato"
    fontSize: 12px
    fontWeight: 700
    lineHeight: 16px
    letterSpacing: 0.2px
  mono-md:
    fontFamily: "Red Hat Mono"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
    letterSpacing: 0px
```

## Layout & Spacing

Mobile-first **4-column fluid grid** (`390px`) with `16px` page margins and clean `16px`–`24px` section rhythm. Cards breathe with `16px` internal padding and crisp `1px` borders instead of heavy shadows.

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 12px
  gutter-lg: 16px
  gutter-xl: 24px
  section: 32px
  page-margin: 16px
```

## Elevation & Depth

Surfaces separate primarily through tonal contrast (`surface` `#F9F9F8` behind `#FFFFFF` cards in light mode; `#121414` behind `#1E2020` cards in dark mode) and subtle `1px` `outline-variant` borders. Floating docks and map overlays use soft ambient elevation (`0 8px 24px rgba(0,0,0,0.12)`).

## Shapes

Friendly, modern geometry matching the reference apps: `16px` (`lg`) and `24px` (`xl`) rounded cards and hero banners, `12px` (`md`) or `full` pill primary buttons, and circular `full` floating action controls.

```yaml
rounded:
  sm: 8px
  DEFAULT: 12px
  md: 12px
  lg: 16px
  xl: 24px
  full: 9999px
```

## Motion & Micro-interaction

Interactions snap cleanly in `120ms` (`state-change`) for taps, toggles, and theme switching, with `220ms` decelerating transitions for drawers and sheets.

```yaml
motion:
  state-change:
    duration: 120ms
    delay: 0ms
    timingFunction: ease-out
  surface-enter:
    duration: 220ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  surface-exit:
    duration: 150ms
    delay: 0ms
    timingFunction: cubic-bezier(0.3, 0, 1, 1)
```

## Voice & Content Strategy

- **KISS Copy**: Short, plain-English labels. Every card shows only 2–3 essential data points.
- **No Middle-Dot Clutter**: Use clean spatial columns or compact icon + label pairs instead of `A · B · C` strings.
- **Active Verbs**: `View Ride`, `Join`, `Open map`, `Drop ping`, `Send SOS`.

## Components

- [button](components/button.html)
- [card](components/card.html)
- [chip](components/chip.html)
- [input-field](components/input-field.html)
