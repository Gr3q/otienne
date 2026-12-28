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

**Dismiss source specifics:**

| Source | Behavior after commit |
| --- | --- |
| Feed / Later / Source swipe left | Card collapses out; list below shifts up smoothly; Undo restores at original spot/section. |
| Favourites swipe left | Card leaves Favourites; Undo brings it back. |
| Card overflow menu → Dismiss | Same as swipe; no gesture needed. |
| Reader More → Dismiss | Reader closes to previous list, card removed there; Undo restores card without reopening reader. |
| Dismissed page swipe left | Contextual **Restore** instead of Dismiss (F-09). |

**Undo rules:** Undo available ~6s in snackbar. If the user navigated away within that window, Undo is no longer shown unless the restore action can still apply cleanly; Dismissed page always provides Restore. If Undo is pressed while offline, it reverts locally and cancels pending dismissal.

**Failure:** If dismissal cannot be saved while online, restore the card with a brief error toast: *"Couldn't dismiss that. Try again."* Reading state, progress, read later, and star remain as before. If offline, show as pending/saved locally and sync when possible; if it later fails, restore with explanation (F-15).

---
