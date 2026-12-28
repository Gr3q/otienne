# J1 — Maya's morning coffee (the daily calm read)

**Primary use case:** [UC-03](../use-case.md)

**Persona:** Maya · **Duration:** 6–8 minutes · **Device:** phone, installed PWA

**Goal:** Catch up on what is new without turning breakfast into a backlog-clearing shift.

| Stage | What Maya does | What she sees / feels | Design response |
| --- | --- | --- | --- |
| Open | Taps the app icon. | Feed appears quickly, showing the same cards exactly as left. There is no number anywhere — no badge on the icon, no count in the header. | Restore saved view as left; no automatic refresh; no counts in title/icon/header. |
| Scan | Scrolls down the newest-first list. | Titles are readable; source and time are small; tags give a hint of topic. Read cards are not cluttering the list (Show read is off); in-progress cards show a quiet progress line. | Clean card hierarchy; no thumbnails fighting for attention; no metrics or percentages. |
| Decide | Opens one article about typography and reads the first screen, then backs out. | Reader opens calmly; after a meaningful scroll it becomes in progress, with its place remembered. Back returns to the exact spot; the card shows a quiet progress line and stays in place. | No mark-read-on-open; meaningful scroll starts progress; hold card in place; preserve scroll. |
| Dismiss | Swipes left on a "weekly roundup" card from a high-volume feed. | A soft "Dismiss" label is revealed as the card moves, then it slides away. A small toast says "Dismissed · Undo". | Left swipe dismiss; threshold + underlay; undo; dismissal doesn't mark it read. |
| Save | Swipes right on a thoughtful essay. | Card is saved to Later and leaves Feed with a quiet Undo; the star button remains visible if she wants to favourite it too. | Right swipe Read later; separate star button; no jolt; no counts. |
| Wrap up | Scrolls to the end; the list simply ends. | "That's everything for now." No count of what remains; no guilt. | No infinite list that loops or demands; natural end; no unread counts. |
| Return later | Opens Later when she has time. | The essay is under Read later; opening it resumes where she stopped with a quiet progress indicator. | Later sections; reading progress/resume; no pressure. |

**Emotional arc:** mild curiosity → relaxed scanning → satisfaction at easy dismissal → calm closure.

**Success:** Maya closes the app without thinking "I'm behind". The noise she dismissed is gone; the thing she loved is saved.

---
