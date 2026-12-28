# F-14 — Offline reading & queued actions

```mermaid
flowchart TD
    A[Device goes offline] --> B[Show slim banner:<br/>Offline — showing saved articles. Changes will sync when you’re back online.]
    B --> C[User reads cached cards / opens cached article]
    B --> D[User swipes/acts on cards]
    D --> E[Update UI optimistically<br/>Apply locally; no per-item marker]
    E --> F{Undo tapped?}
    F -- yes --> G[Undo locally; no pending action]
    F -- no --> H[Keep action queued]
    C --> I[Online returns]
    H --> I
    I --> J[Banner clears; sync queued actions]
    J --> K{Results}
    K -- all success --> L[Settle quietly]
    K -- some fail --> M[Rollback affected items + explain<br/>Try again / dismiss message]
```

- Cached content shows; uncached article opens metadata with "This article isn't available offline. Try again when connected." + Open original (when online). Reading state, reading progress, read-later, star, and dismiss changes queue optimistically; progress starts only after meaningful scroll.
- No per-item pending marker appears; the offline banner explains that changes will sync when back online. Never a blocking spinner.
- Sign-out with pending changes is covered by F-02 and OQ-13 (resolved): the confirmation explicitly lists what has not synced before offering Keep me signed in / Sign out anyway.
- Reconnect syncs queued reader actions (reading state, progress, read later, star, dismiss) only; it never fetches new articles or refreshes a list automatically.

---
