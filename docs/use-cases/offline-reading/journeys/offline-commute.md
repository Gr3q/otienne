# J6 — Offline commute

**Primary use case:** [UC-15](../use-case.md)

**Step mocks:** [M-65–M-69 storyboard](offline-commute-mocks.html)

**Persona:** Maya · **Duration:** 20 minutes on a train with no signal

1. Opens app in tunnel: cached cards + banner **"Offline — showing saved articles. Changes will sync when you're back online."**
2. Reads cached articles; opening marks read locally; stay dimmed in place.
3. Swipes left/right; actions respond instantly; removed card has Undo toast; star fills; no per-item pending marker (banner explains queued sync).
4. Reconnect: banner clears; queued reading-state/progress/later/star/dismiss settle quietly; no duplicates.
5. Failed action restores affected card with short explanation + Retry rather than lying.

**Design implication:** Reading/triage never block on connectivity; banner honest about queued sync; rollbacks visible/retryable.
