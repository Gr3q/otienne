# F-05 — Read article & return

```mermaid
flowchart TD
    A[Tap a card] --> B[Open Reader S-06]
    B --> C{Content fits without scrolling?}
    C -- yes --> D[Mark read]
    C -- no --> E[Stay unread at top]
    E --> F{Meaningful scroll?}
    F -- yes --> G[Move to In progress; save position<br/>show quiet progress indicator]
    F -- no --> H[Back at top: stays unread, no bar]
    G --> I{Reach end?}
    I -- yes --> D
    I -- no --> J[Back: in-progress card keeps progress line]
    D --> K[Back: read card stays dimmed in place]
    J --> L[Next explicit refresh: card stays if Show read off]
    K --> M[Next explicit refresh: hidden if Show read off]
    H --> N[Stays in Feed as unread]
```

| Step | Behavior |
| --- | --- |
| 1 | Tap/click card or press Enter/o on focused card. |
| 2 | Reader opens immediately; content shows title, source feed, published time, read time/word count when available, all tags, body, Read later bookmark, Star, More, and Open original. Reading settings apply typography/spacing/width, progress visibility, and immersive mode; More includes Contents when headings exist; footnote links work with return-to-position. |
| 3 | Opening alone keeps the article unread at the top. If the whole article fits without scrolling, it marks read immediately; otherwise the first meaningful scroll (about one viewport) moves it to in progress and starts position tracking. If saving fails, the affected state reverts (see F-15). |
| 4 | While reading, progress is remembered and a quiet indicator appears. Reaching the end marks read; manual Mark as read/unread is available. |
| 5 | Back (button, swipe-back where the platform supports it, Escape on desktop) returns to the same list page, Show read state, and scroll position. An in-progress card stays in place with its progress line. |
| 6 | A card that became read stays in place dimmed with a Read marker until the next explicit refresh; it must not disappear under the returning reader's eyes. |
| 7 | Opening from Later, a Tag view, Favourites, Dismissed, or Source view returns to that page. |

**Reader actions:** Read later bookmark (toggle); Star/Unstar; More → Mark as read/unread, Dismiss, Open original. Tapping a tag chip opens its Tag view (S-07); Back from there returns to the Reader or list as appropriate. External Share article is later scope; no social features.

---
