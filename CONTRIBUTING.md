# Contributing to Otienne

Otienne is a calm, mobile-first feed reader designed around reader control, privacy, and a quiet reading experience. It is currently in the **design phase**: this repository holds the product and UX design corpus, the approved Backend seam contract, and static UI mocks. Implementation has not started.

Thank you for helping improve it. This guide explains how to contribute, the standards changes are held to, and how to check your work.

## Project phase and scope

- **Design only for now.** Do not add app code, choose a stack or framework, design APIs, add build tooling, or add technical seams beyond the approved Backend seam in [`docs/foundations/technical/seams/backend.md`](docs/foundations/technical/seams/backend.md). Implementation starts only after the design is reviewed and approved.
- **FreshRSS with SSO is the current context**, reached through the backend abstraction. Backend-specific capabilities must not drive UX features; the app experience is designed first, and the Backend seam covers capability and ownership boundaries.
- **Discuss larger changes before building them.** Open an issue or start a discussion before restructuring a use case, changing the state model, or adding a new design area. Small typos, broken links, and clear corrections can go straight to a pull request.
- **We are not accepting implementation contributions during the design phase** unless the design has been explicitly opened for implementation.

## Read the project standards first

The design corpus is ordered by dependency, not by number. Start at [`docs/README.md`](docs/README.md) for the map, and read the documents relevant to your change.

Before editing, read the shared standards in the repository:

- [`AGENTS.md`](AGENTS.md) — non-negotiable product rules, design-sync checklist, ID conventions, language and tone, mock rules, and research requirements.
- [`.agents/conventions/maintenance.md`](.agents/conventions/maintenance.md) — how we decide when a check or guard is worth adding.
- [`.agents/conventions/testing.md`](.agents/conventions/testing.md) — the order for document checks, content rules, and browser checks.
- [`.agents/conventions/conventional-commits.md`](.agents/conventions/conventional-commits.md) — pull request title conventions.

These files are the shared source of truth for everyone contributing. If this guide and those documents disagree, raise the mismatch in an issue instead of quietly choosing one side.

## Ways to contribute

- **Review the design and mocks.** Open [`mocks/index.html`](mocks/index.html), follow a use case or journey, and report confusing copy, missing states, accessibility problems, contradictions, or unsupported claims.
- **Report a problem.** Include the affected file, section, screen, or mock; what you expected versus what you found; and a screenshot if it is visual. Link the relevant requirement, use case, journey, or open question when you can.
- **Propose a design change.** Describe the reader problem first, then the proposal, alternatives considered, and evidence. Decisions that are not settled belong in [`docs/decisions.md`](docs/decisions.md) as an OQ with a recommendation and alternatives — not as a silent choice in one document.
- **Add or improve research.** Add sources and implications to [`docs/research.md`](docs/research.md), separating observed evidence from our proposal.
- **Improve documentation or mocks.** Update all affected documents and mock frames together and open a pull request.

## Contribution standards

### Product rules

The full rules live in [`AGENTS.md`](AGENTS.md). The main non-negotiables are:

- **No unread counts anywhere.** No numeric badges, counters, count-like phrases, or guilt copy in any screen, state, mock, label, or title. Do not disguise a count as "hidden items".
- **No notifications of any kind.** No push, local, OS, badge, email, in-app alerts, or notification settings.
- **No automatic content refresh or autonomous action.** Opening, resuming, reconnecting, or returning to the app restores the feed as left: same cards, order, filters, scroll position, and states. New content arrives only on explicit reader refresh. The app never decides on its own to refresh, notify, rank, hide, remove, reorder, mark, or alter content.
- **The reader chooses what appears.** Show read, First X per feed, Include in Feed, Source view, Dismiss, Read later, and Star are explicit reader choices.
- **Dismissed is a distinct state.** Dismissing does not mark read, change progress, unstar, or remove read-later state. Dismissed articles appear only on the Dismissed page; restoring is explicit.
- **Read later is explicit, not unread.** Deferring removes an article from Feed only and places it in Later. Later has separate **Read later** and **In progress** sections.
- **Reading has three states: unread, in progress, read.** A first meaningful scroll moves an article to in progress; reaching the end marks it read. Manual mark as read/unread is available. Reading progress is quiet personal state, never a percentage, timer, streak, goal, notification, or recommendation input.
- **Read state, progress, read later, starred, and dismissed are independent.** Restoring, dismissing, or deferring must not create side effects on the others.
- **Tags are not part of the initial design.** No tag chips, Tag views, Tags sheet, or tag editing until a research-backed direction exists (OQ-44).
- **Reading settings belong to the reader.** Typography, spacing, width, accessible type/spacing presets, progress visibility, and immersive tap-to-toggle mode live in Account → Reading settings with a live preview.
- **State is durable, per-user, and sync-aware.** Stateful features are scoped to the signed-in user and must not rely on browser-only storage as the only store.
- **Privacy is a core promise.** No tracking, ads, engagement optimisation, or behavioural profiling. Feeds, reading state, and progress stay with the reader's chosen backend.
- **Accessibility is part of the design.** Every swipe action has a visible button/menu and keyboard/assistive equivalent. Respect reduced motion, contrast, system scaling, and accessible targets.

