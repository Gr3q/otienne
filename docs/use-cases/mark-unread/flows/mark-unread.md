# F-06 — Mark article read / unread

1. Trigger: Reader More or card overflow → **Mark as unread** or **Mark as read**, as applicable.
2. Immediate feedback: Mark as unread clears saved progress and returns unread full-contrast style; Mark as read removes the progress line and marks finished (Read marker).
3. Result: an unread card stays visible and is included on the next explicit refresh even when Show read is off. A read card is hidden on the next explicit refresh when Show read is off. Defer, star, and dismiss states are unchanged.
4. Failure: revert the affected state/progress and show a brief message.

---
