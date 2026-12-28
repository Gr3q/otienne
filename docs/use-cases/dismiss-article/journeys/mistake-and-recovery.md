# J3 — Maya dismisses something by mistake

**Primary use case:** [UC-07](../use-case.md)

**Persona:** Maya · **Duration:** 15 seconds

1. Maya swipes left on a card she meant to open. It disappears and a toast appears: **"Dismissed · Undo"**.
2. She taps Undo within the toast window. The card returns to its original position; nothing else changes about its read/star state.
3. A week later she remembers another article she dismissed deliberately. She opens **Dismissed** from the bottom navigation. There it is, still unread, with its tags.
4. She taps **Restore**. The card slides out of Dismissed with an Undo toast and returns to Feed and, if starred, Favourites. Its unread state was preserved because dismissing never marked it read.

**Design implication:** Undo for immediate mistakes; Dismissed page for deliberate recovery later. Dismissing must not alter read state.

---
