# AI-assisted PR review and testing

This guide describes how we review and test changes when AI tools do part of the work. It applies in two situations:

- **Self-review:** the author and reviewer are the same person, and the author wants an independent review and runtime check before merging.
- **Preparing for another reviewer:** the author wants a large branch split into reviewable pieces or handed over with clear intent, evidence, and review order.

AI is not the approver. A reviewer subagent gives a fresh, independent pass; the human author and maintainer still decide what is right, what is deferred, and what is approved. The rules in [`CONTRIBUTING.md`](../../CONTRIBUTING.md) still apply: you own everything you submit and must understand it. Scale the depth of this process to the risk of the change.

## Roles and ground rules

- **Author:** shapes the change, keeps affected docs, mocks, and tests with it, and decides how to answer findings.
- **Reviewer subagent:** starts with fresh context and uses the [`mr-review` skill](../../.agents/skills/mr-review/SKILL.md) with the [project profile](../../.agents/mr-review/profile.md). It reviews intent, approach, blast radius outside the diff, maintenance direction, architecture, security, privacy, accessibility, and author experience. It does not edit the branch, worktree, or PR.
- **Runtime verifier:** the reviewer subagent or a separate subagent that exercises the change in an isolated environment. It reports only what it actually ran and saw.
- **Human:** makes judgement calls, approves or asks for changes, performs physical interactions where needed, and decides open questions.

Ask the reviewer to find blockers, questions, follow-ups, and unknowns, not to rubber-stamp. Verify every finding in the code, docs, CI run, or runtime before acting on it, and never present an unverified claim as checked.

## Self-review with `mr-review` subagents

A fresh reviewer subagent is useful even when the author wrote the code with AI assistance. It does not inherit the author's assumptions and reads the change as a reviewer would.

1. **Prepare the branch or PR.** Make the intent clear in one sentence, list the affected docs/mocks/contracts/tests, state what was verified, and note open questions or follow-ups. For a PR, keep the title in Conventional Commits format and keep CI green.
2. **Run a fresh-context reviewer subagent.** Point it at the PR or branch and base ref, tell it not to modify anything, and give it the high-level intent. Ask it to follow the skill and project profile. For large changes, split the branch first (see below); parallel focused passes are better than one overwhelming review prompt.
3. **Triage the report.** Fix blocking findings and answer questions with evidence. Verified non-blocking problems become follow-up issues or OQs, not silent dismissals. If docs and code disagree and the decision is unsettled, record an OQ rather than choosing silently.
4. **Re-review changed work.** After meaningful fixes, run a fresh review on the new head before merging. Small fixes can use a focused review of the changed area.

Example prompt:

```text
Use the mr-review skill and read .agents/mr-review/profile.md and
docs/guides/ai-assisted-review-and-testing.md.

Review PR #<number> (branch <name> -> main).
High-level intent: <one sentence>.
Do not modify the branch, worktree, or PR.
Report only verified findings, questions, follow-ups, and indeterminate items.
Runtime verification: <allowed/not requested> — <what to exercise>.
```

## Runtime verification with `mr-review` subagents

The review skill can exercise a change at runtime. Treat this as explicit: in a self-review, tell the reviewer whether runtime verification is allowed and what to test. Without it, expect a code-only review that lists what still needs runtime checking.

- **Isolate the environment.** Use a separate worktree or checkout when needed, local test servers or fixtures, and fake or disposable data. Do not touch production, shared staging, other people's work, or the PR branch itself. Clean up processes, emulators, and temporary state afterwards, and respect shared-machine resources: stop emulators and test servers when done and avoid overlapping heavy downloads or builds.
- **Exercise the intent and its edges.** For UI changes, render the affected screens/mocks at relevant widths and themes and use the interactions. For auth, routing, storage, or native behavior, run the flows from the intent plus edge cases suggested by the diff. For tests or tooling, temporarily break the behavior in an isolated copy to confirm the check fails with a useful message.
- **Verify platform behavior where possible.** Docs and mocks: parse HTML, resolve links and anchors, check unique `M-xx` IDs and index entries, no external assets, no unread counts, and render with Chromium when available. App changes: run the documented reader and Rust checks, then the app or dev server. Native Android/desktop behavior such as deep links, system-browser handoff, Android Back, permission prompts, and force-stop/relaunch needs a real build on a device or emulator; use the CI debug APK that matches the reviewed head SHA when possible.
- **Report evidence, not impressions.** Name the artifact SHA, environment, commands, flows exercised, observed results, and anything that could not be exercised. A failure counts as a regression only after comparing with the base or clean state; otherwise mark it as pre-existing or environment-specific.

If runtime verification needs physical actions, real credentials, a specific device, or an OS interaction a subagent cannot perform, move that part to pair manual testing and list it as unverified in the review report.

## Pair manual testing

