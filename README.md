# Calmfeed (working title)

A calm, mobile-first PWA reader for FreshRSS, designed around an encapsulated backend seam.

> **Status: design phase.** This repository contains product and UX design, the approved Backend seam, and static UI mocks. We are focused on the app experience and the features we need; implementation choices are not made until the design is approved.

Stateful behavior (reading state and progress, read later, star, dismiss/restore, automatic tags, content controls, onboarding choices, add feed, SSO) is per-user and durable. Server-side preference sync depends on backend capability: the optional FreshRSS extension, or future local/self-hosted backends (the Backend seam is documented in [`docs/foundations/technical/seams/backend.md`](docs/foundations/technical/seams/backend.md)).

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

- **No unread counts anywhere.** No numbers on tabs, feeds, tags, title bars, icons, or anywhere else.
- **You choose what appears.** Show read, First X per feed, source inclusion, Source view, Dismiss, Read later, and Star are all explicit user choices.
- **No autonomous decisions.** Only your actions change your feed or attention — no ranking, auto-hiding, removal, or learned filtering on our side.
- **Dismiss is a real state, separate from reading, read later, and star.** Dismissing is a deliberate "not for me" action. It does not mark an article read, change progress, un-defer, or unstar, and dismissing never brings a card back later.
- **Dismissed means gone from every active list.** Only the Dismissed page shows dismissed cards. Restoring is explicit.
- **Read later is an explicit Later queue.** Save an article from the Reader bookmark, card menu, or right swipe; it leaves Feed only and waits in Later. Reading has three calm states: unread, in progress, and read. Long pieces resume where you left off with a quiet progress indicator — no percentages, streaks, or pressure.
- **Tags arrive automatically.** Tags are shown calmly as metadata, can be tapped to see a tag-filtered list across feeds, and never require manual filing.
- **Onboarding is calm by design.** A short, visual, skippable first-run experience: add a first feed and start reading. A quiet gesture hint appears when cards first appear and stays available in Help.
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
- [Decisions](docs/decisions.md), [research](docs/research.md), and [mocks](mocks/README.md)

## User-facing feature set in scope

**In the first release**

- Single sign-on sign-in and sign-out
- Calm, visual, skippable onboarding: Welcome → first feed → confirmation and Start reading
- Main Feed with cards, no unread counts, Show read control, and three reading states (unread, in progress, read)
- User content controls: **First X per feed** (global default + per-source overrides), **Include in Feed** per source, **Source view**, **Feed controls** and **Source controls**
- Swipe left to dismiss; swipe right to read later; visible star button/menu for favourites (future-customisable slots)
- Dismissed articles hidden from all active lists; Dismissed page with restore
- Later page: **Read later** + **In progress** sections; quiet reading-progress bars and resume position; no counts
- Favourites page
- Article reader with resume-where-you-left-off, quiet progress indicator, word count/reading time, outline, footnote handling, and configurable immersive mode
- Reading settings from Account with live preview: presets, text size, spacing, width, accessible font, progress visibility, immersive mode
- Automatic tags displayed on cards and in the reader; Tag views and Tags sheet
- Add-feed flow: URL discovery → preview → category → add, with an advanced section designed for full feed options
- OPML import as an optional onboarding/empty-state path (scope TBD — OQ-23)

**Designed now, delivered later**

- Full add-feed/feed-settings coverage in the advanced add-feed flow
- Customisable swipe action mapping
- Cross-feed/community auto-tagging improvements (the UI already treats tags as cross-feed)
- Richer tag management and manual corrections
- Feed management/editing
- Faceted rule-based content controls and subscription levels (see [Content controls](docs/experience/content-controls.md))
- Curated starter feed list to help new readers find good feeds (later direction — OQ-40)
- Feed health/broken-feed status and reading-quality features such as search and full-text extraction (later direction — OQ-41)
- External Share article action (OS share sheet / copy link; later scope)
- Highlights/notes with export; search within and across saved articles
- Link-only feed handling (title/commentary + external link; OQ-43)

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
