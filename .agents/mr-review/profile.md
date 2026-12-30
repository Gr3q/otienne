# mr-review profile: Otium

## platform

- Git repository hosted on GitHub (`origin`, `Gr3q/otium`); `gh` CLI is authenticated. Merge is squash-merge; PR titles follow Conventional Commits, with `feat`/`fix` only for user-facing changes (see `CONTRIBUTING.md` and `.agents/conventions/conventional-commits.md`).
- CI (`.github/workflows/ci.yml`) runs the documented reader and Rust checks on pull requests; docs and mock validation remain manual. Read what the author says they ran and what changed.
- **PR URL or number:** inspect with `gh pr view <number> --comments` and `gh pr diff <number>`; fetch the head and base commits to read full files without switching branches. Search issues and PRs with `gh issue list` / `gh pr list`.
- **Current branch:** default base ref is `main`. Inspect `git diff <base>...HEAD` and `git log <base>..HEAD --oneline`. On `main`, review either uncommitted work against `HEAD` (`git diff HEAD` plus untracked files) or the commits the user names.
- **Noise files:** skip gitignored generated/build output: `apps/reader/src/lib/styles/tokens.generated.css` (built by `pnpm tokens` from the DTCG tokens), `apps/reader/build/`, `.svelte-kit/`, `apps/reader/src-tauri/target/`, and root `target/`. Treat lockfile changes (`apps/reader/pnpm-lock.yaml`, `Cargo.lock`) as dependency-change context, not line-by-line review. Docs, mocks, generated-token source config, and source code are hand-authored.
- **Easy fixes:** no suggestion-block workflow is established yet; write proposed comments so they stand alone for the author to apply locally.

## conventions

- Read `CONTRIBUTING.md` and `AGENTS.md` first. `CONTRIBUTING.md` sets contribution standards: understand your change, fit Version 0, evidence for claims, design review for features/UX changes, AI-assisted contributions judged as the author's own, squash-merged PRs. `AGENTS.md` holds the read-gate, implementation rules, product rules, design-sync checklist, mock rules, language/tone, and research requirement.
- Read-gate: read `.agents/conventions/maintenance.md` always, `.agents/conventions/testing.md` for mocks, checks, or tests, and `.agents/conventions/conventional-commits.md` for PR titles.
- Start at `docs/README.md`; read the affected docs and mocks before judging a change.
- Check `docs/decisions.md` open OQs (notably OQ-42 reading-start/finish validation and OQ-43 token pipeline/viewer), `docs/requirements.md` traceability, `docs/research.md` sources, and the relevant use-case, journey, flow, and screen docs before claiming something is missing or contradictory.
- Mocks: index/checklist in `mocks/README.md`; shared styles in `mocks/mock.css`; canonical frames owned by use cases and journeys; component state boards M-95–M-108 in `docs/foundations/visual/components/mocks.html`; all pages open from disk with no build step.
- Code: use codebase-memory MCP tools for symbols, callers, and paths where indexed; use `grep` and file reads for docs, static HTML, config, and generated files. For implementation work, verify integration/API claims against official docs for the pinned versions, then installed types/source (`node_modules`, Cargo registry) per the grounding rules in `AGENTS.md`; check for maintained standard implementations before custom code, prefer open standards, and flag toolchain compatibility mismatches instead of silently discarding an option. New dependencies need a reason per `maintenance.md`.
- Checks and tests follow the order in `testing.md`: single source of truth → static document checks → content rules → browser/render checks → implementation tests (types, unit/component, end-to-end). CI runs the documented reader and Rust checks; docs and mock checks are run locally. App testing tools are Vitest, jsdom, and Testing Library; stack rules and commands are in `apps/reader/README.md`.
- `docs/foundations/technical/ethos.md` is the engineering direction (maintainable, KISS, leave it better, no premature optimisation, UX/design-corpus-driven architecture, pragmatic testing). The repo is in the implementation phase for Version 0; stack and rules are in `apps/reader/README.md`.

