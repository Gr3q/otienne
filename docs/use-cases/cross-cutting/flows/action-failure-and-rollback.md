# F-15 — Action failure & rollback

Applies to reading state, progress, read later, star, dismiss, restore, and (in Epoch 1) add-feed requests.

1. Optimistic visual change happens immediately.
2. If saving fails while online:
   - Card/list state reverts to the last confirmed state (possibly with a brief, gentle animation).
   - A short message explains what happened: *"Couldn't dismiss that. Try again."* / *"Couldn't save that. Try again."* / *"Couldn't save your place. Try again."*
   - Retry is available via snackbar action where possible or by repeating the action; form fields are never cleared.
   - If the user attempts Undo after a failure, no-op.
3. If offline: do not roll back; mark pending and follow F-14.
4. Prevent double-submitting actions (e.g., rapid repeated dismiss/star) so repeated taps do not conflict or duplicate.
5. Ordering: if a later action on the same card contradicts an earlier pending action, the latest user intent wins and earlier pending action is replaced.

---
