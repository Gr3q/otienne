# Calmfeed (working title)

A calm, mobile-first PWA reader for FreshRSS, designed around an encapsulated backend seam.

> **Status: design phase.** This repository contains product and UX design, the approved Backend seam, and static UI mocks. We are focused on the app experience and the features we need; implementation choices are not made until the design is approved.

Stateful behavior (reading state and progress, read later, star, dismiss/restore, content controls, gesture-hint state, SSO) is per-user and durable; onboarding and add-feed state join them in Epoch 1. Server-side preference sync depends on backend capability: the optional FreshRSS extension, or future local/self-hosted backends (the Backend seam is documented in [`docs/foundations/technical/seams/backend.md`](docs/foundations/technical/seams/backend.md)).

## Purpose

**Calmfeed is a quiet place to read the sites and writers you follow.** It turns your feeds into a quiet menu of things to look at — not a growing list of things you owe attention — and leaves you in control of what appears.

- **A menu, not an inbox.** Browse what's here, take what interests you, and leave the rest without it becoming a debt.
- **You are in control, and your actions are honest signals.** Read what draws you in, save for later what you want to come back to, favourite what you love, and dismiss what isn't for you. Calmfeed never turns those actions into a ranking or personalised feed, and never removes anything from your feed for you. If you want to see less, that is your choice — nothing is hidden or filtered unless you choose it yourself.
- **No scoreboard, no rush, no interruptions.** Nothing counts what you missed, the app never sends notifications, and your feed stays exactly as you left it until you choose to refresh. Read one thing or ten, pause in the middle of a long piece and pick it up where you left off, and stop whenever you're done.
- **Private by design.** No tracking, no ads, no engagement optimisation, and no behavioural profiling. Your feeds, reading state, and progress stay with the backend you choose.

## Why Calmfeed exists

Reading my feeds felt like a chore — a checklist that is always growing and can never reach the end. Both FreshRSS and the apps I use made me feel that way. Opening an article to check how long it is marked it read, and a piece I paused halfway could disappear into "read" and be forgotten. I wanted to make a place, a feed I can easily call my own and shape easily, that doesn't feel like that: where I can start, pause, save, and resume without guilt. Maybe in the future I can find new things and people to read based on what I've read before.

## Core promises

Several promises below are deliberate value choices rather than universal research findings — especially no unread counts and no notifications. [Research](docs/research.md) records what the evidence supports, what it challenges, and where the choice is personal.

- **No unread counts anywhere.** No numbers on tabs, feeds, title bars, icons, or anywhere else.
- **You choose what appears.** Show read, First X per feed, source inclusion, Source view, Dismiss, Read later, and Star are all explicit user choices.
- **No autonomous decisions.** Only your actions change your feed or attention — no ranking, auto-hiding, removal, or learned filtering on our side.
- **Dismiss is a real state, separate from reading, read later, and star.** Dismissing is a deliberate "not for me" action. It does not mark an article read, change progress, un-defer, or unstar, and dismissing never brings a card back later.
- **Dismissed means gone from every active list.** Only the Dismissed page shows dismissed cards. Restoring is explicit.
- **Read later is an explicit Later queue.** Save an article from the Reader bookmark, card menu, or right swipe; it leaves Feed only and waits in Later. Reading has three calm states: unread, in progress, and read. Long pieces resume where you left off with a quiet progress indicator — no percentages, streaks, or pressure.
- **Calm from the first launch.** Epoch 0 opens straight to Feed for existing sources; accounts with no sources see a quiet "No sources yet" empty state. A single gesture hint appears when cards first show and stays available in Help. First-run onboarding and Add feed are Epoch 1 and stay calm, visual, and skippable.
- **Feels instant and predictable.** One swipe or one click, clear feedback, undo where it matters, no surprise movement while reading.
- **Accessible by default.** Every gesture has a visible button and keyboard equivalent, and refresh works without a gesture.
- **No notifications, ever.** Nothing pushes, pings, badges, or emails you back.
- **Your feed stays as you left it.** Reopening restores the same list and place; new articles arrive only when you refresh.
- **A comfortable reading surface.** Word count and estimated reading time, configurable typography/spacing with accessible presets and live preview, an optional immersive tap-to-toggle mode, article outline, and footnote handling — all without reading stats, streaks, or countdowns.
- **External sharing is small and later.** Sharing an article outside the app is later scope; social feeds, comments, and shared discovery are non-goals.

## Where to look

