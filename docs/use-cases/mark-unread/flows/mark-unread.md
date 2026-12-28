# F-06 — Mark article read / unread

1. Trigger: Reader More or card overflow → **Mark as unread** / **Mark as read**, as applicable (desktop `u`).
2. Immediate feedback: Mark as unread clears saved progress, restores unread full-contrast style; Mark as read removes progress line + Read marker/read style; optimistic save.
3. Result: unread card stays visible/included next explicit refresh even Show read off; read card hidden next explicit refresh when Show read off; defer/star/dismiss unchanged.
4. Failure: revert affected state/progress + brief message; no count/ordering change.
