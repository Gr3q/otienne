# F-04 — Show/hide read

```mermaid
flowchart TD
    A[Top bar Show read toggle] --> B{Current state}
    B -- off/hide read --> C[Turn on]
    C --> D[Read cards appear in place, dimmed,<br/>with Read indicator]
    B -- on/show read --> E[Turn off]
    E --> F[Read cards hidden immediately; unread and<br/>in-progress stay; anchor scroll to nearest card]
    D --> G[Preference remembered for this page]
    F --> G
```

| Step | Behavior |
| --- | --- |
| 1 | Toggle is in the top bar of Feed, Later, Favourites, Dismissed, Tag view, and Source view. It shows an eye icon + "Show read" label on wide screens; icon with accessible label on narrow screens. |
| 2 | The control clearly shows on/off state visually (not just colour): e.g. filled/pressed for on, outline for off, with text/tooltip "Show read". |
| 3 | Toggling updates the list instantly using loaded/cached data where possible; no full-page reload, no unread count. |
| 4 | Defaults: Feed, Tag views, and Source view = off (hide read/finished); Later, Favourites, and Dismissed = on (show all). Each page remembers its last toggle state. Off always keeps unread and in-progress cards visible. |
| 5 | Dismissed cards never appear because of this toggle; only the Dismissed page shows them. There is no second unread/in-progress toggle. |

**Edge cases:** toggling on when no read cards exist (no change, maybe empty state unchanged); toggling off scroll anchor; toggling while a card was just marked read (card may stay visible while its reader is open; see F-05).

---
