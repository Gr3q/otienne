# CalmColumn

A calm, mobile-first feed reader for FreshRSS and future backends, designed around approved authentication and backend support.

> **Status: implementation phase — Version 0 in preparation.**
>
> **Disclaimer:** The app is highly experimental and I don't recommend using it (not that I have anything you can actually try atm) until we have a formal V1 release. Your (locally stored!) data won't be safe until I prove that the foundation works across at least 3 kinds of backends with the right technical boundaries.
>
> I'm using AI, so if you hate AI don't use this software. I simply don't have time to write all of it myself, so I argue, wrestle with and challenge my agent to do things properly instead (and review its code).

## Why CalmColumn exists

Reading my feeds felt like a chore — an email inbox always growing, never finished. FreshRSS and the apps I used made me feel that way. Opening an article to check its length marked it read; a piece paused halfway could vanish into "read". I wanted a place I can call my own and shape easily, where I can start, pause, save, and resume without guilt. Maybe later I can find new things and people to read based on what I've read before.

See [app purpose](docs/ethos/app-purpose.md) and [UX philosophy](docs/ethos/ux-philosophy.md).

## Screenshots

Mock frames from the [Version 0 mocks](mocks/index.html):

| Feed | Reader | Later | Feed (dark) |
| --- | --- | --- | --- |
| <a href="docs/use-cases/browse-feed/mocks.html#M-02"><img src="docs/assets/mock-screenshots/feed.png" width="200" alt="Feed mock"></a> | <a href="docs/use-cases/read-article/mocks.html#M-09"><img src="docs/assets/mock-screenshots/reader.png" width="200" alt="Reader mock"></a> | <a href="docs/use-cases/read-later/mocks.html#M-28"><img src="docs/assets/mock-screenshots/later.png" width="200" alt="Later mock"></a> | <a href="docs/use-cases/browse-feed/mocks.html#M-24"><img src="docs/assets/mock-screenshots/feed-dark.png" width="200" alt="Feed dark mock"></a> |

## Where to look

