# Maintenance

Always read this first, before any other convention. It is the _why_ behind [testing.md](testing.md), which covers _where_ each check lives — read them together.

## Preface

Nobody should need deep knowledge of CalmColumn's design corpus to change it safely. Our checks — the design-corpus validation in [AGENTS.md](../../AGENTS.md) and browser checks — must either **guide** someone to the right change or **block** the wrong one. Knowledge that only lives in someone's head, a comment, or a doc is not protected.

That doesn't mean guarding everything: guards are code too, and they cost upkeep. [When a guard is worth it](#when-a-guard-is-worth-it) says where to draw the line.

A check that blocks must also guide. When it fails, its message says **what is wrong, why it matters, and how to fix it**, and links the convention when there is one. If a check is scripted later, its failures must explain the fix, not just say "no".

## Types first, even if it costs a refactor

Types are the earliest and strongest check we have: they run on every keystroke, cover every call site, and cannot be skipped. Always present type-level solutions to the developer when types could solve the problem, even when that means refactoring code: introduce a brand, split a function so illegal states are unrepresentable, or narrow props and return types. Let the developer decide whether that refactor is in scope rather than settling silently for a weaker check.

## Understand before you change

- **Find out why something exists before removing or reshaping it** — a doc, a mock, a rule, a requirement, or a convention that looks pointless. Look at git history, `docs/decisions.md`, the relevant domain research docs beside the design docs ([research and evidence](../../docs/README.md#research-and-evidence)), and the relevant use case/journey. If you can't find the reason, ask instead of removing it.
- **Fix causes, not symptoms.** Never delete a requirement, mock frame, link, or decision just to make a check pass. When two things disagree, name the mismatch and ask which one is intended.
- **Every suppression carries its reason.** `oxlint-disable` comments explain why with `-- <reason>`; `@ts-expect-error` needs a description. Avoid `@ts-ignore` and `@ts-nocheck` (enforced by `typescript/ban-ts-comment`).
- Chesterton's fence: working design decisions and mocks deserve respect even when they look odd. They may encode accessibility, privacy, or state-model constraints.

## No ritual-based programming

Ritual-based programming is a manual step someone has to remember: "if you change this, you must also change that". It is not allowed, because the [preface](#preface) assumes nobody remembers.

- **Remove the coupling first**: derive one side from the other or give both a single source of truth.
- **If the coupling must exist and drift would hurt, guard it with a check** at the earliest level that can express it ([testing.md](testing.md)). For example: every mock frame has one canonical owning use case and its ID in `mocks/README.md`; docs, use-case pages, journey storyboards, and the index must agree.
- A comment, doc or convention that says "remember to…" is not a guard. If you find one guarding something [worth a guard](#when-a-guard-is-worth-it), propose the check that replaces it.

## When a guard is worth it

Not everything needs a guard, and a check that verifies other checks has to stop somewhere. Weigh what drift would cost against what the guard costs to keep.

- **Guard it** when drift would be **silent** (nothing fails, e.g. a mock frame is missing from the index, a link anchor breaks), **costly** (requirements/traceability, state rules, accessibility, privacy), or **likely** because many docs and mock pages touch it.
- **Skip the guard** when drift fails loudly and is cheap to fix, or when the guard would cost more to maintain than the drift it prevents. Make the right way easy to find instead: a pointer in the relevant doc, mock, or convention.
- **Don't guard the guards.** A check needs a test only when it is complex enough to be wrong in a way nobody would notice.

## Migrations get a guard, not a policy

When we move from an old way of doing something to a new one (a navigation model, palette representation, mock structure, naming convention), "new code must use the new way" in a doc is ritual-based programming.

- **Block new uses of the old way with a check** when it is [worth a guard](#when-a-guard-is-worth-it), with an allowlist of existing uses that can only shrink.
- **List every remaining use of the old way** in the migration's issue/decision, so progress is visible.
- **Plan the path, not just the destination**: steps that can ship on their own.

## Solve today's problem

- **Don't build for needs nobody has yet.** No options, abstractions, configuration, or generality for needs that aren't in current requirements or an open OQ/approved direction. "We might need it later" is not a reason — the roadmap in [README.md](../../README.md#roadmap) and OQs in [decisions.md](../../docs/decisions.md) exist.
- **Every new dependency or pattern needs a reason.** Before adding a convention, helper, tool, or pattern, say what it does that the existing repo can't. If you can't explain what it does, don't add it.
- **Prefer documented, supported approaches over custom ones.** When the platform, tools, existing dependencies, or our existing docs and research already document a way to do it, use that rather than inventing a custom rule, helper, or check. Only add something custom when those approaches don't fit, and record why in the convention or decision (see [Lean on existing tools](#lean-on-existing-tools)).
- **Only the approved Auth and Backend technical docs exist.** Do not add other architecture documents without explicit direction; see [technical/README.md](../../docs/foundations/technical/design/README.md).

## Lean on existing tools

Less code is less to maintain. Prefer deleting custom code to adding an abstraction around it, and lean on what we already use.

- **Check in this order before writing custom code:** a feature already provided by an existing dependency or tool, a framework/language/platform built-in, then a maintained package that fits the pinned stack. Write custom code only when those do not fit, and record why beside it or in the relevant decision/convention.
- **The same rule applies to tests and tooling.** Hand-rolled HTTP servers, temp-directory helpers, fixtures, code generators, linters, and parsers are infrastructure we own. Use standard test and build crates/packages or existing framework/test utilities where they fit (for example standard HTTP mock servers, temporary-directory libraries, or migration tooling).
- **Derive instead of duplicating.** Use existing serialization features, generated bindings, or a single source of truth across language/tool boundaries rather than maintaining parallel manual mappings and transformations.
- **Prefer deletion over wrappers.** Do not keep or add a custom abstraction for hypothetical future needs; build only the seam needed now.
- **Keep domain logic custom.** Lean on tools for infrastructure, not for CalmColumn-specific behavior (auth flows, GReader provider/runtime, keyring boundaries, offline/state rules, design-system components). Less code means less infrastructure we maintain, not less domain clarity.
- **Custom code needs a reason.** When custom code is genuinely needed, keep it small and isolated, document why existing tools did not fit, and review it like any dependency.

## Organisation and structure

- **Structure comes from real usage and the design, and from the roadmap — not from the shape of the files.** Code that looks alike but changes for different reasons stays separate; things that always change together belong together.
- **If you are uncertain about where code belongs, ask for direction** before moving or inventing a structure.
- **Mock ownership follows behaviour:** each frame belongs to one canonical owning use case or journey; other uses link to it rather than duplicating markup.
