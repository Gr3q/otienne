# Contributing to CalmColumn

CalmColumn is in the implementation phase, preparing **Version 0**. Contributions to the design corpus, research, mocks, and implementation are welcome. This document explains how contributions are judged, what I require, and how to get started.

## What I require

Every contribution is treated as the work of its author, whether or not AI tools were used, and judged on the same terms.

- **Understand what you contribute.** You must understand the change itself, the code you wrote, what it is for, and why you chose that approach. You should be able to explain and defend it in review.
- **Fit Version 0.** The change must belong in the current scope and respect the product rules in [`AGENTS.md`](AGENTS.md), the design corpus, and the approved technical docs in [`docs/foundations/technical/`](docs/foundations/technical/design/README.md) ([Auth](docs/foundations/technical/design/auth.md) and [Backend](docs/foundations/technical/design/backend.md)). Non-negotiable rules such as no unread counts, no notifications, no automatic refresh, independent reader state, privacy, and accessibility are not open for a feature to override.
- **Evidence for claims.** Every UX, visual, technical, or external-product claim must be backed by a source recorded in the domain research docs beside the design docs (see [research and evidence](docs/README.md#research-and-evidence)). Separate observed evidence from proposals; do not invent backend capabilities.
- **Clear intent.** Explain at a high level what you are trying to change and why. You do not need a complete or polished contribution: a good-faith attempt is welcome and will always be treated in good faith. Once I understand the high-level intent behind your contribution — and, for new features, it fits into the app — I can help you across the finish line.

### AI-assisted contributions

AI tools are allowed, but they do not get a separate process or a lower bar. You are the author of everything you submit.

- Treat AI output as a draft. Read it, verify it, and rewrite or reject anything you do not understand.
- Understand the code and what it is for: how it works, why it is there, and how it fits the design. If you cannot explain it in review, do not submit it.
- Features or UX changes produced with AI still need design review with the maintainer, and can still be declined to integrate.
- See [AI-assisted PR review and testing](docs/guides/ai-assisted-review-and-testing.md) for the review, runtime-verification, pair manual testing, and PR-splitting workflow.

## How contributions are judged

- **Features and UX changes need design review with the maintainer.** Open an issue or an OQ in [`docs/decisions.md`](docs/decisions.md) with the problem, proposal, alternatives, and evidence before building a feature. The maintainer decides whether it fits Version 0; a feature can be declined to integrate even if it works.
- **Bug fixes, documentation, mocks, and research** are judged on correctness, evidence, coherence with the existing design corpus, and whether they follow the requirements above.
- **Review is asynchronous.** Unresolved decisions are recorded as OQs rather than settled silently in a single document. An unmerged proposal is not an approved decision.
- A contribution may be accepted, sent back for changes, or declined. Review focuses on the work, not the person; keep discussion calm and specific.

## Getting started

1. Read [`README.md`](README.md) and [`docs/README.md`](docs/README.md), then the documents relevant to your change. The shared rules in [`AGENTS.md`](AGENTS.md) and [`.agents/conventions/`](.agents/conventions/) apply to every contributor.
2. Check [`docs/decisions.md`](docs/decisions.md) for open questions. Small corrections can go straight to a pull request; features, UX changes, and larger refactors need a design discussion first.
3. Make the change you can. Update affected docs, mocks, open questions, and tests where you can; you do not need to finish everything yourself. The stack is Tauri 2 with a Rust core, SvelteKit 3/Svelte 5, and TypeScript 7.1 or newer; see [apps/reader/README.md](apps/reader/README.md) for rules and checks. Confirm direction before changing stack or tooling.
4. Check what you can using the checklist in [`AGENTS.md`](AGENTS.md) and [`testing.md`](.agents/conventions/testing.md): links and anchors resolve, HTML parses, mock frames stay indexed, and mock changes are rendered at phone width in light and dark. Run implementation checks when touching them: in `apps/reader/`, `pnpm lint`, `pnpm check`, and `pnpm format:check`; at the repository root, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings`. Tell me what you verified and what still needs attention.
5. Open a pull request. Use a [Conventional Commit](https://www.conventionalcommits.org/) title (`.agents/conventions/conventional-commits.md`), and describe the problem, intent, affected docs/mocks/code/tests, evidence or OQs, and what you verified. For large changes, follow [breaking up big PRs](docs/guides/ai-assisted-review-and-testing.md#breaking-up-big-prs). Pull requests are squash-merged.
