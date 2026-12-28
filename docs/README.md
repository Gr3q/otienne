# Documentation map

Documents are ordered by dependency, not by number. Start high-level and drill down:

```text
ethos/app-purpose
  └── ethos/ux-philosophy
        ├── foundations/visual/{ethos → design-system → themes / tokens / components}
        ├── foundations/technical/{ethos → seams}
        └── use-cases/{use-case → journeys / flows / mocks}
              └── experience/{interaction-spec, screen-specs, onboarding, content-controls}
                    └── mocks/
cross-cutting: requirements, research, decisions, glossary
```

## Research and evidence

Every design choice — UX, visual design, technical architecture, and seams — must be backed by real research or verified evidence. Record sources and implications in [Research](research.md), separating observed evidence from proposals. If research contradicts a proposal, raise it and discuss it; a contradiction can reveal a better approach.

## Ethos and foundations

| Document | Covers |
| --- | --- |
| [App purpose](ethos/app-purpose.md) | High-level purpose/philosophy |
| [UX philosophy](ethos/ux-philosophy.md) | UX ethos and principles |
| [Visual ethos](foundations/visual/ethos.md) | Visual philosophy and character |
| [Visual design system](foundations/visual/design-system.md) | Platform-agnostic visual requirements (VIS-xx) |
| [Themes](foundations/visual/themes/README.md) | Light/dark theme token values (to be defined) |
| [Tokens](foundations/visual/tokens/README.md) | Colour, typography, layout, motion token roles (to be defined) |
| [Components](foundations/visual/components/README.md) | Formal component catalog and states (to be defined) |
| [Technical ethos](foundations/technical/ethos.md) | Technical philosophy (reserved for discussion) |
| [Seams](foundations/technical/seams/README.md) | Future-facing boundaries that keep the codebase enabled; includes the [Backend seam](foundations/technical/seams/backend.md) |

## Behaviour and experience

| Document | Covers |
| --- | --- |
| [Use cases, personas, journeys, flows](use-cases/README.md) | Index; each use case has its own folder with `use-case.md`, `mocks.md`, and optional `journeys/` and `flows/` |
| [Interaction specification](experience/interaction-spec.md) | Gestures, card states, feedback, offline/error behaviour, accessibility |
| [Screen specifications](experience/screen-specs.md) | Information architecture and screen-by-screen specifications |
| [Onboarding](experience/onboarding.md) | Epoch 0 first-list gesture hint and Help; deferred Epoch 1 first-run/first-feed design |
| [Content controls](experience/content-controls.md) | Show read, First X per feed, source inclusion, Source view, Later, precedence |

## Cross-cutting

| Document | Covers |
| --- | --- |
| [Requirements](requirements.md) | Requirement IDs, acceptance criteria, traceability, scope, assumptions |
| [Research](research.md) | Research sources and design implications |
| [Decisions](decisions.md) | Open questions and decisions for review |
| [Roadmap](roadmap.md) | Epoch 0 initial app and Epoch 1 deferred work |
| [Glossary](glossary.md) | Vocabulary |

## Visual mocks

[`mocks/index.html`](../mocks/index.html) contains all screens in light and dark themes; see [mocks/README.md](../mocks/README.md) for the mock index and review checklist.
