# F-03 — Browse Feed & refresh

```mermaid
flowchart TD
    A[Open Feed] --> B{Cache available?}
    B -- yes --> C[Show cached cards immediately]
    B -- no --> D[Show skeleton cards]
    C --> E[Quiet refresh]
    D --> E
    E --> F{Result}
    F -- success, data --> G[Show cards newest first<br/>or empty state if none]
    F -- success, empty --> H[Empty state: No new articles / Add feed]
    F -- failure --> I{Any cached cards?}
    I -- yes --> J[Keep cards + inline banner:<br/>Couldn't refresh · Try again]
    I -- no --> K[Error state with Try again]
    L[Pull-to-refresh / top-bar refresh] --> E
```

**Card list behavior:**
- Newest first, no grouping by source, no ranking.
- Infinite scroll loads more in pages; no "load more" button unless loading fails (then a retry row).
- While scrolled down, arriving new articles do not insert above the viewport. A text-only pill at the top appears: **"New articles"** (no number). Tapping it scrolls to top and reveals them.
- Pull-to-refresh at top inserts new cards immediately.
- End of list ends quietly with no "you're all caught up" count; optional subtle end marker.

**States/messages:**

| State | Copy / behavior |
| --- | --- |
| Initial loading | Skeleton cards (3–5), no spinner. |
| Empty (no unread, Show read off) | "You're all caught up. Nothing new right now." Actions: Show read · Add feed |
| Empty (no feeds at all) | "Nothing here yet. Add a feed to start building your reading list." Action: Add feed |
| Refresh error with cache | Inline banner at top: "Couldn't refresh. Showing saved articles." Action: Try again |
| Load-more error | Row at bottom: "Couldn't load more." Action: Try again |
| Offline | Persistent slim banner: "Offline — showing saved articles" |

---
