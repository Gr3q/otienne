# F-08 — Star / unstar

```mermaid
flowchart TD
    A[Card or Reader] --> B{Trigger}
    B -- star button / menu --> C{Currently starred?}
    C -- no --> D[Star immediately; icon fills; optimistic save]
    C -- yes --> E[Unstar immediately; icon empties; optimistic save]
    D --> F{Context}
    E --> F
    F -- Feed/Later/Source/Dismissed --> G[Card stays in place; state visible]
    F -- Favourites unstar --> H[Card collapses out with Undo snackbar]
    F -- Reader --> I[Icon updates in header]
    G --> J{Save result}
    H --> J
    I --> J
    J -- success --> K[State persists/syncs]
    J -- offline --> L[Pending; syncs later]
    J -- failure --> M[Rollback icon/state + brief error]
```

- Star is not a default swipe; right swipe toggles Read later.
- On Feed/Later/Source, starring doesn't change list membership; on Later stays in its section; on Reader icon updates header.
- On Favourites, unstar removes card with ~6s Undo snackbar (reading/progress/defer/dismiss unchanged).
- On Dismissed, star toggles icon only/card stays; restoring appears in Favourites if starred.
- Dismissing hides starred card from Favourites too (DIS-03/FAV-04); star/progress/reading/defer preserved.
- Optimistic toggle/failure rolls back icon/state + brief message; durable/synced per user.
