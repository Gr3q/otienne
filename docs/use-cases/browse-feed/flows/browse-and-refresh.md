# F-03 — Browse Feed & refresh

```mermaid
flowchart TD
    A[Open Feed] --> B{Saved Feed view exists?}
    B -- yes --> C[Restore exactly as left:<br/>same cards, order, filters, scroll, states<br/>No refresh]
    B -- no --> D[Show skeleton cards]
    D --> E[Initial load:<br/>pull snapshot once if none on device]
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
    T -- partial source failure --> M[Apply successful updates]
    M --> N{Any visible cards?}
    N -- yes --> J[Keep cards + inline banner:<br/>Couldn't refresh · Try again]
    N -- no --> K
    T -- failure --> W{Any saved cards?}
    W -- yes --> J
    W -- no --> K
```

**Card list behavior:**
- Newest-first, no grouping by source/ranking; deferred excluded from Feed.
- Opening/resuming a saved Feed view restores it exactly; no auto-refresh/freshness cue/card movement. A first load with no local snapshot pulls once automatically to create it; no sources after that shows the empty state.
- Infinite scroll loads in pages; no load-more button unless failure (retry row); end ends quietly with optional subtle marker, no "caught up" count.
- Explicit refresh: top-bar Refresh (Feed/Source), pull-to-refresh at list top on touch, desktop `r`, contextual empty-state actions. Later/Favourites/Dismissed no refresh.
- Refreshing: existing cards stay, control busy, announce "Refreshing…". Pull at list top shows Pull to refresh → Release to refresh → Refreshing… and top-bar Refresh stays available. New cards at top fade/settle in over the standard motion duration while existing cards shift smoothly for fewer than a screenful of arrivals; a screenful or more crossfade the list instead of fast movement; restored content does not animate; reduced motion instant. If scrolled away, keep position + text-only "New articles" pill (no number) scrolls top. Scrolling about three screens deep reveals a labelled Back to top floating control; a screenful or more new top cards crossfade the list instead of shifting it quickly.
- Zero new: transient "Up to date" (action-result feedback, not freshness cue/timestamp). Error with cache: inline banner "Couldn't refresh. Showing saved articles." + Try again. Partial source failure applies successful updates and shows the same banner instead of "Up to date"; with no visible cards it shows the error state. Read later/in-progress states stay attached across refresh.

**States/messages:**

| State | Copy / behavior |
| --- | --- |
| Initial load (no saved view) | Skeleton cards 3–5; no spinner; pulls initial snapshot once when none exists on device |
| Reopen/resume | Restored exactly as left; no refresh |
| Empty (no unread/in-progress, Show read off) | "You're all caught up. Nothing new right now." Action: Show read |
| Empty (no sources at all) | Heading "No sources yet"; copy "Feeds available to your account will appear here after you refresh." Actions: Refresh · Feed controls |
| Empty (waiting first articles) | "Your feed is ready." / "Nothing has arrived yet. New articles will show up here after you refresh." Action: Refresh |
| Refresh loading | Cards stay; control busy; "Refreshing…" announced |
| Refresh result zero | Transient "Up to date"; no timestamp |
| Refresh error with cache | Inline banner "Couldn't refresh. Showing saved articles." + Try again |
| Partial source failure | Successful updates applied; same inline banner instead of "Up to date"; no visible cards → error state |
| Initial snapshot partial failure | Visible cards + inline banner; no visible cards → error state whose Try again refreshes the failed sources |
| Load-more error | Bottom row "Couldn't load more." + Try again |
| Offline | Slim banner "Offline — showing saved articles. Changes will sync when you're back online." |