## constraints

- Apply the constraints written in `AGENTS.md`, `.agents/conventions/`, `apps/reader/README.md`, `docs/requirements.md`, `docs/foundations/technical/`, and the design corpus as written; do not restate, reinterpret, or work around them. Do not change stack, framework, TypeScript version, package manager, tooling, or add other technical architecture documents without explicit direction.
- CI covers only the documented reader and Rust checks; missing pipeline checks for docs and mocks are a review consideration, not permission to skip documented local checks.

## lenses

- **App purpose and UX philosophy fit:** first for every change. Check it against `docs/ethos/app-purpose.md` and `docs/ethos/ux-philosophy.md`: a quiet menu rather than an inbox, reader choice, honest signals, no guilt or scoreboard, no automation over feed or attention, no notifications, restore-the-feed-as-left, honest durable per-user state, and privacy by design. For UI, compare against `docs/foundations/visual/design-system.md` (VIS-01–23), `docs/experience/screen-specs.md`, `docs/experience/interaction-spec.md`, the relevant owning mock, and the component catalogue and state boards in `docs/foundations/visual/components/` (M-95–M-108): light/dark parity, monochrome chrome with sparse Attention/Caution accents, non-colour state cues, full interactive state set, inset focus, compact glyphs with adequate hit areas, token roles rather than raw values, reduced motion, and no unread counts. For app UI, compare rendered output with the design reference; never claim design parity without opening the source. Behaviour or tooling changes keep every affected doc, mock, README, and OQ consistent (IDs, traceability, copy, cross-links); the design corpus stays canonical and stack-agnostic, and when two sources disagree, name the mismatch and ask which is intended.
- **Approach: open standards and out-of-the-box tooling:** prefer established open standards and documented, supported implementations over bespoke code wherever available. That includes DTCG 2025.10 tokens, the OpenAPI-compatible wire contract, Conventional Commits, and established web accessibility standards; use existing dependencies, framework mechanisms, and maintained packages (Tailwind/Terrazzo plugins, CVA + tailwind-merge, Testing Library, standard Rust crates) before writing custom helpers, generators, or build scripts. Check for an out-of-the-box solution first and record why when a custom one is needed. New dependencies and patterns need a reason per `maintenance.md` and must fit the pinned stack (Tauri 2, Svelte 5/SvelteKit 3, Vite 8, TypeScript 7.1+, Tailwind 4, Terrazzo 2, Rust edition 2024, pnpm); no parallel lint/format/test tooling (no ESLint/typescript-eslint, no TypeScript older than 7.1). Verify API and library claims against official docs for the pinned versions or installed types/source, and flag compatibility mismatches instead of silently working around them. Prefer single sources of truth and guards at the earliest effective level over ritual-based "remember to update" rules when drift would be silent or costly.
- **Minimal custom infrastructure:** check whether the change adds or expands bespoke infrastructure where an existing dependency feature, platform/framework built-in, or maintained compatible package would remove it. Look at migration runners, HTTP test servers and temp directories, focus traps/overlays, codecs/type bridges, serializers, token parsers/generators, custom linters, and fixtures. Check existing dependencies' features and options before accepting new custom code or a new dependency; a new dependency is fine when it removes more code than it adds and fits the pinned stack. Include tests and tooling, and verify claimed replacements against installed docs/source. Do not flag Otium domain logic or approved design-system components, and drop the point if the standard option would add more configuration, compatibility risk, or accessibility risk than it removes.
- **Extension boundaries:** review all layers the change touches—interfaces, coordinators/registries, storage/secrets, platform bridges, serialization, composition roots—not just UI/routes. Trace every approved variant, implemented or not, through each shared layer: it should work unchanged or a recorded scope limit should exclude it. Check sideways (another provider, list entry, account/backend kind) and downward (another auth option, step, route): adding one should be local wiring, not a shared-interface rewrite. Flag hard-wired single implementations, duplicated mappings, narrow shapes (including absent values forced to empty defaults), current-kind-only lifecycle paths, half-connected flows, and missing owners. Test a second variant where a boundary claims to be generic, but do not demand code for unbuilt variants—only keep the boundary open. Document extension points and keep lists in sync.
- **Security & privacy:** on. Preserve the privacy promise: no tracking, ads, engagement optimisation, or behavioural profiling; feeds and reading state stay with the chosen backend; no external network assets, fonts, CDNs, or scripts in mocks or app; no telemetry or analytics; credentials and session secrets never appear in source, client bundles, or logs; respect the Auth docs and per-user isolation; do not invent backend capabilities or unsupported FreshRSS behaviour without checking its docs/source; research claims cite real sources; unsafe HTML/URL input must be sanitised where article content is rendered later; CSP changes or new inline scripts need justification beside the code or doc, not only in the MR description.
- **Accessibility:** always for UI: semantic controls and accessible names/labels/roles/states/errors, keyboard operation and logical focus order, visible inset focus in both themes, ≥44×44px targets (compact visual glyphs still need full hit areas), overlays trap and return focus and close on Escape/Back/scrim where safe, 200% text scaling without clipping or horizontal scroll, AA contrast, non-colour cues, reduced motion with direct manipulation preserved, and no gesture-only action. Component tests should cover accessible names, states, and keyboard behaviour when changed.
- **Respect established documentation and adhere to conventions:** check that the change follows the repo's documented rules and conventions rather than inventing parallel rules, patterns, or sources of truth — `AGENTS.md`, `.agents/conventions/`, `CONTRIBUTING.md`, `docs/README.md`, the design corpus, the approved Auth and Backend docs, and `apps/reader/README.md`. Treat conventions, patterns, and docs added or changed by the MR as binding on that MR too: verify changed code, tests, scripts, and docs actually follow them, not merely that the convention text exists. Reuse canonical docs, mocks, components, tokens, and conventions instead of duplicating them; any new pattern, helper, dependency, document, or architecture direction needs a reason existing documented mechanisms do not fit. Behaviour, convention, or tooling changes update every affected doc, mock, README, OQ, ID, traceability link, and copy reference together, including the design corpus staying canonical and stack-agnostic. When documentation and the change disagree, name the mismatch and ask which is intended (or whether an OQ/decision update is needed) rather than silently diverging or choosing a side.

