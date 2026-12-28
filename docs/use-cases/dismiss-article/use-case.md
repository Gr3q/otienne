# UC-07 — Dismiss a card with a swipe
- **Actor:** Reader
- **Goal:** Remove an article from all active lists without marking it read.
- **Trigger:** Swipe left on active list, overflow, Reader menu.
- **Main scenario:**
  1. Dismiss preserves reading state/progress/read later/star; removes card from current active list with calm animation.
  2. Snackbar "Dismissed · Undo" ~6s restores original position/states.
  3. Card excluded from Feed/Later/Favourites/Source; shown only Dismissed page.
- **Extensions:**
  - *Reader dismiss:* closes to previous list, removes card there; Undo restores without reopening Reader.
  - *Offline:* apply locally/queue; no per-item marker; banner explains; failed queued action rolls back + Try again.
  - *Failure:* card returns + clear message/retry.
- **Postconditions:** Dismissed durable; other states preserved; no unread counts.
