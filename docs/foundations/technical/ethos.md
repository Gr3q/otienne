# Technical ethos

Technical decisions and direction docs are grounded in real research or verified evidence, recorded in [technical research](research/README.md); contradictions with proposals are raised and discussed. Technical direction lives in [design/README.md](design/README.md).

- **Maintainable above all else.** Optimise for code that is easy to read, change, and delete later: clear names, small cohesive pieces, explicit behaviour, clarity over cleverness, and DRY in moderation.
- **KISS.** Complexity is the enemy: say no to speculative abstractions, dependencies, and configuration, prefer boring proven defaults, and wait for natural cut points before abstracting.
- **Leave it better than you found it.** Understand why existing code exists before changing it (Chesterton's fence), and keep each improvement small enough that the system works at every step.
- **Performant, but not prematurely optimised.** Profile real workloads — including network and data costs — before optimising, and only accept complexity that removes a measured user-visible bottleneck.
- **We drive the architecture from UX, not from the existing codebase.** The design corpus and approved Auth and Backend docs define required behaviour, while existing code is implementation and technical constraints only feed back into UX as explicit proposals or OQs.
- **Pragmatic testing.** Protect behaviour with integration tests around stable cut points, a small curated end-to-end suite for core flows, and a regression test before each bug fix — not test-first dogma, 100% unit coverage, or mocking everything.