Some behavior is only trustworthy on real hardware or in a real browser: system Back, deep-link callbacks, browser/SSO login pages, OS permission dialogs, force-stop and cold-start behavior, keyboard and accessibility interactions, and network edge cases. There is no automated Tauri end-to-end suite; use a focused manual pass on a build from the reviewed head.

Before the session:

- Prepare a repeatable environment: local test servers or fixtures, a small start/stop procedure, and test credentials kept out of the repository. Do not commit device-specific scripts or secrets.
- Install the artifact that matches the branch head and record its SHA. Debug builds from different CI runs may have different signatures; uninstalling the old app clears its data, so plan for that and note when app data was reset.
- Write a short checklist: happy path, edge cases the diff touches, and regressions in neighboring flows. Keep logcat or other diagnostics ready and clear them before starting.

During the session:

- Pair deliberately: the human performs physical actions (taps, Android Back, browser or SSO steps, permission choices, force-stop/relaunch, network changes); the AI runs installs, screenshots, logs, and state inspection and explains the next step. Wait at explicit checkpoints such as "I'm on the authorize page" before acting, and avoid both sides changing the same device at once.
- For each flow, capture the exact steps and observable result. For a failure, keep the screenshot or logs and reproduce it on the base or a clean state before deciding whether it is a regression.
- After a fix, rebuild or download the new artifact matching the new head, rerun the failed flow first, then smoke-test the adjacent flows a fix could affect. A change to navigation, callbacks, or permissions can affect several screens even when the original failure is gone.

After the session, record in the PR description or a comment:

- artifact SHA and environment (device/OS or emulator, browser, test server setup);
- flows that passed, flows that failed and how they were fixed, and flows that were not checked;
- anything left for another device, another backend, or a follow-up issue.

Do not claim broader coverage than the pass actually exercised.

## Breaking up big PRs

### Start big when proving boundaries

An initial branch can be deliberately large. With AI-assisted development, it is practical to implement a vertical slice horizontally—building the same functionality across two or three real implementations (for example, several auth providers, backends, or platform layers) in one branch before splitting anything. This proves the shared boundary against actual differences instead of one implementation's assumptions, and makes it much easier to see where the interface belongs and what must stay provider-specific.

Keep that proving work on a staging branch, with its docs, research notes, and tests, until the boundary is stable. Only do this where the boundary matters and there are real in-scope variants: do not add hypothetical implementations just to fill out a pattern (see [`maintenance.md`](../../.agents/conventions/maintenance.md#solve-todays-problem)). Once the boundary is proven, split the branch into reviewable PRs.

### Splitting into reviewable PRs

Split a branch when it has several independent concerns, spans multiple layers, mixes a refactor with behavior, or would take too long to review or test in one sitting. The goal is a series of small PRs that each have one clear intent and can be merged to `main` on their own.

1. **Plan slices by intent and dependency.** Cut vertical slices rather than arbitrary files. For example: shared contract and tests, then a provider, then reader integration, then platform-specific follow-up, with the highest-risk remainder last. Keep each slice standalone: it must build, pass checks, and make sense on `main` without dead code for future slices.
2. **Keep docs, research, and tests with their slice.** Each chunk carries the affected design docs, mocks, READMEs, requirements, research notes, and tests for the behavior it adds. Research docs hold external findings only; implementation notes and known limits belong in READMEs. Update docs to describe what exists in that slice, not what later slices will add.
3. **Use separate branches and worktrees.** Create each slice from the current `main`, extract only the relevant changes, and run the full documented checks for the files it touches. Subagents can implement or review a slice in an isolated worktree and return a commit, but the human author integrates and understands it. Do not copy future-slice code just to make a shared interface look finished.
4. **Review and merge bottom-up.** Run the normal review and runtime/testing process on each slice before it merges. When the base PR merges, rebase the remaining branches and retarget stacked PRs; keep the original branch as the staging point until its final remainder is ready to cut as its own PR. When `main` moves while slices are open, resolve conflicts preserving both the new main changes and the slice, regenerate lockfiles where needed, remove stale naming or symbols, run the full checks, and push with an explicit lease before re-running CI and affected runtime checks.

### Preparing a big branch for someone else to review

Use the same split and self-review steps when the author knows another person will review the work, especially when the branch cannot be split further.

- State the problem and high-level intent first, then list the affected docs, contracts, mocks, and tests. Record unresolved decisions as OQs and known deferred work as follow-ups.
- Provide a short review map: which PRs to merge in what order, which slices depend on which, and where the risky logic or behavior sits. Mark mechanical movement, generated files, and lockfiles so the reviewer can skim them.
- Include runtime verification evidence and the manual-testing record: what ran locally, what ran on a device or emulator, the artifact SHA when relevant, and what still needs the reviewer or author to verify. Never ask the reviewer to infer that something was checked when it was not.
- Keep CI green and the checks reproducible from documented commands and fixtures. A reviewer should not need the author's private environment to understand or validate the branch; anything environment-bound should be named as such.

The final PR handed over should read as a self-contained proposal, not as a transcript of the authoring session.