- [Documentation map](docs/README.md) — dependency order and full reading path
- [App purpose](docs/ethos/app-purpose.md) and [UX philosophy](docs/ethos/ux-philosophy.md)
- [Visual foundations](docs/foundations/visual/ethos.md) and [Technical foundations](docs/foundations/technical/seams/README.md)
- [Use cases, journeys, and flows](docs/use-cases/README.md)
- [Roadmap](docs/roadmap.md) — Epoch 0 initial app and Epoch 1 deferred work
- [Decisions](docs/decisions.md), [research](docs/research.md), and [mocks](mocks/README.md)

## User-facing feature set in scope

**Epoch 0 — initial app**

- Single sign-on sign-in and sign-out
- Reading of sources already present on the chosen backend; no Add feed or first-run onboarding in Epoch 0 (both deferred to Epoch 1). One-time gesture hint on the first populated list and durable Help in Account
- Main Feed with cards, no unread counts, Show read control, and three reading states (unread, in progress, read); calm "No sources yet" empty state
- User content controls: **First X per feed** (global default + per-source overrides), **Include in Feed** per source, **Source view**, **Feed controls** and **Source controls**
- Swipe left to dismiss; swipe right to read later; visible star button/menu for favourites (future-customisable slots)
- Dismissed articles hidden from all active lists; Dismissed page with restore
- Later page: **Read later** + **In progress** sections; quiet reading-progress bars and resume position; no counts
- Favourites page
- Article reader with resume-where-you-left-off, quiet progress indicator, word count/reading time, outline, footnote handling, and configurable immersive mode
- Reading settings from Account with live preview: presets, text size, spacing, width, accessible font, progress visibility, immersive mode

**Epoch 1 — deferred for now** (see [Roadmap](docs/roadmap.md); items may move to later epochs)

- **Add feed quick path + first-run onboarding** (Welcome → first feed → success), with URL discovery → preview → editable name → add; category picker dropped from quick path
- **Full add-feed/feed-settings coverage** behind More options, feed editing/management/categories, and feed management/unsubscribe
- **Direct feed filtering**: feed-derived per-source options (authors, feed categories/tags, recurring title phrases, link domains, etc.) in plain language with preview, like FreshRSS filter actions but better
- Customisable swipe action mapping
- Faceted rule-based content controls and subscription levels (see [Content controls](docs/experience/content-controls.md))
- Curated starter feed list to help new readers find good feeds (Epoch 1 optional editorial list — OQ-40 resolved)
- Feed health/broken-feed status and reading-quality features such as search and full-text extraction (Epoch 1 exploration — OQ-41 resolved)
- External Share article action (OS share sheet / copy link; later scope)
- Highlights/notes with export; search within and across saved articles
- Optional card thumbnails (future setting; cards stay text-first in Epoch 0)
- OPML import (Epoch 1 if ever implemented; OQ-23 resolved)
- Link-only feed exploration (Epoch 1 only; no Epoch 0 special handling — OQ-43)
- Tags and auto-tagging direction (Epoch 1 research-first — OQ-44 resolved)

**Explicit non-goals**

- Unread counts or any "inbox zero" mechanic
- Algorithmic ranking, progress-based recommendations, or engagement-driven optimisation
- Notifications or reminders of any kind (including progress notifications)
- Automatic content refresh, background fetching, or freshness cues
- Autonomous hiding, removal, marking, ranking, or learned filtering
- Social feeds, comments, or shared discovery
- Reading statistics, streaks, reading goals, countdowns, and time-left pressure

## How to review

1. Open `mocks/index.html` in a browser for the visual direction and screen set; use the **Preview dark theme** switch to review all screens in dark mode (or compare M-24–M-26 directly).
2. Read [`docs/ethos/app-purpose.md`](docs/ethos/app-purpose.md) and [`docs/ethos/ux-philosophy.md`](docs/ethos/ux-philosophy.md), then the behaviour docs: [`interaction spec`](docs/experience/interaction-spec.md), [`onboarding`](docs/experience/onboarding.md), and [`content controls`](docs/experience/content-controls.md). Visual requirements are in [`visual design system`](docs/foundations/visual/design-system.md).
3. Walk through use cases in [`docs/use-cases/README.md`](docs/use-cases/README.md) and their journeys and flows under each use case folder.
4. Review [`docs/decisions.md`](docs/decisions.md), [`docs/foundations/technical/seams/README.md`](docs/foundations/technical/seams/README.md), and leave decisions there.

All names, copy, and visual styling are proposals for review.
