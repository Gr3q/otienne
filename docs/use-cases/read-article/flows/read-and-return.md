# F-05 — Read article & return

```mermaid
flowchart TD
    A[Tap a card] --> B[Open Reader S-06]
    B --> C[Article marked read; read style saved]
    C --> D[Reader loads content/tags/meta]
    D --> E{Content available?}
    E -- yes --> F[Show article]
    E -- cached only --> G[Show cached + offline note]
    E -- no content --> H[Show metadata + unavailable explanation<br/>Retry / Open original]
    F --> I[Reader taps Back or gestures back]
    G --> I
    H --> I
    I --> J[Return to previous list at same scroll position]
    J --> K[Card remains in place, now dimmed/Read<br/>even if Show read is off]
    K --> L[Next explicit refresh:<br/>read card hidden if Show read off]
```

| Step | Behavior |
| --- | --- |
| 1 | Tap/click card or press Enter/o on focused card. |
| 2 | Reader opens immediately; content shows title, source feed, published time, all tags, body, Open original. |
| 3 | Article is marked read as soon as the Reader opens. If saving fails, read state reverts and no incorrect state is left (see F-15). |
| 4 | Back (button, swipe-back where the platform supports it, Escape on desktop) returns to the same list page, Show read state, and scroll position. |
| 5 | The card remains in place dimmed with a Read marker until the next explicit refresh; it must not disappear under the returning reader's eyes. |
| 6 | Opening from a Tag view, Favourites, or Dismissed returns to that page. |

**Reader actions:** Star/Unstar; More → Mark as unread, Dismiss, Open original. Tapping a tag chip opens its Tag view (S-07); Back from there returns to the Reader or list as appropriate (decide: reader remains underneath; Back from Tag view returns to reader).

---