## ground

- The design corpus is canonical: `docs/foundations/visual/design-system.md`, `tokens/`, `themes/` (DTCG 2025.10 JSON and resolver), `components/` specs, and the static mocks. App tokens are generated from `docs/foundations/visual/tokens/tokens.resolver.json`; static mocks mirror values by hand in `mocks/mock.css`, so cross-check them against tokens when visual values change. OQ-43 tracks pipeline and viewer decisions.
- `docs/research.md` holds sources and implications: external claims must be verifiable, with observed evidence separate from proposals. FreshRSS capability and auth claims must be checked against official FreshRSS docs/source; never invent backend capabilities.
- The approved Auth and Backend docs `docs/foundations/technical/design/auth.md` and `backend.md` plus language-neutral `contracts/` define the intended behavior; conformance placeholders, wire contract, and backend adapters have no implementation yet, and no live FreshRSS, staging, or production backend exists to query. No external systems are in play for Version 0 review yet.
- Library and framework facts: verify against official docs for the versions in `apps/reader/package.json` (Tauri 2, SvelteKit 3/Svelte 5, Vite 8, TypeScript 7.1.x/tsrs, Tailwind 4, Terrazzo 2, Vitest 5/Testing Library, class-variance-authority/tailwind-merge, Oxlint/Prettier) and root `Cargo.toml`/`Cargo.lock` (Rust edition 2024, Clippy lints). Fall back to installed source/types in `node_modules` or the Cargo registry when official docs do not cover the version; say when an API claim is unverified.
- Local artifacts: static mocks open from disk; the app frontend, token build, tests, and Tauri/Rust workspace are local; no network calls, remote environments, or state writes during review.

