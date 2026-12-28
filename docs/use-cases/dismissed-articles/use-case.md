# UC-09 — Browse and restore dismissed articles
- **Actor:** Reader
- **Goal:** Review dismissed articles and restore them when needed.
- **Trigger:** Account menu → **Dismissed articles**.
- **Main scenario:**
  1. Dismissed shows all dismissed cards (subject to Show read, default on), newest dismissed first; same card layout with reading state/progress/read later/star visible.
  2. Restore via button/menu or contextual left swipe; returns to Feed next explicit refresh if eligible (included/not deferred/Show read/within First X), Later if deferred, Favourites if starred, always Source view; states unchanged.
  3. Restore shows "Restored · Undo"; Undo re-dismisses.
- **Extensions:** Right swipe Read later/Remove from Later; card opens Reader; empty state "Nothing dismissed" + Go to Feed; no bulk clear Version 0.
- **Postconditions:** Dismissed state removed when restored; all other states preserved; no counts.
