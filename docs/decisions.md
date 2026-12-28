# Open questions

This document tracks unresolved questions only. Resolved decisions live in the canonical design, requirements, seam, and implementation docs.

## OQ-18 — OS share target for Add feed

**Proposed for later:** Accept a shared URL from the operating system (mobile share sheet, desktop share/open-with, or deep link) so sharing a link opens Add feed with the address prefilled. Add feed is Post-Version 0; this stays a later Post-Version 0 question, not Version 0.

## OQ-19 — Automatic tagging controls (deferred with tags)

**Deferred:** Tags are removed from Version 0. Automatic-vs-manual tagging, correction/editing, provenance, and rule/tag settings belong to the Post-Version 0 research-first tag direction, not Version 0.

## OQ-20 — Feed management and categories

**Proposed:** Add feed, feed management, and categories are deferred to Post-Version 0. The category picker is removed from the deferred quick path. Version 0 has no category navigation, feed browser, editing, or unsubscribing. Confirm Post-Version 0 category/feed-management scope later.

## OQ-32 — Future content-control priorities

**Directions proposed ([Content controls](experience/content-controls.md)):** Tier 2 feed-derived direct filtering/faceted per-feed rules from feed data (authors, feed categories/tags, recurring title phrases, link domains, length, cadence) with plain-language rules/previews/suggestions — no raw query syntax; Tier 3 subscription levels (batching/digest, quiet, important-only, bookmark-only), mute updates. Direct feed filtering is part of the Post-Version 0 feed-add/content-control work. Choose the next step after first-release review.

## OQ-34 — Sign-in and user switching for future local/self-hosted backends

**Direction:** Every backend has users from the start, including the fully local backend, which must support multiple local users with isolated data, preferences, queues, and sessions. User-switching/sign-in UX and local user provisioning for future fully local and fully self-hosted backends are designed when those backends are in scope. All backends use the approved [Auth seam](foundations/technical/seams/auth.md); no FreshRSS auth assumptions exist in the app.

## OQ-42 — Reading-start and finish detection calibration (important validation)

**Context:** The three-state model relies on start/finish detection; it must feel predictable and trustworthy, not like a hidden rule. Current: in-progress after first meaningful scroll (~one viewport), not open/timer; open/leave at top stays unread/no progress; end or content fitting marks read; manual Mark read/unread overrides; Mark unread clears progress; no percentages/timers/time tracking/hidden monitoring.

**Validation needed:** usability tests for start detection, resume accuracy, completion detection, and comprehension of In progress; keyboard/screen-reader/reduced-motion users. Edge cases: very short/long posts, images/fonts/layout shifts, footnotes/endnotes, tables/code, text-size/width changes, restored scroll (programmatic not false finish/start), keyboard/assistive scrolling, offline, reduced motion. One-viewport value tunable; principle not.

**Proposed validation criteria:** open/close top → unread/no progress; small accidental scroll below threshold no unexpected in-progress (tune); meaningful scroll → in progress/line/Later In progress/stays Feed; reopen in-progress restores without premature read; end → read; short fit → read; manual works; layout shifts/images/footnotes no false completion; keyboard/screen-reader predictable.

**Data basis (open; store signals separately):** store reading signals separate from detection heuristic so heuristic amended without losing state: e.g. last opened/read timestamp, first opened timestamp, progress position/tracker + update time, current state, completion/manual-override source; add signals after validation. Per-user reading-state data used only for resume, ordering (In progress most recently read first), detection; never engagement analytics/recommendations/notifications/behavioural profiling. OQ-42 stays open until validated.

## OQ-43 — Design-system viewer and token pipeline

**Context:** Design tokens are documented in DTCG 2025.10 format under [`foundations/visual/tokens/`](foundations/visual/tokens/README.md) (resolver + base sets) and [`foundations/visual/themes/`](foundations/visual/themes/README.md) (light/dark values); components are documented as design-corpus specs under [`foundations/visual/components/`](foundations/visual/components/README.md). The design corpus is the source of truth; approved designs are implemented in the app. `mocks/mock.css` mirrors token values by hand, and there is no token build pipeline or CI yet. The provisional app stack is Tauri 2 + Rust core + SvelteKit 3/Svelte 5/TypeScript 7.1+ with Vite; static mocks remain hand-authored and openable from disk.

**Open:** how tokens flow to app CSS and mocks (generate CSS from the DTCG resolver/theme files through the Vite build, a sync check against `mock.css`, or manual mirroring), and whether to add a lightweight design-system viewer or component workbench. Wanted: git-friendly, minimal build; mocks stay dependency-free.

**Alternatives:** static docs and mocks only for now (current); a small generator/check for tokens and app CSS; static catalogue pages generated from shared partials; the chosen stack's component workbench after the app exists. Keep the design corpus canonical and framework-agnostic whichever is chosen; decide when token generation enters scope.

## OQ-44 — FreshRSS redirect/SSO access and reader API authentication

**Context:** FreshRSS web access-control modes (Form Authentication, HTTP Authentication including reverse-proxy SSO/OIDC, No Authentication) protect the web interface, while its Google Reader API authenticates every reader API request with a token derived from the per-user API password. A FreshRSS 1.31.0 Docker check confirmed a valid web session cookie gets `401` on reader API endpoints, while API-password client login succeeds; see [Research](research.md#backend-authentication-and-freshrss-access-modes). The approved [Auth seam](foundations/technical/seams/auth.md) says every FreshRSS access-control mode works through the seam.

**Open:** how Version 0 should handle FreshRSS HTTP/OIDC redirect and SSO deployments for reader data.

**Proposed alternatives:** (A) use API-password credentials for reader data in every FreshRSS mode, treating the web access-control mode as backend configuration and recording the limitation; (B) add a validated native web-session/cookie bridge and web-session data path before supporting redirect/SSO; (C) require the optional FreshRSS extension for an API that follows FreshRSS web auth. Also confirm what FreshRSS `none` mode should expose when its API still requires API-password credentials. Decide before finalizing the seam wording and FreshRSS adapter data path.
