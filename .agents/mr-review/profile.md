# mr-review profile: Otienne

## platform

- Local git repo; no remote configured. Default base ref is `main`; use an explicit commit/ref when provided.
- **Current branch:** inspect `git diff <base>...HEAD` and `git log <base>..HEAD --oneline` (if on `main`, review the latest commits against the base the user names).
- **MR URL or ID:** no remote yet; ask for the local git range instead.
- **Noise files:** none — docs and mocks are hand-authored source, not generated output.
- **Easy fixes:** local review only; no suggestion blocks yet.

## conventions

- Read `AGENTS.md` first: implementation-phase rules, non-negotiable product rules, design-sync checklist, mock rules, language/tone, research requirement. Follow the read-gate: read `.agents/conventions/maintenance.md` always, `.agents/conventions/testing.md` for mock/check work, and `.agents/conventions/conventional-commits.md` for PR titles.
- Start at `docs/README.md`; read the affected docs and mocks before judging a change.
- Check `docs/decisions.md` (open OQs), `docs/requirements.md` traceability, `docs/research.md` sources, and the relevant use-case/journey/screen docs before claiming something is missing or contradictory.
- Mocks: index/checklist in `mocks/README.md`; shared styles in `mocks/mock.css`; canonical frames owned by use cases, journey step frames in storyboards.
- Use `grep` and file reads for docs and static HTML; once application code exists, use code exploration tools where available.
- There is no CI or committed validation script yet; run the checks in `runtime` when relevant.
- `docs/foundations/technical/ethos.md` is the engineering direction. The repo is in the implementation phase for Version 0; the provisional stack is Tauri 2/Rust core + SvelteKit 3/Svelte 5/TypeScript 7.1+, with rules in `apps/reader/README.md`.

## constraints

- Implementation phase, Version 0 in preparation. Provisional stack: Tauri 2 + Rust core, SvelteKit 3 client-only SPA + Svelte 5, TypeScript 7.1 or newer, pnpm/Oxlint (`tsrs`)/Prettier; Rust Clippy `all` + `pedantic` denied. Do not change stack, framework, TypeScript version, or add technical seams beyond the approved [Auth](../../docs/foundations/technical/seams/auth.md) and [Backend](../../docs/foundations/technical/seams/backend.md) seams without explicit direction. Components take props and never import `@tauri-apps/*` or `$app/*`; Rust crates do not depend on Tauri except the app shell. No reader auth, screens, or product logic until authentication is established.
- Product rules in `AGENTS.md`: no unread counts anywhere; Dismissed independent and only on Dismissed page; Read later explicit; three reading states; quiet progress; tags deferred; no notifications; no automatic refresh; privacy by design; every swipe has a non-gesture equivalent; state per-user durable/sync-aware.
- No technical implementation language in design docs (except the approved Auth and Backend seam capability/ownership boundaries).
- Each list has its own Show read default; First X per feed caps Feed only; Include in Feed excludes Feed only; Source view shows all eligible.
- Mocks are static local HTML/CSS with inline SVG only: no external fonts, scripts, images, CDNs, or build step; every page opens from disk.
- Existing IDs are never renumbered or reused; new IDs append.
- No contradictory statements across docs; unknown decisions become an OQ with a proposal and alternatives, not a silent choice.

## lenses

- **UI:** on for screens, interactions, copy, mocks, or visual tokens. Compare against `docs/foundations/visual/design-system.md`, `docs/experience/screen-specs.md`, `docs/experience/interaction-spec.md`, and the relevant mock page. Check light/dark parity and non-colour state cues.
- **Accessibility:** always for UI: visible controls/menus for gestures, 44px targets, keyboard/focus alternatives, accessible labels, reduced motion, AA contrast, non-colour cues, 200% scaling without clipping in specs.
- **Security & privacy:** on. Copy/flows must preserve privacy (no tracking, ads, engagement optimisation, or behavioural profiling; feeds/state stay with chosen backend); mocks must not add external network assets; research claims cite real sources; no invented backend capabilities.
- **Docs coherence:** behaviour changes update every affected doc and mock together; IDs, traceability, copy, and cross-links stay consistent across requirements, decisions, screen specs, interaction spec, onboarding/content-controls, use cases, journeys, flows, and mocks.
- **Author experience:** off — there are no content authors yet.

## ground

- `docs/research.md` sources and implications; external claims must be verifiable, and backend capability claims checked against their docs/source.
- `docs/foundations/technical/seams/auth.md` for connection/sign-in/session boundaries and `docs/foundations/technical/seams/backend.md` for capability/ownership; no live backend, staging, or production system exists yet.
- Mock HTML/CSS and any application code are local artifacts; render mocks locally and run code checks locally when code exists.

## runtime

- Static mock pages open directly from disk; docs/mocks have no build step. When app code/tooling changes, run its documented checks: in `apps/reader/`, `pnpm lint`, `pnpm check`, `pnpm format:check`; at the root, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
- When a mock or mock CSS changes: check HTML parses (tag balance), internal links and anchors resolve, every `M-xx` frame is unique and indexed in `mocks/README.md`, no external `src`/`href`, and no unread-count copy. Use Python standard library or browser tools already available; do not add build tooling.
- Render affected mock page(s) with Chromium headless at phone width (~390–460px) and check clipping/overflow. For shared CSS/token changes, check the mock directory, a dark-theme preview, and representative use-case/journey pages. Check light/dark parity.
- No network calls or state writes.
- If Chromium is unavailable, say so; never claim a visual check you did not run.

## out-of-scope

- Stack/architecture choices not explicitly part of the change, performance/bundle claims without measurements, and Version 0 scope expansions outside the design corpus.
- Post-Version 0 deferred Add feed/onboarding/OPML/tags work unless the review touches it.
- Broad rewrites or design-taste changes not backed by the design corpus/research.
- MR size and sequencing.
