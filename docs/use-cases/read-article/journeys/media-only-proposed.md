# J19 — Maya plays a media-only item (proposed — OQ-42 validation)

> **Proposed — pending OQ-42 validation.** This journey is a proposal, not approved canonical behavior. Proposed states, labels, and verification rules are provisional; canonical rules and approved requirements are unchanged.

**Primary use case:** [UC-05](../use-case.md)

**Step mocks:** [M-154–M-157 storyboard](media-only-proposed-mocks.html)

**Persona:** Maya · **Duration:** one short audio item · **Device:** phone

1. Opens a media-only item: no in-app text; it stays unread and stub height or elapsed time never starts or finishes reading; Play is explicit.
2. Explicit Play starts the media and moves the item **In progress**; no timer, percentage, or reading-time pressure copy appears.
3. Pausing, leaving, backgrounding, locking, or killing the app before a verified natural end leaves it **In progress**; elapsed/outside time and an unverified end never mark it Read.
4. Only a verified natural end (playback actually reaches its natural end) or manual **Mark as read** finishes; read state appears quietly with no celebration.

**Emotional arc:** deliberate play → quiet state → no pressure from elapsed time.

**Design implication:** Proposed media reading is driven by explicit play and verified natural end or manual action, never by stub height, elapsed time, background, lock, or kill; the indicator for non-scroll in-progress content and natural-end verification remain open OQ-42 questions.
