# F-21 — Read later and reading progress

```mermaid
flowchart TD
    A[Open an unread article] --> B{Content fits without scrolling?}
    B -- yes --> C[Mark read]
    B -- no --> D[Stay unread at top]
    D --> E{User-driven scroll?}
    E -- no --> F[Close: stays unread, no progress bar]
    E -- yes --> G[Move to In progress; save position;<br/>show quiet progress line]
    G --> H{Reader actions}
    H -- tap bookmark --> I[Save to Later:<br/>leaves Feed only; stays in Source/Favourites]
    H -- reach end --> J[Mark read; remove from In progress;<br/>if saved, stay in Read later until removed]
    H -- back --> K[Card keeps progress line in lists;<br/>Later shows it under In progress if not saved]
    I --> L[Later page: two sections]
    K --> L
    J --> L
    L --> M[Read later: explicit saved items<br/>newest saved first]
    L --> N[In progress: started, unfinished, not saved<br/>most recently read first]
    N --> O[Open: resume at saved position]
    M --> O
    O --> J
    M -- Remove from Later --> P[Undo; returns to Feed next refresh if eligible]
```

1. Reading progress: opening article stays unread at top; first user-driven scroll (any actual movement) starts in progress + records position; progress line in-progress cards; Reader restores position/quiet indicator; reaching end/content fitting marks read; manual read/unread; Mark unread clears progress.
2. Read later: Reader bookmark, card overflow, right swipe toggle. Deferring removes Feed only; stays Source/Favourites where eligible; appears Later → Read later (newest saved first) even if later finished until removed; "Saved to Later · Undo" on Feed.
3. Later tab: **Read later** + **In progress** sections; no duplicates; In progress = started-unfinished non-dismissed not deferred (most recently read first), remains Feed where eligible; Show read default on; no Refresh/counts.
4. Remove from Later Undo preserves states; returns Feed next explicit refresh if eligible, else Source/Favourites. Finish removes In progress; if deferred stays Read later.
5. Dismiss excludes Later/preserves defer/progress; restore returns Later if deferred. Offline queue/rollback; no percentages/timers/notifications.
