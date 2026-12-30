# J16 — Maya reads in progress offline and reconnects

**Primary use case:** [UC-15](../use-case.md)

**Step mocks:** [M-134–M-139 storyboard](offline-in-progress-mocks.html)

**Persona:** Maya · **Duration:** 20 minutes offline plus reconnect · **Device:** phone

1. Offline banner shows cached cards; she opens a cached article: it stays unread at the top until the first user-driven scroll, exactly as online.
2. First user-driven scroll starts **In progress** locally with a quiet progress line; no per-item pending marker; banner explains changes sync when online.
3. Closes and reopens **Later → In progress** offline: the article remains and resumes its saved position; local state persists.
4. On reconnect, the session has expired: the canonical session-expired dialog ([M-107](../../../foundations/visual/components/mocks.html#M-107), [M-18](../../session-expiry/mocks.html#M-18)) preserves the current article, place, and progress. **Not now** leaves cached content visible read-only and keeps queued progress local until sign-in.
5. After sign-in and reconnect the banner clears; queued reading state and progress sync quietly in order with no duplicates and no new articles fetched; the reader's place stays put.
6. If a queued action fails (for example dismissing another card), only that action rolls back with a plain message and Try again; the in-progress article keeps its reading state and progress.

**Emotional arc:** continuity offline → pause at expiry → quiet reconciliation → no lost place.

**Design implication:** Offline cached reading follows online reading-state rules; only availability, sync, retry, session-expiry, and rollback differ; queued failures never corrupt reading state or progress.
