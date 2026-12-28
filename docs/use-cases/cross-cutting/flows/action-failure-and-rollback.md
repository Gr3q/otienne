# F-15 — Action failure & rollback

Applies to reading state/progress, read later, star, dismiss/restore, and Post-Version 0 add-feed requests.

1. Optimistic visual change immediately.
2. Online save failure:
   - Affected card/list state reverts to last confirmed (brief gentle animation if appropriate).
   - Short message: *"Couldn't dismiss that. Try again."* / *"Couldn't save that. Try again."* / *"Couldn't save your place. Try again."*
   - Retry via snackbar where possible or repeat action; form fields never cleared.
   - Undo after failure no-op.
3. Offline: do not roll back; queue and follow F-14 (no per-item pending marker; banner explains).
4. Prevent double-submitting rapid repeated actions; no conflicting duplicates.
5. Same-card contradictory pending actions: latest user intent wins/replaces earlier pending action.
