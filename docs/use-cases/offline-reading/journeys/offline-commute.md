# J6 — Offline commute

**Primary use case:** [UC-15](../use-case.md)

**Step mocks:** [M-65–M-69 storyboard](offline-commute-mocks.html)

**Persona:** Maya · **Duration:** 20 minutes on a train with no signal

1. Opens app in tunnel: cached cards + banner **"Offline — showing saved articles. Changes will sync when you're back online."**
2. Reads cached articles with the same reading-state rules as online: opening stays unread until the first user-driven scroll, which moves the article to in progress; end/fit rules apply as online; state updates locally and finished cards stay dimmed in place.
3. Swipes left/right; actions respond instantly; removed card has Undo toast; star fills; no per-item pending marker (banner explains queued sync).
4. Reconnect: banner clears; queued reading-state/progress/later/star/dismiss settle quietly; no duplicates.
5. Failed action restores affected card with short explanation + Retry rather than lying.

**Design implication:** Offline cached reading behaves like online reading as far as possible — the same reading-state rules and local updates; only availability, retry, offline banner, and queued sync differ. Reading/triage never block on connectivity; banner honest about queued sync; rollbacks visible/retryable.
