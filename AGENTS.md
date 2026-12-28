# AGENTS.md — Calmfeed design repository

## What this repository is

Calmfeed (working title) is a design-first project for a calm, mobile-first feed reader experience.
The current context is **FreshRSS with SSO** and a backend abstraction seam; during the design phase we focus on the **app UX and the user-facing features we need**. Backend variants and encapsulation are handled through the approved Backend seam doc (`docs/12-backend-seam.md`); broader architecture decisions are discussed only after the design is approved.

- **Phase:** Design. This repository contains product and UX design documents, the approved Backend seam contract, and static UI mocks only.
- **There is no implementation yet.** Do not scaffold app code, choose a stack, design APIs, or add build tooling unless the user explicitly opens the architecture/implementation phase.
- **Do not add further architecture or "seams" documents** beyond the approved Backend seam (`docs/12-backend-seam.md`). The user will define any other seams after the design is approved.
- **The design must be reviewed and approved before any implementation.**

## Direction (user-set, highest priority)

1. **Calm reading experience** — quiet, predictable, no guilt mechanics.
2. **User choice over shown content** — dismiss, star, only unread / show read, first X per feed, source visibility, and future curation rules. The reader decides what appears.
3. **Excellent onboarding (presentation)** — first-run and first-feed experience should feel calm, visual, effortless, and respectful; never a mandatory marketing carousel or a wall of settings.
4. **Mobile-friendly UI with swipes and gestures** — every gesture has a visible button/menu and keyboard/assistive alternative.
5. **Backend encapsulated behind one approved seam** — the app is backend-agnostic. FreshRSS comes first (with an optional extension to store user preferences server-side); future fully local and fully self-hosted backends implement the same seam. Every backend has users from the start, just like FreshRSS. The seam is documented in `docs/12-backend-seam.md`; backend design does not drive UX features.

## Non-negotiable product rules

- **No unread counts anywhere.** No numeric unread badges, counts, counters, or guilt copy in any screen, state, mock, label, notification, or title. Do not introduce a count disguised as "hidden items".
- **Dismissed is a distinct state from read and starred.** Dismissing does not mark read and does not unstar. Dismissed articles never appear in Feed, Favourites, Tag views, or Source views; the Dismissed page is the only place they appear.
- **Read later is simply unread.** Do not add a separate read-later queue or state.
- **Read, starred, dismissed are independent.** Preserve state on restore/dismiss; no accidental side effects.
- **State is durable, per-user, and sync-aware.** All stateful features are scoped to the signed-in user and must not rely on browser-only state as the only store. Preferences sync across sessions/devices when the Backend seam provides server-side user preferences; otherwise they are persisted locally per user on the device. Article state follows the approved Backend seam contract. See `docs/12-backend-seam.md`.
- **FreshRSS-first authentication is SSO only.** No local account creation, password, or signup screens for the FreshRSS release. Every backend has users from the start; sign-in and user-switching UX for future local/self-hosted backends will be designed later.
- **Every swipe action has a non-gesture equivalent.**
- **No dark patterns, no forced onboarding, no forced personalization.**

## Repository conventions

### IDs

Never renumber existing IDs. Add new ones at the end of their sequence:

| Prefix | Meaning | Source of truth |
| --- | --- | --- |
| `FEED`, `DISM`, `FAV`, `READ`, `TAG`, `ADD`, `ONB`, `CUR`, `GEST`, `AUTH`, `A11Y`, `PLAT` | Requirement groups | `docs/02-requirements.md` |
| `UC-xx` | Use cases | `docs/03-personas-use-cases.md` |
| `Jx` | User journeys | `docs/04-user-journeys.md` |
| `F-xx` | User flows | `docs/05-user-flows.md` |
| `S-xx` | Screens | `docs/07-screen-specs.md` |
| `M-xx` | UI mocks | `mocks/index.html`, `mocks/README.md` |
| `OQ-xx` | Open questions | `docs/08-open-questions.md` |

### Keeping design in sync

When changing behavior, update every affected document and mock together:

- `docs/01-product-brief.md` — principles, vocabulary, scope
- `docs/02-requirements.md` — requirements, acceptance criteria, traceability
- `docs/03-personas-use-cases.md` — relevant use cases
- `docs/04-user-journeys.md` — journey impact if experience changes
- `docs/05-user-flows.md` — flow diagrams/steps and branches
- `docs/06-ux-interaction-spec.md` — gestures, states, feedback, copy, accessibility
- `docs/07-screen-specs.md` — affected screen layouts/states
- `docs/09-onboarding.md` — onboarding behavior if first-run/first-feed changes
- `docs/10-content-controls.md` — controls/precedence if shown-content rules change
- `docs/11-research-and-references.md` — research sources and design implications
- `docs/12-backend-seam.md` — the approved backend abstraction seam (only add here when the user confirms backend-seam changes)
- `docs/08-open-questions.md` — add or resolve decisions
- `mocks/index.html` + `mocks/README.md` — visual mock + mock index
- `README.md` — document map and scope

Do not leave contradictory statements across docs. If a decision is unknown, add an **OQ** rather than silently choosing.

### Language and tone

- Write what **is currently designed**, not how it evolved.
- Use calm, plain language. Prefer "new", "saved", "not read yet" over guilt-laden "unread backlog" wording in reader-facing copy. (The word "unread" is fine in internal spec text and state names.)
- No technical implementation language in design docs: no stack, framework, library, database, API endpoint, or server-code choices. Do not caveat features with "if the backend supports it" — design the app experience we need first; how to support it is decided after design approval. The approved Backend seam doc (`docs/12-backend-seam.md`) is the exception for capability/ownership boundaries (still no stack or API choices). Mentioning FreshRSS/SSO as product context is fine.
- Keep copy proposals in quotes; add screen copy tables where relevant.
- Include accessibility implications for every interaction or state.

### Mocks

- `mocks/index.html` is a **self-contained static file**: no external fonts, scripts, images, CDNs, or build step. Keep it openable directly from disk.
- Each mock is a 390px-ish phone frame in a `<figure class="mock">` with an `M-xx` ID and an annotation caption.
- Add the mock to the table in `mocks/README.md` and reference it from `docs/07-screen-specs.md`.
- If you change a visual pattern used by multiple mocks, update all relevant mocks for consistency.
- Verify the HTML parses cleanly (no mismatched tags) and, if chromium is available, render a screenshot to check clipping/overflow.
- Static mocks are proposals. If a behavior differs from the mock, update the mock or call it out in the caption/open questions.

### Research

- Cite sources when drawing on external research; put references in `docs/11-research-and-references.md`.
- Clearly separate observed research from our design proposal.
- Do not claim an external product/backend capability without checking its docs/source.

## Workflow for agents

1. Read `README.md`, `docs/01-product-brief.md`, `docs/06-ux-interaction-spec.md`, `docs/09-onboarding.md`, `docs/10-content-controls.md`, `docs/12-backend-seam.md`, and `docs/08-open-questions.md`.
2. Understand the requested change and its impact across the design corpus.
3. Update docs, mocks, and open questions consistently (see checklist above).
4. Validate: cross-references, no unread counts added, HTML parse check, optional chromium render check, `git diff` review.
5. Commit with a clear message and report what changed plus any unresolved OQs.

## Review state

The user reviews designs asynchronously. When something needs a decision, add an OQ with a recommended proposal and alternatives rather than blocking small progress. Do not implement while the design is still being reviewed unless explicitly instructed.
