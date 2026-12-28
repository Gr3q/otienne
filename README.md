# Calmfeed (working title)

A calm, mobile-first PWA reader for FreshRSS, designed around an encapsulated backend seam.

> **Status: design phase.** This repository contains product and UX design, the approved Backend seam, and static UI mocks. We are focused on the app experience and the features we need; implementation choices are not made until the design is approved.

Stateful behavior (read, star, dismiss/restore, automatic tags, content controls, onboarding choices, add feed, SSO) is per-user and durable. Server-side preference sync depends on backend capability: the optional FreshRSS extension, or future local/self-hosted backends (the Backend seam is documented in [`docs/12-backend-seam.md`](docs/12-backend-seam.md)).

## The idea in one paragraph

Most feed readers feel like an ever-growing inbox. Calmfeed removes unread counts entirely and gives you a finite, quiet menu of articles. You read what interests you, star what you love, and dismiss what you don't. Dismissed articles disappear for good — they never resurface in your feed, favourites, or tag views — but remain recoverable from a dedicated Dismissed page. Articles are tagged automatically, and adding feeds should feel like a guided, friendly flow rather than a settings form.

## Core promises

- **No unread counts anywhere.** No numbers on tabs, feeds, tags, title bars, icons, or notifications.
- **You choose what appears.** Only unread / Show read, First X per feed, source inclusion, Source view, Dismiss, and Star are all explicit user choices.
- **Dismiss is a real state, separate from read.** Dismissing is a deliberate "not for me" action. It does not mark an article read, and dismissing never brings a card back later.
- **Dismissed means gone from every active list.** Only the Dismissed page shows dismissed cards. Restoring is explicit.
- **Read later is simply leaving something unread.** There is no read-later queue to maintain.
- **Tags arrive automatically.** Tags are shown calmly as metadata, can be tapped to see a tag-filtered list across feeds, and never require manual filing.
- **Onboarding is calm by design.** A short, visual, skippable first-run experience: add a first feed, see the gestures once, optionally choose how much appears per feed.
- **Feels instant and predictable.** One swipe or one click, clear feedback, undo where it matters, no surprise movement while reading.
- **Accessible by default.** Every gesture has a visible button and keyboard equivalent.

## Repository map

| Document | What it covers |
| --- | --- |
| [AGENTS.md](AGENTS.md) | Working rules and conventions for agents in this repo |
| [docs/01-product-brief.md](docs/01-product-brief.md) | Product vision, principles, vocabulary, scope, success measures |
| [docs/02-requirements.md](docs/02-requirements.md) | User stories, requirement IDs, acceptance criteria, traceability |
| [docs/03-personas-use-cases.md](docs/03-personas-use-cases.md) | Personas, actors, detailed use cases |
| [docs/04-user-journeys.md](docs/04-user-journeys.md) | End-to-end journeys and journey maps |
| [docs/05-user-flows.md](docs/05-user-flows.md) | Task flows and flow diagrams |
| [docs/06-ux-interaction-spec.md](docs/06-ux-interaction-spec.md) | Gestures, card states, feedback, offline/error behavior, accessibility |
| [docs/07-screen-specs.md](docs/07-screen-specs.md) | Information architecture and screen-by-screen specifications |
| [docs/08-open-questions.md](docs/08-open-questions.md) | Decisions to review before moving on |
| [docs/09-onboarding.md](docs/09-onboarding.md) | First-run, first-feed, gesture hints, optional first-feed limit choice |
| [docs/10-content-controls.md](docs/10-content-controls.md) | Show read, First X per feed, source inclusion, Source view, precedence |
| [docs/11-research-and-references.md](docs/11-research-and-references.md) | Research sources and design implications |
| [docs/12-backend-seam.md](docs/12-backend-seam.md) | Approved Backend seam: encapsulated backend, backend variants, users from the start |
| [docs/13-visual-design-system.md](docs/13-visual-design-system.md) | Platform-agnostic visual system: monochrome tone, accents, light/dark, typography, motion |
| [mocks/index.html](mocks/index.html) | Visual UI mocks in light and dark (open in a browser) |

## User-facing feature set in scope

**In the first release**

- Single sign-on sign-in and sign-out
- Calm, visual, skippable onboarding: Welcome → first feed → gesture hint + optional First X choice
- Main Feed with cards, no unread counts, Show read / Only unread control
- User content controls: **First X per feed** (global default + per-source overrides), **Include in Feed** per source, **Source view**, **Feed controls** and **Source controls**
- Swipe left to dismiss; swipe right to star/favourite (future-customisable slots)
- Dismissed articles hidden from all active lists; Dismissed page with restore
- Favourites page
- Article reader
- Automatic tags displayed on cards and in the reader; Tag views and Tags sheet
- Add-feed flow: URL discovery → preview → category → add, with an advanced section designed for full feed options
- OPML import as an optional onboarding/empty-state path (scope TBD — OQ-23)

**Designed now, delivered later**

- Full add-feed/feed-settings coverage in the advanced add-feed flow
- Customisable swipe action mapping
- Cross-feed/community auto-tagging improvements (the UI already treats tags as cross-feed)
- Richer tag management and manual corrections
- Feed management/editing
- Faceted rule-based content controls and subscription levels (see 10-content-controls.md)

**Explicit non-goals**

- Unread counts or any "inbox zero" mechanic
- A separate read-later queue
- Algorithmic ranking or engagement-driven recommendations
- Social features, comments, or notifications

## How to review

1. Open `mocks/index.html` in a browser for the visual direction and screen set; use the **Preview dark theme** switch to review all screens in dark mode (or compare M-24–M-26 directly).
2. Read `docs/01-product-brief.md`, `docs/06-ux-interaction-spec.md`, `docs/09-onboarding.md`, and `docs/10-content-controls.md` for the behavioral rules; read `docs/13-visual-design-system.md` for the visual system.
3. Walk through `docs/04-user-journeys.md` and `docs/05-user-flows.md` to check the experience over time.
4. Review `docs/08-open-questions.md`, `docs/12-backend-seam.md`, and leave decisions there.

All names, copy, and visual styling are proposals for review.
