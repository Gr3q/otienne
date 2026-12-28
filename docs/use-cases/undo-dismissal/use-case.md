# UC-08 — Undo a dismissal immediately
- **Actor:** Reader
- **Goal:** Reverse an immediate dismissal.
- **Preconditions:** Just dismissed; snackbar visible (~6s).
- **Trigger:** Tap **Undo** in "Dismissed · Undo".
- **Main scenario:**
  1. Card returns to previous position with reading state/progress/read later/star unchanged.
  2. Snackbar closes; no count/reorder.
- **Extensions:** Undo works locally offline; after timeout recovery remains via Dismissed page Restore; if Undo after failure no-op.
- **Postconditions:** Article restored as before; no side effects.