- [Documentation map](docs/README.md) — dependency order and reading path
- [Reader app](apps/reader/README.md), [contracts](contracts/README.md), and [backends](backends/README.md) — implementation layout, rules, and checks
- [Visual foundations](docs/foundations/visual/ethos.md), [technical ethos](docs/foundations/technical/ethos.md), and [technical direction](docs/foundations/technical/design/README.md)
- [Use cases, journeys, flows](docs/use-cases/README.md)
- [Roadmap](#roadmap) — Version 0 and Post-Version 0
- [Open questions](docs/decisions.md), [research and evidence](docs/README.md#research-and-evidence), [mocks](mocks/README.md)

## Roadmap

### Version 0

- [ ] Backend connection: `FreshRSS (GReader)` with API-password sign-in, `FreshRSS (extension)` with native FreshRSS Form/HTTP/direct OIDC/no-auth sign-in, and local `On this device` with provisional username-only sign-in; service selection, data-location help, server addresses when required, session expiry, offline launch and cached session — [UC-01](docs/use-cases/sign-in/use-case.md), [UC-02](docs/use-cases/sign-out/use-case.md), [UC-15](docs/use-cases/offline-reading/use-case.md), [UC-16](docs/use-cases/session-expiry/use-case.md).
- [ ] Sources already present on the chosen backend; no Add feed/onboarding in Version 0 (both Post-Version 0). One-time gesture hint on first populated list; durable Help in Account — [UC-03](docs/use-cases/browse-feed/use-case.md), [UC-18](docs/use-cases/onboarding/use-case.md).
- [ ] Feed with cards, no unread counts, Show read, three reading states (unread/in progress/read); calm "No sources yet" empty state — [UC-03](docs/use-cases/browse-feed/use-case.md), [UC-04](docs/use-cases/show-read/use-case.md), [UC-05](docs/use-cases/read-article/use-case.md), [UC-06](docs/use-cases/mark-unread/use-case.md).
- [ ] Content controls: First X per feed (global default + per-source overrides), Include in Feed, Source view, Feed controls, Source controls — [UC-19](docs/use-cases/feed-content-controls/use-case.md), [UC-20](docs/use-cases/source-view/use-case.md).
- [ ] Swipe left dismiss; swipe right read later; visible star button/menu (future-customisable slots) — [UC-07](docs/use-cases/dismiss-article/use-case.md), [UC-08](docs/use-cases/undo-dismissal/use-case.md), [UC-10](docs/use-cases/star-article/use-case.md), [UC-22](docs/use-cases/read-later/use-case.md).
- [ ] Dismissed hidden from all active lists; Dismissed page with restore — [UC-07](docs/use-cases/dismiss-article/use-case.md), [UC-09](docs/use-cases/dismissed-articles/use-case.md).
- [ ] Later page: Read later + In progress sections; quiet progress/resume; no counts — [UC-22](docs/use-cases/read-later/use-case.md).
- [ ] Favourites page — [UC-11](docs/use-cases/favourites/use-case.md).
- [ ] Reader: resume, quiet progress, word count/reading time, outline, footnote handling, configurable immersive mode — [UC-05](docs/use-cases/read-article/use-case.md), [UC-22](docs/use-cases/read-later/use-case.md), [UC-23](docs/use-cases/reading-display/use-case.md).
- [ ] Reading settings from Account with live preview: presets, text size, spacing, width, accessible font, progress visibility, immersive mode — [UC-23](docs/use-cases/reading-display/use-case.md).

### Post-Version 0

- Add feed quick path + first-run onboarding (Welcome → first feed → success); URL discovery → preview → editable name → add; category picker dropped from quick path — [UC-13](docs/use-cases/add-feed/use-case.md), [UC-18](docs/use-cases/onboarding/use-case.md).
- Full add-feed/feed-settings behind More options, feed editing/management/categories/unsubscribe — [UC-14](docs/use-cases/add-feed-advanced/use-case.md).
- Direct feed filtering: feed-derived per-source options (authors, feed categories/tags, recurring title phrases, link domains, etc.) in plain language with preview — like FreshRSS filter actions but better.
- Customisable swipe action mapping — [UC-17](docs/use-cases/customise-swipe-actions/use-case.md).
- Faceted rule-based content controls and subscription levels ([Content controls](docs/experience/content-controls.md)).
- Separate CalmColumn FreshRSS server-side state/preferences, writes, article content, export, and migration from GReader/plain FreshRSS; authentication/SSO through ClientAuth and the pre-release v1 read-only API (paginated subscriptions, view-filtered sparse summaries, bounded delta sync, conditional reads, and refresh) are implemented.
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
- **Node.js** 26 or newer and **pnpm** 12.29. Install pnpm via [pnpm's installation guide](https://pnpm.io/installation).
- **Tauri 2 system prerequisites** for your OS: [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).
- Optional: Chromium for rendering and reviewing static mocks.

The design corpus and static mocks need no install or build step — open [`mocks/index.html`](mocks/index.html) directly from disk.

### Run the app

From `apps/reader/`:

```sh
pnpm install
pnpm tauri dev
```

`pnpm tauri dev` starts the SvelteKit dev server on port 1420 and opens the Tauri window. Connect offers `FreshRSS (GReader)` (standard GReader API with API-password credentials), `FreshRSS (extension)` (native FreshRSS Form/HTTP browser redirect, direct OIDC/SSO redirect, or no-auth through the FreshRSS extensions: the generic [ClientAuth bridge](backends/implementations/freshrss/extension/README.md) plus the read-only v1 `xExtension-CalmColumn` API (paginated subscriptions, view-filtered sparse summaries, delta sync, conditional reads, and refresh) — both are required for the FreshRSS (extension) service, and the app reports a missing extension early), and `On this device` (provisional username-only local users with isolated data and no server address); saved-account switching/removal and sign-out follow the approved [Auth](docs/foundations/technical/design/auth.md) doc for all three, with per-user Show read preferences stored on device and the active account restored locally on launch. After sign-in the Feed route shows virtualized article cards from the per-account snapshot; a first load with no saved snapshot pulls once automatically for GReader, FreshRSS (extension), and local, saved snapshots restore without fetching, and Refresh remains explicit; debug local builds seed six source feeds and fetch live articles on first load (release local accounts start empty). Reader content, article actions, Later, Favourites, and explicit export are not built yet. Platform secret storage, session-only fallback, and local session storage follow the Auth doc and are detailed in [apps/reader/README.md](apps/reader/README.md). Android debug and signed release APK builds are configured in Tauri; the [Android workflow](.github/workflows/android.yml) builds a debug APK artifact for relevant PRs and `main` pushes, with manual dispatch for debug or release builds.

Useful frontend commands, also from `apps/reader/`:

- `pnpm dev` — SvelteKit/Vite frontend dev server only
- `pnpm test` — Vitest component tests
- `pnpm build` — build the static SPA into `build/`
- `pnpm tauri build` — build a release desktop app bundle

### Checks

From `apps/reader/`:

```sh
pnpm format:check
pnpm lint
pnpm check
pnpm test
pnpm build
```

From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Use `pnpm format` from `apps/reader/` and `cargo fmt --all` from the root to fix formatting. GitHub Actions runs these checks on pull requests and pushes to `main` ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)); docs and mock validation remain manual. See [apps/reader/README.md](apps/reader/README.md) for stack rules and tooling details, [CONTRIBUTING.md](CONTRIBUTING.md) for workflow and contribution standards, and [.agents/conventions/testing.md](.agents/conventions/testing.md) for where checks live.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) for contribution standards, workflow, and the validation checklist, and [AI-assisted PR review and testing](docs/guides/ai-assisted-review-and-testing.md) for the self-review, runtime-verification, pair manual testing, and PR-splitting guide.

## License

CalmColumn is licensed under the GNU General Public License, version 3 or later (GPL-3.0-or-later). See [LICENSE](LICENSE). The FreshRSS extensions in [`backends/implementations/freshrss/extension/`](backends/implementations/freshrss/extension/README.md) are MIT-licensed and each extension directory carries its own license file; their bundled third-party code keeps its own licence notices.

Copyright (C) 2026 CalmColumn contributors.
