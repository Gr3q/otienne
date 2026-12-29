# Open questions

This document tracks unresolved questions only. Resolved decisions live in the canonical design, requirements, technical, and implementation docs.

## OQ-18 — OS share target for Add feed

**Proposed for later:** Accept a shared URL from the operating system (mobile share sheet, desktop share/open-with, or deep link) so sharing a link opens Add feed with the address prefilled. Add feed is Post-Version 0; this stays a later Post-Version 0 question, not Version 0.

## OQ-19 — Automatic tagging controls (deferred with tags)

**Deferred:** Tags are removed from Version 0. Automatic-vs-manual tagging, correction/editing, provenance, and rule/tag settings belong to the Post-Version 0 research-first tag direction, not Version 0.

## OQ-20 — Feed management and categories

**Proposed:** Add feed, feed management, and categories are deferred to Post-Version 0. The category picker is removed from the deferred quick path. Version 0 has no category navigation, feed browser, editing, or unsubscribing. Confirm Post-Version 0 category/feed-management scope later.

## OQ-32 — Future content-control priorities

**Directions proposed ([Content controls](experience/content-controls.md)):** Tier 2 feed-derived direct filtering/faceted per-feed rules from feed data (authors, feed categories/tags, recurring title phrases, link domains, length, cadence) with plain-language rules/previews/suggestions — no raw query syntax; Tier 3 subscription levels (batching/digest, quiet, important-only, bookmark-only), mute updates. Direct feed filtering is part of the Post-Version 0 feed-add/content-control work. Choose the next step after first-release review.

## OQ-34 — Sign-in and user switching for future local/self-hosted backends

**Direction:** Every backend has users from the start, including the fully local backend, which must support multiple local users with isolated data, preferences, queues, and sessions. Local user provisioning/first-user setup and local user-selection sign-in UX for future fully local and fully self-hosted backends are designed when those backends are in scope; saved-account switching for authenticated accounts follows the approved [Auth](foundations/technical/design/auth.md) doc. No FreshRSS auth assumptions exist in the app.

## OQ-42 — Reading-start and finish detection calibration (important validation)

**Context:** The three-state model relies on start/finish detection; it must feel predictable and trustworthy, not like a hidden rule. Current: in-progress after first meaningful scroll (~one viewport), not open/timer; open/leave at top stays unread/no progress; end or content fitting marks read; manual Mark read/unread overrides; Mark unread clears progress; no percentages/timers/time tracking/hidden monitoring.

**Validation needed:** usability tests for start detection, resume accuracy, completion detection, and comprehension of In progress; keyboard/screen-reader/reduced-motion users. Edge cases: very short/long posts, images/fonts/layout shifts, footnotes/endnotes, tables/code, text-size/width changes, restored scroll (programmatic not false finish/start), keyboard/assistive scrolling, offline, reduced motion. One-viewport value tunable; principle not.

**Proposed validation criteria:** open/close top → unread/no progress; small accidental scroll below threshold no unexpected in-progress (tune); meaningful scroll → in progress/line/Later In progress/stays Feed; reopen in-progress restores without premature read; end → read; short fit → read; manual works; layout shifts/images/footnotes no false completion; keyboard/screen-reader predictable.

**Data basis (open; store signals separately):** store reading signals separate from detection heuristic so heuristic amended without losing state: e.g. last opened/read timestamp, first opened timestamp, progress position/tracker + update time, current state, completion/manual-override source; add signals after validation. Per-user reading-state data used only for resume, ordering (In progress most recently read first), detection; never engagement analytics/recommendations/notifications/behavioural profiling. OQ-42 stays open until validated.

## OQ-43 — Design-system viewer and token pipeline

**Context:** Design tokens are documented in DTCG 2025.10 format under [`foundations/visual/tokens/`](foundations/visual/tokens/README.md) (resolver + base sets) and [`foundations/visual/themes/`](foundations/visual/themes/README.md) (light/dark values); components are documented as design-corpus specs under [`foundations/visual/components/`](foundations/visual/components/README.md). The design corpus is the source of truth; approved designs are implemented in the app. The app generates its Tailwind v4 theme from the DTCG resolver and theme files via Terrazzo (`apps/reader/terrazzo.config.ts`); `mocks/mock.css` still mirrors token values by hand. The app also has an unlinked `/components` internal preview route for the implemented design-system UI components and composed blocks; it is not a product screen. Static mocks remain hand-authored and openable from disk.

**Open:** whether to add a sync check between `mocks/mock.css` and the DTCG tokens, and whether the unlinked `/components` route remains an internal preview or evolves into the lightweight design-system viewer or component workbench. Wanted: git-friendly, minimal build; mocks stay dependency-free.

**Alternatives:** current app Terrazzo output + hand-mirrored mocks; a mock sync check or generated mock variables; static catalogue pages generated from shared partials; the chosen stack's component workbench after the app exists. Keep the design corpus canonical and framework-agnostic whichever is chosen.
