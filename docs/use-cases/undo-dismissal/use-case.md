# UC-08 — Undo a dismissal immediately

- **Actor:** Reader
- **Goal:** Recover from an accidental dismiss.
- **Preconditions:** A dismiss action just occurred and the Undo snackbar is still visible.
- **Trigger:** Taps Undo.
- **Main scenario:**
  1. Card returns to the list position and page it was removed from (or the current list if navigated away within the window and the card belongs there).
  2. Dismissed state is reverted; reading state, progress, read later, and star are unchanged.
  3. Snackbar dismisses.
- **Extensions:** If Undo itself fails, card stays restored locally and an error explains retry; or reverts consistently (product rule: show error and keep a way to retry restoring from Dismissed page).
- **Postconditions:** Article is no longer dismissed.
