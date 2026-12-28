# F-03 — Browse Feed & refresh

```mermaid
flowchart TD
    A[Open Feed] --> B{Saved Feed view exists?}
    B -- yes --> C[Restore exactly as left:<br/>same cards, order, filters, scroll, states<br/>No refresh]
    B -- no --> D[Show skeleton cards]
    D --> E[Initial load]
    E --> F{Result}
    F -- success, data --> G[Show cards newest first<br/>or empty state if none]
    F -- success, empty --> H[Empty state: No new articles / no sources yet]
    F -- failure --> K[Error state with Try again]
    R[Refresh control / pull-to-refresh / r key] --> S[Explicit refresh:<br/>fetch new articles, apply current controls]
    S --> T{Result}
    T -- success --> U{Any new cards?}
    U -- no --> X[Transient status: "Up to date"]
    U -- yes --> Y{Scrolled away from top?}
    Y -- no --> G
    Y -- yes --> V[Keep position; show text-only "New articles" pill]
    T -- failure --> W{Any saved cards?}
    W -- yes --> J[Keep cards + inline banner:<br/>Couldn't refresh · Try again]
    W -- no --> K
```

**Card list behavior:**
- Newest first, no grouping by source, no ranking; deferred (Read later) articles are excluded from Feed.
- Opening or resuming restores the saved Feed view exactly; no automatic refresh, freshness cue, or card movement.
- Infinite scroll loads more in pages; no "load more" button unless loading fails (then a retry row).
- Explicit refresh is available on Feed, , and Source view through the top-bar Refresh control, pull-to-refresh at the top (optional touch shortcut), keyboard `r` (desktop), and contextual empty-state Refresh actions. Later, Favourites, and Dismissed offer no refresh.
- While refreshing, existing cards stay and the control shows a busy state; announce "Refreshing…". On success, new cards at the top insert calmly; if the reader is scrolled away from the top, do not insert above the viewport — keep position and show a text-only pill **"New articles"** (no number). Tapping it scrolls to top and reveals them.
- If the refresh returns no new cards, show a transient **"Up to date"** status; it is action-result feedback, not a freshness cue or timestamp.
- End of list ends quietly with no "you're all caught up" count; optional subtle end marker.
- Read later and in-progress states stay attached to cards across refresh; deferred cards are not in Feed.

**States/messages:**

| State | Copy / behavior |
| --- | --- |
| Initial load (no saved view) | Skeleton cards (3–5), no spinner. |
| Reopen / resume (saved view) | Restored exactly as left; no refresh. |
| Empty (no unread or in progress, Show read off) | "You're all caught up. Nothing new right now." Action: Show read |
| Empty (no sources at all) | Heading "No sources yet"; copy "Feeds available to your account will appear here after you refresh." Actions: Refresh · Feed controls |
| Empty (waiting for first articles) | "Your feed is ready." Copy: "Nothing has arrived yet. New articles will show up here after you refresh." Action: Refresh |
| Refresh loading | Existing cards stay; Refresh control busy; "Refreshing…" announced. |
| Refresh result — no new cards | Transient status "Up to date"; no timestamp stored. |
| Refresh error with cache | Inline banner at top: "Couldn't refresh. Showing saved articles." Action: Try again |
| Load-more error | Row at bottom: "Couldn't load more." Action: Try again |
| Offline | Persistent slim banner: "Offline — showing saved articles. Changes will sync when you're back online." |

---
