# J1 — Maya's morning coffee (the daily calm read)

**Primary use case:** [UC-03](../use-case.md)

**Persona:** Maya · **Duration:** 6–8 minutes · **Device:** phone, installed PWA

**Goal:** Catch up on what is new without turning breakfast into a backlog-clearing shift.

| Stage | What Maya does | What she sees / feels | Design response |
| --- | --- | --- | --- |
| Open | Taps the app icon. | Feed appears quickly, showing the same cards exactly as left. There is no number anywhere — no badge on the icon, no count in the header. | Restore saved view as left; no automatic refresh; no counts in title/icon/header. |
| Scan | Scrolls down the newest-first list. | Titles are readable; source and time are small; tags give a hint of topic. Read cards are not cluttering the list (Show read is off). | Clean card hierarchy; no thumbnails fighting for attention; no metrics. |
| Decide | Opens one article about typography. | Reader opens calmly; the article is marked read. Back returns to the exact spot; the card is now dimmed in place instead of vanishing. | Mark read on open; hold card in place; preserve scroll. |
| Dismiss | Swipes left on a "weekly roundup" card from a high-volume feed. | A soft "Dismiss" label is revealed as the card moves, then it slides away. A small toast says "Dismissed · Undo". | Left swipe dismiss; threshold + underlay; undo; dismissal doesn't mark it read. |
| Save | Swipes right on a thoughtful essay. | Star fills in the card header. Card stays put. | Right swipe star; visible state; no jolt. |
| Wrap up | Scrolls to the end; the list simply ends. | "That's everything for now." No count of what remains; no guilt. | No infinite list that loops or demands; natural end; no unread counts. |
| Return later | Opens Favourites when she has time to read the essay. | Essay is there, readable and star-marked; it can be opened and read later. | Favourites library; show read default on. |

**Emotional arc:** mild curiosity → relaxed scanning → satisfaction at easy dismissal → calm closure.

**Success:** Maya closes the app without thinking "I'm behind". The noise she dismissed is gone; the thing she loved is saved.

---
