# F-08 — Star / unstar

```mermaid
flowchart TD
    A[Card or Reader] --> B{Trigger}
    B -- swipe right --> C{Currently starred?}
    B -- star button / menu --> C
    C -- no --> D[Star immediately; icon fills; optimistic save]
    C -- yes --> E[Unstar immediately; icon empties; optimistic save]
    D --> F{Context}
    E --> F
    F -- Feed/Tag/Dismissed --> G[Card stays in place; state visible]
    F -- Favourites unstar --> H[Card collapses out with Undo snackbar]
    F -- Reader --> I[Icon updates in header]
    G --> J{Save result}
    H --> J
    I --> J
    J -- success --> K[State persists/syncs]
    J -- offline --> L[Pending; syncs later]
    J -- failure --> M[Rollback icon/state + brief error]
```

- On Feed/Tag views, starring does not change list membership.
- On Favourites, unstarring removes the card with a ~6s Undo snackbar.
- On Dismissed, starring/unstarring changes the star icon only; card stays on Dismissed. If restored, it appears in Favourites if starred.
- Dismissing hides a starred card from Favourites too (DIS-03/FAV-04); star remains preserved.

---
