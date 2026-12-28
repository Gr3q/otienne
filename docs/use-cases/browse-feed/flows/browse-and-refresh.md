# F-03 — Browse Feed & refresh

```mermaid
flowchart TD
    A[Open Feed] --> B{Saved Feed view exists?}
    B -- yes --> C[Restore exactly as left:<br/>same cards, order, filters, scroll, states<br/>No refresh]
    B -- no --> D[Show skeleton cards]
    D --> E[Initial load]
    E --> F{Result}
    F -- success, data --> G[Show cards newest first<br/>or empty state if none]
    F -- success, empty --> H[Empty state: No new articles / Add feed]
    F -- failure --> K[Error state with Try again]
    R[Pull-to-refresh at top] --> S[Explicit refresh:<br/>fetch new articles, apply current controls]
    S --> T{Result}
    T -- success --> U{Scrolled away from top?}
    U -- no --> G
    U -- yes --> V[Keep position; show text-only "New articles" pill]
    T -- failure --> W{Any saved cards?}
    W -- yes --> J[Keep cards + inline banner:<br/>Couldn't refresh · Try again]
    W -- no --> K
```

**Card list behavior:**
- Newest first, no grouping by source, no ranking.
- Opening or resuming restores the saved Feed view exactly; no automatic refresh, freshness cue, or card movement.
- Infinite scroll loads more in pages; no "load more" button unless loading fails (then a retry row).
- Pull-to-refresh is the only refresh action for now; it fetches new articles and applies Show read and First X. No visible refresh icon in the top bar (OQ-38).
- If an explicit refresh finds new articles while the reader is scrolled away from the top, do not insert above the viewport; show a text-only pill **"New articles"** (no number). Tapping scrolls to top and reveals them.
- Pull-to-refresh at the top inserts new cards calmly.
- End of list ends quietly with no "you're all caught up" count; optional subtle end marker.

**States/messages:**

| State | Copy / behavior |
| --- | --- |
| Initial load (no saved view) | Skeleton cards (3–5), no spinner. |
| Reopen / resume (saved view) | Restored exactly as left; no refresh. |
| Empty (no unread, Show read off) | "You're all caught up. Nothing new right now." Actions: Show read · Add feed |
| Empty (no feeds at all) | "Nothing here yet. Add a feed to start building your reading list." Action: Add feed |
| Empty (waiting for first articles) | "Your feed is ready." Copy: "Nothing has arrived yet. New articles will show up here after you refresh." Action: Refresh |
| Refresh error with cache | Inline banner at top: "Couldn't refresh. Showing saved articles." Action: Try again |
| Load-more error | Row at bottom: "Couldn't load more." Action: Try again |
| Offline | Persistent slim banner: "Offline — showing saved articles" |

---
