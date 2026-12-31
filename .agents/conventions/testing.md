# Testing and checks

Read [maintenance.md](maintenance.md) first: it explains why every rule must be guarded by a check, and this document builds on it.

How we decide _where_ a check lives. Read before adding or changing a check, or before shipping a change that needs one.

## The order — always

Reach for each level in this order, and only fall back to the next one when the current one genuinely can't do the job:

1. **Single source of truth** — derive one side from the other or express the invariant so drift is impossible (one canonical mock owner, one index, shared styles in `mocks/mock.css`).
2. **Static document checks** — link and anchor resolution, HTML tag balance, unique `M-xx` frames and index match, no external `src`/`href`, ID sequences, requirement traceability.
3. **Content rules** — no unread counts in reader-facing copy/mocks, no notifications or automatic refresh, state independence, privacy by design, copy tone, and no UI copy without genuine UX intent. Check these against `AGENTS.md` and the design docs; express them in a check where a reliable check exists.
4. **Browser/render checks** — Chromium headless at phone width (~390–460px) for use-case/journey mocks and desktop/board width (~1280–1440px) for component state boards, to spot clipping, overflow, broken layout, light/dark parity, and missing states in mocks. A render proves layout, not correctness of every interaction.
5. **Implementation tests** — when app code exists, reach for types → author-time checks → unit → component → end-to-end tests in that order. Use the documented stack (Tauri 2/Rust core + SvelteKit 3/Svelte 5/TypeScript 7.1+); see [apps/reader/README.md](../../apps/reader/README.md).

Valid reasons to fall back a level:

- **Can't express it** — e.g. static checks can't prove layout or scrolling; that needs a browser render.
- **Tests the wrong thing** — asserting on structure instead of user-visible behaviour, or a string check that misses rendered state.
- **Hard to maintain** — this is a judgement call, not a rule. Discuss it with the developer instead of deciding alone; record the agreed reason beside the check.

Types first applies from the start of implementation: prefer making invalid states unrepresentable before settling for a weaker check.

## Designing for earlier levels

- **Single source of truth:** IDs, labels, and state rules should live in one canonical place; other docs/mocks link or derive from them instead of copying prose that can drift.
- **Keep decisions pure:** put the rule in the canonical design doc/spec where possible; pages and mocks refer to it, so a check only has to prove the link/wiring.
- **Validate external claims with sources:** every external product/backend capability is checked against its docs/source and recorded in the relevant domain research doc beside the design docs (`docs/ethos/research.md`, `docs/foundations/visual/research.md`, `docs/experience/research/`, `docs/foundations/technical/research/`); don't code or mock an unverified assumption.
- **One behaviour, one owner:** if a rule is enforced by a check or a canonical doc, don't duplicate the same check elsewhere.
- **No coverage targets:** don't add a check just to increase a number. Every check guards a behaviour or invariant that could silently break.

## What each level is for

| Level | Good for | Not for |
| --- | --- | --- |
| Static document checks | Broken links/anchors, HTML structure, duplicate or missing mock IDs, index/ownership drift, external assets | Layout, clipping, visual hierarchy |
| Content rules | No unread counts, no notifications/auto-refresh, state independence, privacy, copy tone | Subjective visual taste |
| Browser/render checks | Layout at phone width, overflow/clipping, light/dark parity, static mock states | Proving every interactive flow (mocks are static design references) |
| Implementation tests | Pure decisions, types, components, real browser flows | Substitute for checking the real output |

## Where checks live

- Prefer documented, existing checks and repository conventions over custom checks; use the design-corpus validation in [AGENTS.md](../../AGENTS.md#workflow-for-agents) as the checklist, and follow [maintenance.md](maintenance.md) before adding a new guard.
- Static mocks have no build step; app tooling exists in `apps/reader/` and the root Cargo workspace. CI (`.github/workflows/ci.yml`) runs the documented reader and Rust checks on pull requests and pushes to `main`; docs and mock validation remain manual. Follow the documented app checks rather than adding parallel tooling; if a mock/doc check is definitely worth scripting, keep it in the repo, use only tools already available, and make failures name the problem, why it matters, and how to fix it. Do not duplicate checks that a simpler level already covers.
- Mock render checks use Chromium headless if available; if it isn't, say so rather than claiming a visual check.
- When implementation code exists, run its documented checks and tests; testing tools are installed on demand the first time a test actually needs them.

## UI matches its design reference

Mocks and screens are checked against the design corpus: `docs/foundations/visual/design-system.md`, `docs/experience/screen-specs.md`, `docs/experience/interaction-spec.md`, and the owning mock page/annotation. There is no automatic pixel-parity tool; compare the rendered mock and its caption against the design docs, and raise mismatches as questions or open questions rather than silently choosing.
