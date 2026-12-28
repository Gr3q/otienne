# F-21 — Read later and reading progress

```mermaid
flowchart TD
    A[Open an unread article] --> B{Content fits without scrolling?}
    B -- yes --> C[Mark read]
    B -- no --> D[Stay unread at top]
    D --> E{Meaningful scroll?}
    E -- no --> F[Close: stays unread, no progress bar]
    E -- yes --> G[Move to In progress; save position;<br/>show quiet progress line]
    G --> H{Reader actions}
    H -- tap bookmark --> I[Save to Later:<br/>leaves Feed only; stays in Source/Tag/Favourites]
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

| Step | Reader sees / does | Behavior |
| --- | --- | --- |
| 1 | Opens a long article | Article stays unread at the top; no progress bar yet. Seeing a long reading time and closing leaves it unread with no cleanup. |
| 2 | Scrolls past the opening screen | Article becomes in progress; position is saved; a quiet progress line appears on the card and a slim indicator in Reader. |
| 3 | Taps the bookmark in Reader, card overflow, or swipes right | Toggles Read later / Remove from Later. Deferring removes from Feed only; it remains in Source, Tag, and Favourites where eligible. |
| 4 | Opens Later from the bottom navigation | Two sections: **Read later** (explicitly saved; unread, in progress, or read) and **In progress** (started, unfinished, not explicitly saved). No item appears twice; no counts. |
| 5 | Taps an in-progress or saved item | Reader restores the saved position and shows the quiet progress indicator. Reaching the end marks read. A saved item stays in Read later until removed; an unsaved item leaves In progress when finished. |
| 6 | Removes from Later | Undo snackbar. Reading state, progress, star, and dismiss unchanged. Returns to Feed on the next explicit refresh if eligible; otherwise remains available in Source/Tag/Favourites. |
| 7 | Dismisses an in-progress or saved article | Card moves to Dismissed only; states preserved. Restore returns to Later if saved, Feed if eligible and not saved, and Favourites if starred. |
| 8 | Connectivity drops | State/progress changes queue optimistically and sync on reconnect; no new content fetches and no notifications. |

**Notes:** Reading progress is based on scroll position, not time. No percentages, timers, streaks, rankings, recommendations, or notifications are derived from it. Progress starts only after a meaningful scroll; opening and leaving at the top does not create an in-progress item.

---
