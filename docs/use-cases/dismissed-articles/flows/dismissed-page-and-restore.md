# F-09 — Dismissed page & Restore

```mermaid
flowchart TD
    A[Open Dismissed page] --> B{Dismissed cards exist?}
    B -- no --> C[Empty state: Nothing dismissed yet<br/>Explain swipe left]
    B -- yes --> D[Show dismissed cards, newest dismissed first<br/>Show read defaults on]
    D --> E{Reader action}
    E -- Restore button/menu --> F[Restore optimistically]
    E -- swipe left contextual --> F
    F --> G[Card leaves Dismissed with Undo snackbar]
    G --> H[Card returns to Feed if unread or Show read on;<br/>Favourites if starred; states preserved]
    E -- Star/Unstar --> I[Update icon, stay on Dismissed]
    D --> J[Open card -> Reader; back returns to Dismissed]
```

- Dismissed cards can be starred/unstarred and opened in Reader (opening still marks read, which affects Show read on Dismissed).
- Restore returns previous read/star states unchanged.
- Undo after restore re-dismisses immediately.
- Dismissed page shares the same top bar controls as Feed (Show read, Tags, Add feed? Add feed can remain available) and bottom navigation.

---
