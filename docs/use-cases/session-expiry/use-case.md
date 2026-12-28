# UC-16 — Session expires mid-task

- **Actor:** Reader
- **Goal:** Continue after SSO session expiry without losing context.
- **Preconditions:** Reader signed in, using app; session expires in background.
- **Trigger:** Next action requires a valid session.
- **Main scenario:**
  1. App preserves current screen/input state.
  2. App shows "Your session expired. Sign in again to continue." with Sign in.
  3. Sign-in completes via SSO; app returns to the exact context (e.g., open article or any unsaved form input; in Epoch 1 also a half-filled Add feed form).
  4. The pending action either continues or is clearly shown as not yet applied; no silent loss.
- **Extensions:** Reader cancels → remains on a read-only view if cached? (Decision: keep current screen visible but actions prompt again; cached content remains visible until sign-out.)
- **Postconditions:** Reader resumes without losing work.
