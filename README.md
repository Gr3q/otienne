# Otienne

A calm, mobile-first feed reader for FreshRSS and future backends, designed around approved authentication and backend seams.

> **Status: implementation phase — Version 0 in preparation.** This repository contains the Version 0 product/UX design corpus, the approved [Auth](docs/foundations/technical/seams/auth.md) and [Backend](docs/foundations/technical/seams/backend.md) seams, static UI mocks, and the provisional implementation stack. The reader uses Tauri 2 with a Rust core, a SvelteKit 3 client-only SPA in Svelte 5, and TypeScript 7.1 or newer; rules and checks live in [apps/reader/README.md](apps/reader/README.md).

Stateful behavior (reading state/progress, read later, star, dismiss/restore, content controls, gesture-hint state, backend connection and sign-in) is per-user and durable; onboarding and add-feed state join in Post-Version 0. Server-side preference sync depends on backend capability (optional FreshRSS extension, or future local/self-hosted backends; see [`docs/foundations/technical/seams/backend.md`](docs/foundations/technical/seams/backend.md)).

## Implementation layout

Provisional stack and tooling are in place. The [reader app](apps/reader/README.md) contains tooling and a blank Tauri/SvelteKit shell only — no authentication, screens, or product logic until authentication is established. Rust crates live in the root Cargo workspace.

- [`contracts/`](contracts/README.md) — stack-neutral [Auth seam](contracts/auth/seam/README.md) and [Backend seam](contracts/backend/seam/README.md) contracts plus Otienne's own HTTP wire contract ([OpenAPI-compatible](contracts/backend/openapi/README.md)).
- [`backends/`](backends/README.md) — the shared HTTP adapter and the endgame backend variants: [local](backends/implementations/local/README.md), [FreshRSS](backends/implementations/freshrss/README.md) (Rust adapter + optional PHP extension), and [self-hosted](backends/implementations/self-hosted/README.md).
- [`apps/reader/`](apps/reader/README.md) — Tauri 2 + Rust core client with a SvelteKit 3 / Svelte 5 / TypeScript 7.1+ frontend.

## Purpose

**Otienne is a quiet place to read the sites and writers you follow.** It turns feeds into a quiet menu of things to look at — not a growing list of things you owe attention — and leaves you in control of what appears.

- **A menu, not an inbox.** Browse what's here, take what interests you, leave the rest without debt.
- **You are in control, and your actions are honest signals.** Read, save for later, favourite, dismiss. Otienne never turns actions into ranking or a personalised feed, and never removes anything for you. Nothing is hidden or filtered unless you choose it yourself.
- **No scoreboard, no rush, no interruptions.** Nothing counts what you missed; no notifications; feed stays as left until you refresh. Read one thing or ten; pause and resume long pieces; stop whenever.
- **Private by design.** No tracking, ads, engagement optimisation, or behavioural profiling. Feeds, reading state, and progress stay with your chosen backend.

## Why Otienne exists

Reading my feeds felt like a chore — a checklist always growing, never finished. FreshRSS and the apps I used made me feel that way. Opening an article to check its length marked it read; a piece paused halfway could vanish into "read". I wanted a place I can call my own and shape easily, where I can start, pause, save, and resume without guilt. Maybe later I can find new things and people to read based on what I've read before.

## Core promises

Deliberate value choices, not universal findings — especially no unread counts and no notifications. [Research](docs/research.md) records evidence, challenges, and personal choices.

