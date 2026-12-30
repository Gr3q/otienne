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

1. Device goes offline → slim banner **"Offline — showing saved articles. Changes will sync when you're back online."**
2. Cached cards/Reader available; cached reading follows the same reading-state rules as online (opening stays unread until the first user-driven scroll; end/fit as applicable); uncached article shows metadata + "This article isn't available offline. Try again when you're connected." + Open original when online.
3. Actions queued locally: reading state/progress/read later/star/dismiss apply optimistically; **no per-item pending marker**; Undo local cancels pending; never blocking spinner.
4. Reconnect: banner clears; queued actions sync in order; never fetches new articles/refreshes; failures roll back affected item + brief explanation/Try again; repeated taps never duplicate; offline/rollback announced politely.
5. Sign-out with pending covered by F-02/AUTH-08 explicit list.
