# F-06 — Mark article unread

1. Trigger: Reader More menu → **Mark as unread**; or read card's overflow menu → **Mark as unread**.
2. Immediate feedback: card/reader state flips to unread; Read marker disappears; full-contrast styling returns.
3. Result: the card is unread again immediately; it stays visible and will be included on the next explicit refresh even when Show read is off. In Favourites/Dismissed it remains in place (Show read on); in a Tag view it appears according to Show read.
4. Undo: not strictly required because toggling read/unread is visible and reversible via the same menu; if a failure occurs, revert style and show a brief message.

---
