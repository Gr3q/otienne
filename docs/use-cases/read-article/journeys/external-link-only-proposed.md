# J18 — Sam follows a link-only article outside the app (proposed — OQ-42 validation)

> **Proposed — pending OQ-42 validation.** This journey is a proposal, not approved canonical behavior. Proposed states, labels, confirmation form, and thresholds are provisional; canonical rules and approved requirements are unchanged.

**Primary use case:** [UC-05](../use-case.md)

**Step mocks:** [M-148–M-153 storyboard](external-link-only-proposed-mocks.html)

**Persona:** Sam · **Duration:** 2 minutes · **Device:** phone

1. Opens a link-only item: no in-app body; stub height is ignored and never auto-fit-read. Candidate links keep Article and Comments separate and labelled; the reader chooses which to open.
2. Chooses Open original for the selected candidate: the item becomes **In progress**; outside and background time are not counted as reading dwell.
3. Returns to CalmColumn while the reader/session is active: a quiet one-time confirmation offers **Mark as read** and **Keep in progress** (safe default); no timer, count, or time-pressure copy.
4. Chooses **Mark as read**: marks the item Read once; no further prompt for that handoff.
5. Keeps in progress (or ignores/backs out of the confirmation) and backgrounds, locks, or kills the app: the item stays **In progress**; outside time, background, and kill never finish it, and reopening stays In progress.
6. Chooses the Comments candidate separately: article and comments stay distinct and are never merged or assumed to be the article; the same external flow applies to the chosen link.

**Emotional arc:** clear choice → handoff → quiet check-in → calm outcome.

**Design implication:** Proposals keep the reader in control of which outbound link opens and never infer completion from outside time or process kill; the external confirmation's UI form and behavior after kill/reopen remain open OQ-42 questions.
