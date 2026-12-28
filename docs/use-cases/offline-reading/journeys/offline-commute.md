# J6 — Offline commute

**Primary use case:** [UC-15](../use-case.md)

**Persona:** Maya · **Duration:** 20 minutes on a train with no signal

1. She opens the installed app in a tunnel. The Feed shows cached cards and a slim banner: **"Offline — showing saved articles. Changes will sync when you're back online."**.
2. She reads two cached articles. Opening them marks them read locally; they stay dimmed in place.
3. She swipes left on a card and right on another. Both respond instantly. The removed card has an undo toast; the star fills. No per-item pending marker appears — the offline banner explains that changes will sync when back online.
4. Back above ground, the app reconnects: the banner clears and queued reading-state, progress, read-later, star, and dismiss changes settle quietly. Nothing is duplicated.
5. If one action had failed to save, the affected card would restore with a short explanation and a Retry option rather than lying about its state.

**Design implication:** reading and triage never block on connectivity; the offline banner is honest about queued sync; rollbacks are visible and retryable.

---