- **No unread counts anywhere.** No numbers on tabs, feeds, title bars, icons, or anywhere else.
- **You choose what appears.** Show read, First X per feed, source inclusion, Source view, Dismiss, Read later, and Star are explicit choices.
- **No autonomous decisions.** Only your actions change your feed or attention — no ranking, auto-hiding, removal, or learned filtering.
- **Dismiss is a real state**, separate from reading, read later, and star. It never marks read, changes progress, un-defers, un-stars, or brings a card back.
- **Dismissed means gone from every active list.** Only the Dismissed page shows dismissed cards; restoring is explicit.
- **Read later is an explicit Later queue.** Save via Reader bookmark, card menu, or right swipe; leaves Feed only and waits in Later. Reading has three calm states: unread, in progress, read. Long pieces resume where left off with a quiet indicator — no percentages, streaks, or pressure.
- **Calm from first launch.** Connect to your reader once — using any sign-in method your reader supports — then open directly to Feed for existing sources; no sources shows quiet "No sources yet". One gesture hint appears when cards first show and stays in Help. Post-Version 0 adds calm, visual, skippable onboarding/Add feed.
- **Feels instant and predictable.** Immediate feedback, clear undo where needed, no surprise movement while reading.
- **Accessible by default.** Every gesture has a visible button/keyboard equivalent; Refresh works without a gesture.
- **No notifications, ever.** No push, pings, badges, or email.
- **Your feed stays as you left it.** Reopening restores same list/place; new articles arrive only on explicit refresh.
- **A comfortable reading surface.** Word count/estimated reading time, configurable typography/spacing with accessible presets/live preview, optional immersive tap-to-toggle mode, article outline, footnote handling — no reading stats, streaks, or countdowns.
- **External sharing is small and later.** Social feeds, comments, and shared discovery are non-goals.

## Where to look

