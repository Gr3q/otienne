# UC-09 — Browse and restore dismissed articles

- **Actor:** Reader
- **Goal:** Revisit something previously dismissed and optionally bring it back.
- **Preconditions:** At least one dismissed article may exist.
- **Trigger:** Selects Dismissed from navigation.
- **Main scenario:**
  1. Dismissed page shows dismissed cards (same card layout; Show read defaults to on; reading state, progress, read-later state, and star state remain visible).
  2. Reader taps Restore (button/menu or contextual left swipe).
  3. Card is removed from Dismissed with an Undo snackbar.
  4. The article returns to Feed on the next explicit refresh if eligible (included source, not deferred, unread/in progress or Show read on when read), to Later if deferred, and to Favourites if starred; reading state, progress, read-later, and star are unchanged.
- **Extensions:**
  - *1a. No dismissed articles:* empty state explains what Dismissed is and how cards get here.
  - *1b. Reader stars/unstars or read-laters a dismissed card:* state updates and persists; card stays on Dismissed.
- **Postconditions:** Article is active again; Undo can re-dismiss briefly.
