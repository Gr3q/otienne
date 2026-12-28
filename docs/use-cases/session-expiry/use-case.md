# UC-16 — Session expires mid-task
- **Actor:** Reader
- **Goal:** Continue current task after session expiry without losing context.
- **Trigger:** Session expires mid-use.
- **Main scenario:**
  1. App preserves current screen/open article/scroll/any unsaved form input (Post-Version 0 Add feed form).
  2. Dialog "Your session expired. Sign in again to continue." with Sign in (the backend's sign-in method returns exact context) and Not now.
  3. Pending action continues/retries or clearly shows not yet applied; no silent loss.
- **Extensions:** Action-triggered copy "Sign in again to save this change."; Not now leaves cached content visible read-only, next sync action prompts again; focus trapped/Escape Not now/return focus.
- **Postconditions:** Context preserved; reader re-authenticated; no private content leaked.