- [Documentation map](docs/README.md) — dependency order and reading path
- [App purpose](docs/ethos/app-purpose.md) and [UX philosophy](docs/ethos/ux-philosophy.md)
- [Visual foundations](docs/foundations/visual/ethos.md), [technical ethos](docs/foundations/technical/ethos.md), and [seams](docs/foundations/technical/seams/README.md)
- [Use cases, journeys, flows](docs/use-cases/README.md)
- [Roadmap](#roadmap) — Version 0 approved work and deferred Post-Version 0 work
- [Open questions](docs/decisions.md), [research](docs/research.md), [mocks](mocks/README.md)

## Roadmap

Approved Version 0 work and deferred Post-Version 0 ideas. Follow the use-case links for behavior and details; open validation questions live in [open questions](docs/decisions.md).

### Version 0 — approved work

- [ ] Backend connection (service + server address) and sign-in for every FreshRSS mode (redirect, credentials/API password, no-auth), session expiry, offline launch and cached session — [UC-01](docs/use-cases/sign-in/use-case.md), [UC-02](docs/use-cases/sign-out/use-case.md), [UC-15](docs/use-cases/offline-reading/use-case.md), [UC-16](docs/use-cases/session-expiry/use-case.md).
- [ ] Sources already present on the chosen backend; no Add feed/onboarding in Version 0 (both Post-Version 0). One-time gesture hint on first populated list; durable Help in Account — [UC-03](docs/use-cases/browse-feed/use-case.md), [UC-18](docs/use-cases/onboarding/use-case.md).
- [ ] Feed with cards, no unread counts, Show read, three reading states (unread/in progress/read); calm "No sources yet" empty state — [UC-03](docs/use-cases/browse-feed/use-case.md), [UC-04](docs/use-cases/show-read/use-case.md), [UC-05](docs/use-cases/read-article/use-case.md), [UC-06](docs/use-cases/mark-unread/use-case.md).
- [ ] Content controls: First X per feed (global default + per-source overrides), Include in Feed, Source view, Feed controls, Source controls — [UC-19](docs/use-cases/feed-content-controls/use-case.md), [UC-20](docs/use-cases/source-view/use-case.md).
- [ ] Swipe left dismiss; swipe right read later; visible star button/menu (future-customisable slots) — [UC-07](docs/use-cases/dismiss-article/use-case.md), [UC-08](docs/use-cases/undo-dismissal/use-case.md), [UC-10](docs/use-cases/star-article/use-case.md), [UC-22](docs/use-cases/read-later/use-case.md).
- [ ] Dismissed hidden from all active lists; Dismissed page with restore — [UC-07](docs/use-cases/dismiss-article/use-case.md), [UC-09](docs/use-cases/dismissed-articles/use-case.md).
- [ ] Later page: Read later + In progress sections; quiet progress/resume; no counts — [UC-22](docs/use-cases/read-later/use-case.md).
- [ ] Favourites page — [UC-11](docs/use-cases/favourites/use-case.md).
- [ ] Reader: resume, quiet progress, word count/reading time, outline, footnote handling, configurable immersive mode — [UC-05](docs/use-cases/read-article/use-case.md), [UC-22](docs/use-cases/read-later/use-case.md), [UC-23](docs/use-cases/reading-display/use-case.md).
- [ ] Reading settings from Account with live preview: presets, text size, spacing, width, accessible font, progress visibility, immersive mode — [UC-23](docs/use-cases/reading-display/use-case.md).

### Post-Version 0 — deferred for now

May move later; not approved work items yet.

- Add feed quick path + first-run onboarding (Welcome → first feed → success); URL discovery → preview → editable name → add; category picker dropped from quick path — [UC-13](docs/use-cases/add-feed/use-case.md), [UC-18](docs/use-cases/onboarding/use-case.md).
- Full add-feed/feed-settings behind More options, feed editing/management/categories/unsubscribe — [UC-14](docs/use-cases/add-feed-advanced/use-case.md).
- Direct feed filtering: feed-derived per-source options (authors, feed categories/tags, recurring title phrases, link domains, etc.) in plain language with preview — like FreshRSS filter actions but better.
- Customisable swipe action mapping — [UC-17](docs/use-cases/customise-swipe-actions/use-case.md).
- Faceted rule-based content controls and subscription levels ([Content controls](docs/experience/content-controls.md)).
- Optional FreshRSS extension for server-side preference sync + migration.
- Curated starter feed list (optional editorial list).
- Feed health/broken-feed status and reading-quality features incl. search/full-text extraction (exploration).
- Feed controls/Source view discoverability and First X default revisit (revisit only if evidence shows the control is not visible enough).
- Read aloud/TTS, dictionary/translation, and other ebook-reader candidates (exploratory only).
- External Share article action (OS share sheet/copy link; later scope).
- Highlights/notes with export; search within/across saved articles.
- Optional card thumbnails (Version 0 cards stay text-first).
- OPML import if ever — [UC-21](docs/use-cases/import-feeds/use-case.md).
- Link-only feed exploration only; no Version 0 special handling.
- Tags/auto-tagging direction (research-first).

### Explicit non-goals

- Unread counts or any "inbox zero" mechanic.
- Algorithmic ranking, progress-based recommendations, engagement-driven optimisation.
- Notifications or reminders of any kind (including progress notifications).
- Automatic content refresh, background fetching, or freshness cues.
- Autonomous hiding, removal, marking, ranking, or learned filtering.
- Social feeds, comments, or shared discovery.
- Reading statistics, streaks, goals, countdowns, time-left pressure.

## Development

### Prerequisites

- **Rust** stable toolchain with edition 2024 support (Rust 1.85 or newer), including `rustfmt` and `clippy`. Install via [rustup](https://rustup.rs/).
- **Node.js** 22.17 or newer and **pnpm** 12.29. Install pnpm via [pnpm's installation guide](https://pnpm.io/installation).
- **Tauri 2 system prerequisites** for your OS: [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).
- Optional: Chromium for rendering and reviewing static mocks.

The design corpus and static mocks need no install or build step — open [`mocks/index.html`](mocks/index.html) directly from disk.

### Run the app

From `apps/reader/`:

```sh
pnpm install
pnpm tauri dev
```

`pnpm tauri dev` starts the SvelteKit dev server on port 1420 and opens the Tauri window. The current app shell is blank tooling only; no authentication or product screens exist yet. Mobile targets are not configured yet.

Useful frontend commands, also from `apps/reader/`:

- `pnpm dev` — SvelteKit/Vite frontend dev server only
- `pnpm build` — build the static SPA into `build/`
- `pnpm tauri build` — build a release desktop app bundle

### Checks

From `apps/reader/`:

```sh
pnpm format:check
pnpm lint
pnpm check
pnpm build
```

From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Use `pnpm format` from `apps/reader/` and `cargo fmt --all` from the root to fix formatting. There is no CI yet; run the relevant checks locally before committing. See [apps/reader/README.md](apps/reader/README.md) for stack rules and tooling details, [CONTRIBUTING.md](CONTRIBUTING.md) for workflow and contribution standards, and [.agents/conventions/testing.md](.agents/conventions/testing.md) for where checks live.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) for contribution standards, workflow, and the validation checklist.

## License

Otienne is licensed under the GNU General Public License, version 2 only (GPL-2.0-only). See [LICENSE](LICENSE).

Copyright (C) 2026 Otienne contributors.
