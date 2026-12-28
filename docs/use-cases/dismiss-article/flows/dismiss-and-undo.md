# F-07 — Dismiss + Undo

```mermaid
flowchart TD
    A[Card at rest] --> B{Trigger}
    B -- swipe left --> C[Card follows finger<br/>Dismiss underlay revealed]
    C --> D{Release past threshold?}
    D -- no --> E[Snap back; no change]
    D -- yes --> F[Commit dismissal]
    B -- overflow menu / Reader menu --> F
    F --> G[Dismissed state applied optimistically;<br/>reading/progress/read-later/star unchanged]
    G --> H[Card animates out of list<br/>or Reader closes to previous list]
    H --> I[Snackbar: Dismissed · Undo for ~6s]
    I --> J{Reader action}
    J -- Undo --> K[Restore previous position & state;<br/>dismissed reverted]
    J -- timeout/navigate --> L[Durable save confirmed]
    L --> M{Save result}
    M -- success --> N[Absent from Feed, Later, Favourites, Source;<br/>present on Dismissed]
    M -- offline --> O[Apply locally; queue; sync later (banner explains)]
    M -- failure --> P[Rollback card/state + error message<br/>Try again or dismiss?]
    P --> Q[Card returns with state restored]
```

1. Trigger: left swipe (underlay icon + "Dismiss"), overflow menu, Reader More; on Dismissed left swipe = Restore.
2. Commit past threshold: card collapses from current list; snackbar "Dismissed · Undo" ~6s (live region); reading state/progress/later/star preserved; excluded from every active list.
3. Undo restores original position/states; later recovery via Dismissed page Restore.
4. **Dismiss source specifics:** from Reader closes to previous list, removes card, Undo restores without reopening Reader; from Later removes from Later too (dismissed wins); from Favourites hides shelf; from Source view removes everywhere active; from Dismissed Restore returns per eligibility.
5. Offline/failure: apply locally/queue no per-item marker; failed queued action rolls back + message/Try again; failure online returns card + clear message.
