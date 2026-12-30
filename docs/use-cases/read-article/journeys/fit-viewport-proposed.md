# J17 — Maya opens a short article that fits the screen (proposed — OQ-42 validation)

> **Proposed — pending OQ-42 validation.** This journey is a proposal, not approved canonical behavior. Current canonical behavior remains: content fitting without scrolling marks read on open; this proposed flow would replace it only if OQ-42 validation accepts the change.

**Primary use case:** [UC-05](../use-case.md)

**Step mocks:** [M-140–M-147 storyboard](fit-viewport-proposed-mocks.html)

**Persona:** Maya · **Duration:** 30 seconds for a short article · **Device:** phone

1. Opens a fit-viewport article: it remains unread while layout settles; dwell starts only after settled layout.
2. Immediate accidental Back before the glance floor returns to Feed with the article still unread and no prompt.
3. In the ambiguous dwell band, Back shows the proposed leave prompt: **Mark as read**, **Mark in progress**, **Keep unread** (safe default); quiet, non-timing, no timer or percentage.
4. Chooses **Mark in progress**: creates In progress with no scroll offset and places it under Later → In progress; quiet indicator representation is an open OQ-42 question.
5. Active visible+focused dwell above the confidence threshold marks Read automatically with no celebration; background, lock, or blur pauses dwell.
6. Background, lock, or process kill before the threshold leaves it unread on return; outside time is not counted and kill never finishes.
7. A late image, font, or layout change makes the page scrollable before a decision: pre-settle fit dwell is discarded, classification waits for settled layout, and the approved scrollable rule applies (first user-driven scroll starts In progress); layout shift alone never marks read.
8. Manual Mark read/unread always works; Mark unread clears progress and returns the article to unread.

**Emotional arc:** glance → brief choice → quiet finish or clear progress → no pressure.

**Design implication:** Proposed fit-page handling must stay subordinate to validation: leave-prompt copy/form, dwell bands/formula, and the in-progress indicator for no-scroll content are open questions; the current canonical content-fits-marks-read rule is unchanged until OQ-42 decides.
