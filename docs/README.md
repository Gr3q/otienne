# Documentation map

**Status:** implementation phase — Version 0 in preparation. The design corpus, approved Auth and Backend docs, and static mocks define Version 0 behavior; the implementation stack, rules, and checks are in [apps/reader/README.md](../apps/reader/README.md) and [AGENTS.md](../AGENTS.md).

Documents ordered by dependency, not number; start high-level and drill down:

```text
ethos/app-purpose
  └── ethos/ux-philosophy
        ├── foundations/visual/{ethos → design-system → themes / tokens / components}
        ├── foundations/technical/{ethos → auth, backend}
        └── use-cases/{use-case → journeys / flows / mocks}
              └── experience/{interaction-spec, screen-specs, onboarding, content-controls, research/}
                    └── mocks/
cross-cutting: requirements, open questions, glossary
research: beside each domain (see below)
```

## Research and evidence

Every UX, visual, and technical choice must be backed by real research/verified evidence. Design docs stay stack-agnostic; implementation-stack sources are recorded as evidence in technical research. Research lives beside the docs it supports, separating observed evidence from proposals and flagging unvalidated items:

- [Product and UX research](ethos/research.md) — calm feed-reader principles, adoption and behaviour, counts/notifications/refresh/attention, product landscape, settled value choices, synthesis, sources, open research questions.
- [Visual research](foundations/visual/research.md) — colour/themes/typography/motion, reading surfaces, tokens and design-system tooling, iconography, sources, open research questions.
- [Experience research](experience/research/README.md) — triage/content controls/tags/gestures, onboarding/help/refresh accessibility, reading-state summary, open research questions; detailed [reading-state and external content report](experience/research/reading-state-and-external-content.md).
- [Technical research](foundations/technical/research/README.md) — external research reports (backend contract, GReader/FreshRSS, GReader-compatible services, API survey, feed standards and identity, local storage, HTTP wire contract, auth storage and device unlock, deadlock prevention) and topic summaries (backend/auth/protocol, concurrency, engineering/platform); implementation decisions, current status, and known limits live in implementation READMEs.

Detailed implementation research reports are **evidence and proposals, not approved design direction**. Canonical behavior lives in the approved [Auth](foundations/technical/design/auth.md) and [Backend](foundations/technical/design/backend.md) docs and the design corpus; where research conflicts with a proposal, raise and discuss it.

## Ethos and foundations

| Document | Covers |
| --- | --- |
| [App purpose](ethos/app-purpose.md) | Purpose/philosophy |
| [UX philosophy](ethos/ux-philosophy.md) | UX ethos/principles |
| [Visual ethos](foundations/visual/ethos.md) | Visual character |
| [Visual design system](foundations/visual/design-system.md) | VIS-01–23 |
| [Themes](foundations/visual/themes/README.md) | Light/dark DTCG theme token values |
| [Tokens](foundations/visual/tokens/README.md) | DTCG token structure, naming, roles, resolver |
| [Components](foundations/visual/components/README.md) | Component catalogue: anatomy, states, tokens, accessibility |
| [Technical ethos](foundations/technical/ethos.md) | Technical philosophy and engineering practice |
| [Reader implementation](../apps/reader/README.md) | Tauri/Rust/SvelteKit stack, rules, and checks |
| [Technical docs](foundations/technical/design/README.md) | Approved [Auth](foundations/technical/design/auth.md) and [Backend](foundations/technical/design/backend.md) direction |

## Behaviour and experience

| Document | Covers |
| --- | --- |
| [Use cases, personas, journeys, flows](use-cases/README.md) | Index; each use case folder has `use-case.md`, `mocks.md`, `mocks.html`, optional `journeys/` (including step mocks)/`flows/` |
| [Interaction specification](experience/interaction-spec.md) | Gestures, card states, feedback, offline/error, accessibility |
| [Screen specifications](experience/screen-specs.md) | IA and screen-by-screen specs |
| [Onboarding](experience/onboarding.md) | Version 0 hint/Help; deferred Post-Version 0 onboarding |
| [Content controls](experience/content-controls.md) | Show read, First X, Include, Source view, Later, precedence |

## Cross-cutting

| Document | Covers |
| --- | --- |
| [Requirements](requirements.md) | IDs, acceptance, traceability, scope, assumptions |
| Research | Distributed beside domains: [product/UX](ethos/research.md), [visual](foundations/visual/research.md), [experience](experience/research/README.md), [technical](foundations/technical/research/README.md) |
| [Open questions](decisions.md) | Unresolved questions |
| [Glossary](glossary.md) | Vocabulary |

## Contributing workflow

| Document | Covers |
| --- | --- |
| [AI-assisted PR review and testing](guides/ai-assisted-review-and-testing.md) | Self-review with `mr-review` subagents, runtime verification, pair manual testing, and breaking up big PRs |

## Visual mocks

[`mocks/index.html`](../mocks/index.html) is the mock directory/legend for the Version 0 design references. Use-case pages (`docs/use-cases/<use-case>/mocks.html`) own canonical frames M-01–M-34, M-91–M-94, M-109, and M-164–M-166; journey storyboards (`docs/use-cases/<use-case>/journeys/<journey>-mocks.html`) hold step frames M-35–M-90; component state boards (`docs/foundations/visual/components/mocks.html`) own component/block state designs M-95–M-108. Shared local styles live in `mocks/mock.css`; every page opens directly from disk and supports the top-right light/dark preview. Index/checklist in [mocks/README.md](../mocks/README.md).
