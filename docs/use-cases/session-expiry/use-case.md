# UC-16 — Session expires mid-task
- **Actor:** Reader
- **Goal:** Continue current task after session expiry without losing context.
- **Trigger:** Session genuinely expires or is rejected by the backend mid-use; network-related, timeout, or inconclusive validation is treated as offline, not as expiry.
- **Main scenario:**
  1. App preserves current screen/open article/scroll/any unsaved form input (Post-Version 0 Add feed form). If saved access can silently renew the session, app continues/retries without prompting; network/timeout/inconclusive renewal failure is treated as offline with cached content + offline indicator.
  2. When silent renewal cannot complete because saved access is missing, genuinely rejected/expired, or interactive sign-in/redirect/MFA is required, dialog "Your session expired" / "Sign in again to continue where you left off." opens with Sign in (the backend's sign-in method returns exact context) and Not now.
  3. Pending action continues/retries or clearly shows not yet applied; no silent loss.
- **Extensions:** Action-triggered copy "Sign in again to save this change."; Not now leaves cached content visible read-only, next sync action prompts again; focus trapped/Escape or Android Back Not now/return focus.
- **Postconditions:** Context preserved; reader re-authenticated; no private content leaked.
