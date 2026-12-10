---
name: ridecircle-kiss-ui
description: >-
  KISS (Keep It Simple & Structured) mobile UI design skill for RideCircle:
  clean editorial ride-club cards, dual Light & Dark theme tokens, crisp
  geometric typography, and clutter-free live telemetry.
---

# RideCircle KISS UI Design Skill (`SKILL.md`)

## 1. Core Philosophy: KISS (Keep It Simple & Structured)

Every screen exists to answer one immediate question for a rider—without visual noise, nested boxes, or middle-dot meta clutter:

- **One Hero Moment per Screen**: Lead with a single high-contrast focal element (a featured canyon ride photo card, a live route map, or a clean bike overhead shot) and keep surrounding sections quiet.
- **Zero Clutter**: Limit every card to 2–3 data points. Replace dense `A · B · C` strings with clean spatial columns or icon-and-label pairs.
- **Glove-Friendly Ergonomics**: Primary controls (`View Ride`, `Hold to talk`, `Ping`, `SOS`) stay at least `48px` tall with clear pill or `12px`–`16px` rounded hit targets.

## 2. Dual Theme System (Light & Dark)

Both **Light** (daylight highway legibility) and **Dark** (night riding & low-glare cockpit) are first-class themes toggled via `<html class="dark">`:

| Role | Light Mode | Dark Mode | Notes |
| :--- | :--- | :--- | :--- |
| Surface | `#F9F9F8` | `#121414` | App canvas background |
| Card Surface | `#FFFFFF` | `#1E2020` | Elevated content cards & bottom nav |
| Primary Text | `#1A1C1C` | `#E2E2E2` | Headings & primary labels |
| Muted Text | `#555757` | `#A8AAAA` | Secondary metadata & subtitles |
| Hairline Border | `#D6D6D3` | `#444747` | Darker, so cards separate from the canvas |
| Rally Crimson (CTA, active nav) | `#B70011` | `#FFB4AB` | 6.9:1 in light, ~8:1 in dark |
| Text on Crimson | `#FFFFFF` | `#690005` | High-contrast text on Crimson CTAs |
| SOS (fill only) | `#DC2626` | `#DC2626` | Always white text; never used for text or icons |
| Route Amber | `#B45F06` | `#FFB77D` | 4.6:1 contrast in light mode |
| Live Teal | `#0F766E` | `#5EEAD4` | Rider dots & live status, never looks like an alert |

## 3. Typography (Neat & Clean)

- **Headlines (`Poppins`, 600–700)**: Geometric, friendly, and crisp for screen titles, hero banners, and card headers.
- **Body & UI (`Lato`, 400–700)**: Open, effortless to scan on a 390px mobile screen, with `tabular-nums` on speeds, distances, and times.
- **Machine Codes (`Red Hat Mono`, 500)**: Reserved strictly for invite codes (`RIDE-482K`) and GPS coordinates.

## 4. Mobile App Shell & Navigation Topology

- **4-Tab Bottom Bar + Center Action** (matching modern ride-club patterns):
  1. **Home** (`HomeRides.html`) — Featured Ride hero, 4-stat quick pulse, Nearby Rides photo cards, and quick Join/Plan entry.
  2. **Map** (`LiveMap.html`) — Live group positions, next stop, quick-tap comms, Push-to-Talk, Ping, and SOS.
  3. **Center `+` CTA** (`PlanRide.html`) — One-tap Captain route & stop builder.
  4. **Community** (`Community.html`) — Top Riding Clubs, club join actions, and live rider activity feed.
  5. **Bike** (`BikeGarage.html`) — Overhead bike card, offline map packs, pre-ride checklist, and document wallet.
- **Task Flows** (`PlanRide.html`, `GroupFormation.html`, `SafetyPings.html`) use a clean back-button header with no bottom tabs so riders stay focused.
