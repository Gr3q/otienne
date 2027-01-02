# AGENTS.md — CalmColumn repository

## What this repository is

CalmColumn is an implementation-phase project for a calm, mobile-first feed reader experience, building **Version 0**.
The current context is Version 0 with the **GReader** backend exposed through **FreshRSS (GReader)** (`freshrss-greader`) with API-password sign-in, the **FreshRSS extension** backend exposed through **FreshRSS (extension)** (`freshrss-extension`) using the PHP extensions in `backends/implementations/freshrss/extension` (the generic ClientAuth bridge for native FreshRSS Form/HTTP/direct OIDC/no-auth sign-in and `xExtension-CalmColumn`, which implements the pre-release v1 read-only API: paginated sources, view-filtered sparse summaries, bounded delta sync, conditional reads, and refresh) with its Rust auth provider in `backends/implementations/freshrss/auth` and feed adapter in `backends/implementations/freshrss/adapter`, and the fully local backend exposed as **On this device** (`local`) with provisional username-only local user sign-in (no password) and isolated per-user data (Version 0 local has no Add feed flow; the CalmColumn FreshRSS extension's full CalmColumn HTTP backend (server-side state/preferences) and migration from GReader remain deferred), and the approved Auth and Backend docs; the design corpus defines the Version 0 user experience, the [Auth](docs/foundations/technical/design/auth.md) doc covers connection, sign-in, and session ownership, and the [Backend](docs/foundations/technical/design/backend.md) doc covers capabilities and ownership.

- **Phase:** Implementation — Version 0 in preparation. This repository contains the Version 0 product and UX design documents, the approved Auth and Backend docs and their contract material, static UI mocks, and the implementation structure as work begins.
- **Stack:** Tauri 2 shell with a Rust core, SvelteKit 3 client-only SPA with Svelte 5, Tailwind CSS 4, and TypeScript 7.1 or newer; Terrazzo for DTCG token output, class-variance-authority and tailwind-merge for component variants, Floating UI for anchored tooltip positioning, Iconify for Tailwind CSS with Phosphor Icons, Zod for runtime boundary validation; pnpm, Oxlint (`tsrs`), svelte-check, Prettier, Vitest + Testing Library, and Rust workspace lints. Rules and checks live in [apps/reader/README.md](apps/reader/README.md). Do not change stack, framework, package manager, TypeScript version, or tooling without confirming direction with the user. Design docs stay stack-agnostic.
- **Only the approved Auth and Backend technical docs exist.** Do not add other technical architecture documents beyond `docs/foundations/technical/design/auth.md` and `backend.md`. They set future-facing direction and are added only when accepted; any new one must be checked against the ethos. Implementation folders are `contracts/` (conformance material and the OpenAPI-compatible HTTP wire contract), `backends/`, and `apps/reader/`. The reader app has tooling, typed translations, design-system UI components and composed blocks with tests, a saved-account auth UI flow (including system-browser redirect handoff via deep link and session-expiry reauthentication), a read-only Feed page with virtualized article cards backed by cached/local snapshots, and a Rust core with an auth coordinator, backend coordinator/readers, GReader auth provider/runtime and adapter, FreshRSS extension auth provider/adapter, and local username auth provider/adapter behind thin Tauri commands. Non-secret saved-account metadata (including stored-access status), active-account selection, per-user local preferences, per-account feed snapshots, adapter/source fetch state, and pending secret-cleanup entries persist in local SQLite with `refinery` migrations; provider credentials and token-only session material use injected platform OS secure storage where available (session-only otherwise; iOS device-only keychain; Android vault excluded from backup). Restore/validation, storage fallback, pending cleanup, and removal snapshot scrubbing follow the approved [Auth](docs/foundations/technical/design/auth.md) doc; implementation architecture, platform storage details, and checks live in [apps/reader/README.md](apps/reader/README.md). The Feed read path is implemented for the local, GReader, and FreshRSS extension backends; reader content, article state actions, controls, and explicit export are not built yet.
- **Keep design and implementation in sync.** Version 0 behavior is defined by the design corpus; when behavior changes, update the affected docs, mocks, and open questions together.

## Implementation stack and rules

- **Native shell:** Tauri 2 for desktop and mobile. The Tauri command layer is a thin bridge; auth, backend adapters, storage, and native HTTP/cookies belong in Rust core crates without Tauri types. Only the app shell crate depends on Tauri.
- **Rust:** edition 2024 in the root Cargo workspace. Crates inherit `[lints] workspace = true`: compiler `warnings = "deny"`, Clippy `all = "deny"` and `pedantic = "deny"` (the maintainer's rust-book rules plus Clippy's recommended group). Run `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
- **Client UI:** SvelteKit 3 as a static client-only SPA (`adapter-static` with `index.html` fallback; root layout `ssr = false`), Svelte 5 with runes, Tailwind CSS 4, and TypeScript. No SSR, server routes, form actions, endpoints, or service worker. The reader is a native app, not a PWA/web target.
- **Component boundary:** reusable Svelte components accept props and callbacks and never import `@tauri-apps/*` or `$app/*`. Route files and a thin client platform layer wire Tauri commands and navigation. Component variants use class-variance-authority and tailwind-merge; icon-button tooltips use Floating UI for anchored positioning; icons use Iconify for Tailwind CSS with Phosphor Icons; component tests use Vitest and Testing Library for Svelte.
- **Styling and tokens:** Tailwind CSS 4 CSS-first theme is generated from the DTCG resolver and themes via Terrazzo; generated CSS and tailwind-merge token lists are ignored and refreshed by package scripts. Base styles in `src/app.css` align with the mocks' global base reset.
- **TypeScript 7.1 or newer:** minimum 7.1; `typescript` is declared `^7.1.2` and `pnpm-workspace.yaml` overrides reject older versions (the lockfile currently resolves 7.1.2). `svelte-check` uses `@sveltejs/ts-content-mapper` for TypeScript 7 content mapping. No TypeScript 6 or earlier, no tsconfig options removed in TypeScript 7, and no separate TypeScript toolchain.
- **Linting and formatting:** apps/reader uses Oxlint with the type-aware `tsrs` backend (correctness, suspicious, pedantic, perf, style as errors), Prettier with `prettier-plugin-svelte`, and pnpm. Do not add ESLint/typescript-eslint (its current parser peer range excludes TypeScript 7.1 and newer).
- **Backends:** the Version 0 GReader auth provider is the Tauri-free `calmcolumn-greader-auth` crate in `backends/implementations/greader/auth`, separate from the Backend adapter `calmcolumn-greader-adapter` in `backends/implementations/greader/adapter` (feed read path); the private `calmcolumn-greader-runtime` in `backends/implementations/greader/runtime` wraps `greader_api` and exposes auth control to the provider and data-only calls to the adapter. The FreshRSS auth provider is the Tauri-free `calmcolumn-freshrss-auth` crate in `backends/implementations/freshrss/auth` with the generic PHP `xExtension-ClientAuth` bridge extension in `backends/implementations/freshrss/extension`; the separate `xExtension-CalmColumn` extension implements the pre-release v1 read-only HTTP backend subset (service/capabilities, paginated subscriptions, view-filtered sparse article summaries, bounded delta sync, conditional reads, explicit refresh) and `calmcolumn-freshrss-adapter` consumes it through the shared `calmcolumn-http` crate's typed client generated from the OpenAPI contract near `contracts/backend/openapi` (staleness checked in CI) behind a handwritten capability/delta/idempotency client; full server-side state/preferences and migration from GReader/plain FreshRSS remain deferred. `FreshRSS (extension)` requires both `xExtension-ClientAuth` and `xExtension-CalmColumn`; preferences remain device-local until server-side preference and state writes ship, while the Connect help keeps the all-server target copy; missing required extensions produce early errors naming the extension to install and enable. FreshRSS extensions in `extension/` are MIT-licensed. The local auth provider is the Tauri-free `calmcolumn-local-auth` crate in `backends/implementations/local/auth`, with the feed read adapter in `backends/implementations/local/adapter`. Future backend implementations keep their own tooling until chosen.
- **Design corpus:** stays stack-agnostic; DTCG tokens flow to app CSS via Terrazzo, tracked in [OQ-43](docs/decisions.md). Static mocks remain hand-authored and openable from disk with no build step.

## Grounding in real docs and standard implementations

Mandatory for every implementation task.

- **Read the official docs for our version before writing integration code.** Verify APIs, config options, and conventions against the library/framework's official documentation (versioned docs site, official README/guides/manual); docs for the same major version as the project are fine. Fall back to installed source/types (`node_modules`, Cargo registry cache, `cargo doc`) only when the official docs do not cover the API or differ from our version. Never write an API from memory or model priors. If docs cannot be checked, say so explicitly and do not present the result as verified.
- **Search for standard implementations before writing custom code.** For a standard need (HTTP/auth flows, cookies, URL/HTML/feed parsing, serialization, storage, tests, build/tooling config, Svelte/Tauri integration), check features already provided by existing dependencies, framework/platform built-ins, and maintained crates.io/Cargo or npm/pnpm packages. Use the established documented implementation when it fits the stack and constraints; do not invent a helper for something the ecosystem or standard library already solves. Tests and tooling count too; see [Lean on existing tools](.agents/conventions/maintenance.md#lean-on-existing-tools).
- **Prefer open standards.** For formats, protocols, data models, storage, and integrations, use established open standards and standard formats/APIs wherever possible instead of custom or vendor-specific ones. Deviate only when a standard does not fit for a concrete reason, and state that reason.
- **Flag compatibility mismatches instead of rejecting them.** Check whether a package or pattern supports the pinned toolchain (Tauri 2, Svelte 5/SvelteKit 3, TypeScript 7.1+, pnpm, Rust edition 2024, workspace lints). If it does not, raise the mismatch with the user; do not silently discard an otherwise suitable option or work around it. Any new dependency still needs a reason per `maintenance.md`.

## Conventions — MANDATORY READ-GATE

**STOP. This is a hard precondition, not a suggestion.** Before your **first edit or write** to a file in this repo (or your first PR/issue action), you **MUST** have opened (with the Read tool) every convention in `.agents/conventions/` that maps to that file. Reading `AGENTS.md` is **not** a substitute for reading the convention file itself — the summaries below are pointers, not the content.

If you are about to edit a matching file and have **not** read its convention in this session: **stop, read it in full, then edit.** Do not rely on prior knowledge or on these one-line summaries.

| If you touch… | You MUST have read first |
| --- | --- |
| **anything** — always, before any other convention | [maintenance.md](.agents/conventions/maintenance.md) |
| any `.ts` or `.svelte` file | [typescript.md](.agents/conventions/typescript.md) |
| any styling, Tailwind, or `.css` change | [styling.md](.agents/conventions/styling.md) |
| Tailwind, Svelte transitions, jsdom tests, icons, or generated tokens | [gotchas.md](.agents/conventions/gotchas.md) |
| any mock page, `mocks/mock.css`, or `mocks/index.html` | [testing.md](.agents/conventions/testing.md) |
| adding or changing a check, validation process, or behaviour that needs verification | [maintenance.md](.agents/conventions/maintenance.md), then [testing.md](.agents/conventions/testing.md) |
| creating or updating a PR | [conventional-commits.md](.agents/conventions/conventional-commits.md) |

One-line summaries of what each covers (pointers only — read the file):

- **maintenance.md** — read always: checks guide or block; types first; no ritual-based programming; guards only where drift is silent/costly/likely; migrations get a guard; understand before you change; every suppression says why; solve today's problem; lean on existing tools and dependencies before writing custom code; structure follows the design and roadmap.
- **typescript.md** — interfaces over types; no casts, `any`, or non-null assertions; avoid default exports and export related types beside their constructs; early guards; independent declarations; blank lines around multiline statements; arrow functions for helpers.
- **styling.md** — Tailwind utilities over custom CSS; token-backed canonical classes; `cn`/CVA only; icons through the registry; reduced motion; generated token files stay untouched.
- **gotchas.md** — Svelte WAAPI reduced motion, jsdom `Element.animate`, headless hover media, Tailwind canonical-class warnings, generated Tailwind files, Iconify masks, tooltip descriptions.
- **testing.md** — check order for docs and mocks, fallback reasons, where checks live, no coverage targets, UI matches the design corpus.
- **conventional-commits.md** — PR titles use Conventional Commits; `feat`/`fix` only for user-facing changes.

The design rules and validation checklist in this file still apply alongside these conventions.

## Direction (user-set, highest priority)

1. **Calm reading experience** — quiet, predictable, no guilt mechanics.
2. **User choice over shown content** — dismiss, read later, star, show read, read progress, first X per feed, source visibility, and future curation rules. The reader decides what appears.
3. **Excellent onboarding (presentation)** — first-run and first-feed experience should feel calm, visual, effortless, and respectful; never a mandatory marketing carousel or a wall of settings.
4. **Mobile-friendly UI with swipes and gestures** — every gesture has a visible button/menu and keyboard/assistive alternative.
5. **Backend and auth encapsulated behind approved docs** — the app is backend-agnostic. Version 0 exposes the GReader backend through the FreshRSS (GReader) service representation (FreshRSS works through its standard GReader API; further GReader-compatible representations are added only after testing), the FreshRSS extension backend through FreshRSS (extension) (native FreshRSS Form/HTTP auth, direct OIDC/SSO redirect, or no-auth through the generic ClientAuth bridge; separate CalmColumn FreshRSS extension (pre-release v1 read-only API implemented: paginated sources, view-filtered sparse summaries, bounded delta sync, conditional reads, refresh; full server-side state/preferences and migration deferred), and the fully local backend through On this device (provisional username-only local users; no Add feed flow yet); future fully self-hosted backends follow the same approved behavior. Every backend has users from the start, just like GReader/FreshRSS servers. Connection, sign-in, session, and sign-out follow the [Auth](docs/foundations/technical/design/auth.md) doc; reader data and capabilities follow the [Backend](docs/foundations/technical/design/backend.md) doc. Backend and auth design do not drive UX features.

## Non-negotiable product rules

- **No unread counts shown to the reader.** No numeric unread badges, counts, counters, or guilt copy in any screen, state, mock, label, title, or other user-facing surface. Do not introduce a count disguised as "hidden items". Internal storage/use of counts (for example sync metadata or cached values) is allowed when useful; counts must never be displayed or required as a UX/contract foundation.
- **Dismissed is a distinct state from reading progress, starred, and read later.** Dismissing does not mark read, unstar, or un-defer. Dismissed articles never appear in Feed, Later, Favourites, or Source views; the Dismissed page is the only place they appear.
- **Read later is an explicit state, not unread.** Deferring removes an article from the main Feed only and adds it to Later; it remains in Source and Favourites where eligible. The Later page has explicit **Read later** and **In progress** sections. Do not use unread as a read-later proxy.
- **Reading has three states: unread, in progress, read (finished).** The first user-driven scroll (any actual scroll movement by the reader) moves unread to in progress; non-user-driven movement (restore, anchor/footnote jumps, layout shifts, resize, programmatic scroll) does not start or finish, and keyboard/assistive scrolling counts; opening and leaving at the top leaves it unread. In-progress articles stay in Feed and other lists until finished. Reaching the end (or content fitting without scrolling) marks read; manual Mark as read / Mark as unread is available. Mark as unread clears saved progress.
- **Reading progress is quiet state, not pressure.** Remember reading position to resume; show a quiet progress indicator on started items only, with no percentages, timers, completion streaks, or notifications. Progress is deterministic personal state, never used for recommendations, ranking, notifications, or engagement optimisation. Word count and estimated reading time are quiet reading metadata — never countdowns, time-left pressure, goals, streaks, or reading statistics.
- **Tags are not part of the initial design.** Tags and auto-tagging are removed from the initial design; no tag chips, Tag views, Tags sheet, or tag editing appear until a research-backed direction exists.
- **Reading settings belong to the reader.** Typography, spacing, width, accessible type/spacing presets, progress visibility, and immersive tap-to-toggle mode live in Account → Reading settings with a live preview. Reader features must respect user settings, system scaling, contrast, and reduced motion.
- **Read state, reading progress, read later, starred, and dismissed are independent.** Preserve state on restore/dismiss/defer; no accidental side effects.
- **State is durable, per-user, and sync-aware.** All stateful features, including reading state, reading position, read-later, starred, and dismissed, are scoped to the signed-in user and must not rely on browser-only state as the only store. Preferences sync across sessions/devices when the Backend docs provide server-side user preferences; otherwise they are persisted locally per user on the device. Article state follows the approved Backend docs; authentication and sessions follow the approved Auth docs. See [technical docs](docs/foundations/technical/design/README.md).
- **Privacy is a core promise.** No tracking, no ads, no engagement optimisation, and no behavioural profiling. Feeds, reading state, and progress stay with the reader's chosen backend. Uphold this promise through behaviour, not privacy marketing copy. External article sharing is later scope; social feeds, comments, and shared discovery are non-goals.
- **Every swipe action has a non-gesture equivalent.**
- **State changes never shift layout.** Pending, selected, status, helper, and error feedback update in place or within reserved space; cards, rows, and controls keep stable dimensions unless the reader explicitly expands/collapses content or removes an item.
- **No dark patterns, no forced onboarding, no forced personalization.**
- **No notifications of any kind.** No push, local, OS, badge, email, or in-app alerts, and no notification settings. Nothing pulls the reader back to the app.
- **No automation over the reader's feed or attention.** The app never decides on its own to refresh, notify, rank, hide, remove, reorder, mark, or alter content or attention. Every change comes from an explicit reader action or a deterministic consequence of one. Invisible infrastructure — state and preference sync, reading-position persistence, offline queued-action replay, following the OS theme in System mode, and scroll-based loading — is not feed/attention automation and must never make autonomous content decisions.
- **No automatic content refresh; restore the feed as you left it.** Opening or resuming with a saved snapshot restores the same cards, order, filters, scroll position, and states. No fetching, inserting, removing, or reordering of a saved feed on launch, resume, reconnect, or in the background, and no freshness cue. Only explicit reader refresh (Refresh control, pull-to-refresh, or keyboard shortcut) fetches new content once a snapshot exists; a first Feed load with no local snapshot fetches once automatically to establish it, and a failed initial pull shows the error state with Try again. State changes from another device may reconcile quietly but never fetch new content.
- **Research-backed.** Every UX, visual-design, and technical-architecture choice must be backed by real research or verified evidence. Record sources and implications in the domain research docs beside the docs they support — `docs/ethos/research.md`, `docs/foundations/visual/research.md`, `docs/experience/research/`, and `docs/foundations/technical/research/` (see [research and evidence](docs/README.md#research-and-evidence)); never rely on memory or unverified claims. If research contradicts a proposal or its assumptions, raise it and discuss it — it may point to a better approach.

## Repository conventions

### IDs

Never renumber existing IDs. Add new ones at the end of their sequence:

| Prefix | Meaning | Source of truth |
| --- | --- | --- |
| `FEED`, `DISM`, `FAV`, `READ`, `LATER`, `ADD`, `ONB`, `CUR`, `GEST`, `AUTH`, `A11Y`, `PLAT` | Requirement groups | `docs/requirements.md` |
| `VIS` | Visual-design requirements (platform-agnostic) | `docs/foundations/visual/design-system.md` |
| `UC-xx` | Use cases | `docs/use-cases/*/use-case.md` |
| `Jx` | User journeys | `docs/use-cases/*/journeys/*.md` |
| `F-xx` | User flows | `docs/use-cases/*/flows/*.md` (cross-cutting flows under `docs/use-cases/cross-cutting/flows/`) |
| `S-xx` | Screens | `docs/experience/screen-specs.md` |
| `M-xx` | UI mocks | Use-case, journey, and component-state mock pages; index in `mocks/README.md` |
| `OQ-xx` | Open questions | `docs/decisions.md` |

### Keeping design in sync

When changing behavior, update every affected document and mock together. Documents are ordered by dependency, not numbered; start at [`docs/README.md`](docs/README.md).

- `docs/ethos/app-purpose.md` — purpose, principles, and why CalmColumn exists
- `docs/ethos/ux-philosophy.md` — UX principles
- `docs/foundations/visual/ethos.md` — visual ethos/character
- `docs/foundations/visual/design-system.md` — colour, themes, typography, spacing, motion, visual states
- `docs/foundations/visual/themes/`, `tokens/`, `components/` — formal theme values, token roles, component states when defined
- `docs/foundations/technical/ethos.md` — technical ethos
- `docs/foundations/technical/design/` — `auth.md` and `backend.md` are approved (only change when confirmed)
- `docs/use-cases/README.md` and use-case folders — relevant `use-case.md`, `journeys/` (including step mocks), `flows/`, `mocks.md`, `mocks.html`; cross-cutting flows under `use-cases/cross-cutting/flows/`
- `docs/experience/interaction-spec.md` — gestures, states, feedback, copy, accessibility
- `docs/experience/screen-specs.md` — affected screen layouts/states
- `docs/experience/onboarding.md` — onboarding behavior if first-run/first-feed changes
- `docs/experience/content-controls.md` — controls/precedence if shown-content rules change
- `docs/requirements.md` — requirements, acceptance criteria, traceability, scope, assumptions
- Research and evidence lives beside its domain: `docs/ethos/research.md` (product/UX sources and implications), `docs/foundations/visual/research.md` (visual/reading-surface research), `docs/experience/research/` (triage/onboarding/reading-state evidence and reading-state report), and `docs/foundations/technical/research/` (backend/auth/storage/API/deadlock and engineering research; implementation reports are evidence and proposals, not approved design direction); every UX, visual, and technical choice must be traceable to evidence or explicitly flagged as unvalidated
- `docs/decisions.md` — unresolved open questions only; resolved decisions live in the canonical docs
- `docs/glossary.md` — vocabulary
- `mocks/index.html` + `mocks/README.md` + `mocks/mock.css` — mock directory, index/checklist, shared local styles
- `README.md` — overview, scope, and entry points

Do not leave contradictory statements across docs. If a decision is unknown, add an **OQ** rather than silently choosing.

### Language and tone

- **UI copy needs genuine UX intent — otherwise do not add it.** Add text to a design, mock, or screen only when the reader needs it: labeling a control, feedback or an error, explaining a choice/state, required accessibility or safety information, or explicit user request. Do not add supporting sentences, helper copy, empty-state copy, marketing claims, privacy promises, roadmap notes, backend details, implementation details, or design rationale. If a string is unnecessary or unclear, remove it instead of rewording it. The default is no extra copy.
- Write what **is currently designed**, not how it evolved.
- Use calm, plain language. Prefer "new", "saved", "not read yet" over guilt-laden "unread backlog" wording in reader-facing copy. (The word "unread" is fine in internal spec text and state names.)
- No technical implementation language in design docs: no stack, framework, library, database, API endpoint, or server-code choices. Do not caveat features with "if the backend supports it" — design the app experience we need first; implementation choices belong in code and implementation docs. The approved Auth and Backend docs (`docs/foundations/technical/design/auth.md`, `backend.md`) are the exception for capabilities and ownership (still no stack or API choices). Mentioning FreshRSS/SSO as product context is fine.
- Keep copy proposals in quotes; add screen copy tables where relevant.
- Include accessibility implications for every interaction or state.

### Mocks

- `mocks/index.html` is the **mock directory and legend**. Each use-case page (`docs/use-cases/<use-case>/mocks.html`) owns its `M-xx` frames; each journey page (`docs/use-cases/<use-case>/journeys/<journey>-mocks.html`) has one step frame per journey step (`M-35+`); the component state page (`docs/foundations/visual/components/mocks.html`) owns the component/block state boards (`M-95+`). Shared local styles live in `mocks/mock.css`; pages use inline SVG sprites and local CSS only — no external fonts, scripts, images, CDNs, or build step. Keep every page openable directly from disk.
- Each use-case or journey mock is a 390px-ish phone frame in a `<figure class="mock">` with an `M-xx` ID, an anchor `id="M-xx"`, and an annotation caption. Component state boards use wider `<figure class="mock board">` specimen boards in the same page; the same ID, anchor, and caption rules apply.
- Shared frames get one canonical owning use case, journey, or component-state page; other pages link to the owning page/anchor rather than duplicating frame markup. Journey step frames are dedicated storyboard mocks. Empty, loading, and error states of a block live in that block's state board, not as standalone mock components.
- Add the mock to the index in `mocks/README.md`, link its component/block specification where one exists, and reference it from `docs/experience/screen-specs.md` and, where relevant, the owning use case's `mocks.md`.
- If you change a visual pattern used by multiple mocks, update `mocks/mock.css` and all relevant mocks for consistency.
- Verify the HTML parses cleanly (no mismatched tags), internal links resolve, and, if chromium is available, render a screenshot to check clipping/overflow.
- Static mocks are Version 0 design references. If behavior differs from the mock, update the mock or call it out in the caption/open questions.

### Research

- Cite sources for every external claim and design choice across UX, visual design, and technical architecture; put references and implications in the domain research doc beside the docs they support (`docs/ethos/research.md`, `docs/foundations/visual/research.md`, `docs/experience/research/`, `docs/foundations/technical/research/`). Detailed implementation research reports live in `docs/foundations/technical/research/` and `docs/experience/research/` as evidence and proposals, not approved design direction.
- Clearly separate observed research from our proposal.
- Do not claim an external product/backend capability without checking its docs/source.
- If evidence contradicts a proposal or its assumptions, stop and raise it for discussion instead of quietly working around it.

### Skills

- Project skills live in the repo under `.agents/skills/` (discovered by OpenCode); do not install project skills in global OpenCode config.
- `mr-review` lives in `.agents/skills/mr-review/` with CalmColumn's project profile in `.agents/mr-review/profile.md`.

## Workflow for agents

1. Read the conventions required by the read-gate, then `README.md`, `docs/README.md`, `docs/ethos/app-purpose.md`, `docs/ethos/ux-philosophy.md`, `docs/foundations/visual/ethos.md`, `docs/foundations/visual/design-system.md`, `docs/foundations/technical/ethos.md`, `docs/foundations/technical/design/README.md`, `docs/use-cases/README.md`, `docs/experience/interaction-spec.md`, `docs/requirements.md`, and `docs/decisions.md`.
2. Understand the requested change and its impact across the design corpus and implementation; for implementation work, confirm APIs against installed docs/types and check Cargo/npm for standard implementations before writing custom code.
3. Update docs, mocks, implementation, tests, and open questions consistently (see checklist above).
4. Validate: cross-references, no unread counts added, HTML parse check, optional chromium render check, implementation checks when code exists, `git diff` review.
5. Commit with a clear message and report what changed plus any unresolved OQs.

## Review state

The user reviews designs asynchronously. When something needs a decision, add an OQ with a recommended proposal and alternatives rather than blocking small progress. Version 0 implementation proceeds against the current design corpus; when implementation changes behavior, update the affected design docs and mocks. For self-review, runtime verification, pair manual testing, and splitting large branches, follow the [AI-assisted PR review and testing](docs/guides/ai-assisted-review-and-testing.md) guide.
