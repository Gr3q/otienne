# J3 — Maya dismisses something by mistake

**Primary use case:** [UC-07](../use-case.md)

**Step mocks:** [M-47–M-50 storyboard](mistake-and-recovery-mocks.html)

**Persona:** Maya · **Duration:** 15 seconds

1. Maya swipes left on a card she meant to keep; card slides away with "Dismissed · Undo".
2. She taps Undo; card returns in place with reading state/progress/later/star unchanged.
3. Later, if she notices a dismissal after snackbar times out, she opens Account → Dismissed articles, finds it, taps Restore.
4. Restored card returns to eligible lists with all states intact; Dismissed page always available from Account → Dismissed articles.

**Design implication:** Undo for immediate mistakes; Dismissed page for deliberate recovery later. Dismissing must not alter reading state, progress, read later, or star.