## runtime

- Static mock pages open directly from disk; docs and mocks have no build step. When a mock or `mock.css` changes: verify HTML parses (tag balance), internal links and anchors resolve, every `M-xx` frame is unique and indexed in `mocks/README.md`, no external `src`/`href`, and no unread-count copy. Use Python standard library or browser tools already available; do not add build tooling.
- Render affected mock pages with Chromium headless at phone width (~390–460px); render component state boards at board/desktop width (~1280–1440px). Check clipping/overflow, component states, and light/dark parity. For shared CSS/token changes, check `mocks/index.html`, a dark-theme preview, and representative use-case, journey, and component pages. If Chromium is unavailable, say so; never claim a visual check you did not run.
- App code or tooling changes: from `apps/reader/` run the documented checks — `pnpm tokens` (Terrazzo build; also runs via predev/prebuild/precheck/pretest), `pnpm lint`, `pnpm check`, `pnpm format:check`, `pnpm test` (Vitest/jsdom/Testing Library), and `pnpm build` (static SPA). Match the Node/pnpm toolchain declared in package metadata and README; report environment mismatches rather than assuming checks are representative. At the repository root run `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings`. CI runs these checks on pull requests (`.github/workflows/ci.yml`).
- Exercise UI/component changes in a browser or dev server when useful (`pnpm dev` serves Vite on port 1420; `pnpm tauri dev` starts the Tauri shell when desktop prerequisites allow), at phone and desktop widths and in both themes; try focus, keyboard, disabled/pending, long content, and reduced motion. For tests or tooling, temporarily break the behaviour in the worktree and confirm the check fails with a useful message where practical. No network calls or state writes; no live backend exists.
- If something could not be exercised (missing browser, toolchain, display, or secrets), list it under Runtime verification; never put it to the author.

## out-of-scope

- Stack, framework, or architecture choices not explicitly part of the change; new technical architecture documents; re-litigating Rust/Svelte/Tailwind/Terrazzo choices; performance or bundle claims without measurements.
- Version 0 scope expansions outside the design corpus; Post-Version 0 deferred Add feed, onboarding, OPML, or tags work unless the review touches it.
- Broad rewrites or design-taste changes not backed by the design corpus or research; unrequested dependency cleanups or reformatting.
- MR size and sequencing.

## examples

These are tone, length, and verdict calibration only; they are illustrative and not findings in the current review.

### Question example — docs and mock disagree

**What:** The feed empty-state copy in the owning mock and the screen specification disagree.
**Impact:** Whoever implements the screen cannot tell which wording is canonical, and a test may lock in the wrong one.
**If left as is:** Both wordings stay in the corpus and later edits have to guess which one is current.

**Proposed comment** (`docs/use-cases/browse-feed/mocks.html`):

> The empty-state copy in this mock and in the screen specification disagree — is one of them meant to be canonical, or am I missing where they intentionally differ?

### Follow-up example — check covers only one theme

**What:** The new token check resolves only the light theme, so a missing dark-theme value passes.
**Impact:** A dark-theme token failure can reach review without any check catching it.
**If left as is:** Dark-theme regressions get found only by someone visually reviewing every screen.

**Proposed comment** (`apps/reader/terrazzo.config.ts`):

> I see the check resolves only the light theme, so a missing dark value still passes and someone has to catch it visually on every screen. Is dark resolution verified somewhere else?
>
> Not a blocker; possible follow-up: Token check covers only the light theme

### Approve calibration

A change that meets its intent, updates the affected docs/mocks/tests, and follows the corpus gets **Approve** with no invented findings; a short Context or Runtime verification note is enough. Reserve **Request changes** for blocking findings or open questions.