### Writing and design documents

- Write what **is currently designed**, not how the design evolved.
- Use calm, plain language. In reader-facing copy, prefer "new", "saved", and "not read yet" over guilt-laden wording. Internal specification text may use state names such as "unread".
- Keep copy proposals in quotes and include accessibility implications for every interaction and state.
- Do not put technical implementation language in design documents: no stack, framework, library, database, API endpoint, or server-code choices. The approved Backend seam is the exception for capability and ownership boundaries.
- When behaviour changes, update every affected document and mock together. Do not leave contradictory statements across docs.
- Unknown decisions become an OQ in [`docs/decisions.md`](docs/decisions.md) with a proposal and alternatives, rather than a silent choice.

### Research and evidence

- Every external claim, UX choice, visual choice, and technical-direction choice must be traceable to real research or verified evidence recorded in [`docs/research.md`](docs/research.md).
- Clearly separate observed research from our proposal.
- Do not claim an external product or backend capability without checking its documentation or source.
- If evidence contradicts a proposal or its assumptions, stop and raise it for discussion instead of working around it.

### IDs and cross-references

- Never renumber or reuse an existing ID. Add new IDs at the end of their sequence.
- Requirement groups live in [`docs/requirements.md`](docs/requirements.md); use cases, journeys, flows, screens, mocks, and open questions each have their own owning documents, listed in [`AGENTS.md`](AGENTS.md).
- Check that internal links and anchors resolve when you move or rename a document or heading.

### UI mocks

- Mocks are static local HTML and CSS with inline SVG only. No external fonts, scripts, images, CDNs, or build step — every page must open directly from disk.
- Each mock frame is a 390px-ish phone frame in a `<figure class="mock">` with an `M-xx` ID, an anchor `id="M-xx"`, and an annotated caption.
- Each frame has one canonical owning use case or journey. Link to the owning page/anchor instead of copying frame markup. Journey step frames are dedicated storyboard mocks.
- Add every new frame to [`mocks/README.md`](mocks/README.md) and reference it from [`docs/experience/screen-specs.md`](docs/experience/screen-specs.md) and, where relevant, the owning use case's `mocks.md`.
- Shared styles live in [`mocks/mock.css`](mocks/mock.css). If you change a shared visual pattern, update the shared CSS and all relevant mocks for consistency.
- Static mocks are proposals. If a behaviour differs from a mock, update the mock or call it out in the caption or an open question.
- Keep close attention to light/dark parity, non-colour state cues, contrast, target size, and clipping at phone width.

## Pull request workflow

1. **Open an issue or discuss first** for anything beyond a small correction. Describe the reader problem and the change you are considering.
2. **Make one coherent change per pull request.** Update the affected docs, mocks, and open questions together.
3. **Use a Conventional Commit pull request title**, such as `docs(mocks): clarify Dismissed restore state` or `fix(reader): keep progress when returning to a card`. `feat` and `fix` are reserved for user-facing changes; use `docs`, `chore`, `refactor`, `test`, `ci`, `build`, `perf`, `style`, or `revert` otherwise. If no type fits, ask rather than forcing one. Individual commits on your branch do not need to follow the format; pull requests are squash-merged.
4. **Write a useful description.** Explain the problem, the intended change, which documents and mocks are affected, any evidence or open questions, and what you verified. Keep the title high-level and non-technical where the change is user-visible; details belong in the description and diff.
5. **Review and decisions happen asynchronously.** A design may be merged with open OQs. Add or resolve an OQ rather than blocking small progress, and do not treat an unmerged proposal as approved. Do not implement while the design is still under review unless explicitly instructed.

### Check before opening a pull request

There is currently no CI or build step; validate your change locally:

- Internal links and anchors resolve.
- HTML parses cleanly with balanced tags.
- Every `M-xx` frame is unique and listed in [`mocks/README.md`](mocks/README.md).
- No mock introduces external `src`/`href` assets, fonts, scripts, or images.
- No unread counts, notifications, automatic-refresh behaviour, or guilt copy have been introduced.
- New or changed IDs were appended, not renumbered.
- All affected documents and mocks agree with each other.
- For mock or shared CSS changes, render the affected pages with Chromium headless at phone width (~390–460px) and check clipping, overflow, and light/dark parity. Include screenshots in the pull request when the visual change benefits from them. If Chromium is unavailable, say so rather than claiming a visual check.

## License

Otienne is licensed under the GNU General Public License, version 2 only (**GPL-2.0-only**). See [`LICENSE`](LICENSE).

By contributing, you agree that your contributions are licensed under the same license. No separate contributor license agreement and no Developer Certificate of Origin sign-off are currently required. Copyright in the project is held by the Otienne contributors.

## Conduct

There is no separate code of conduct document yet. Keep discussion calm, respectful, and focused on the reader experience and the evidence. Assume good faith, critique problems rather than people, and make room for contributors with different backgrounds and accessibility needs.
