# UC-15 — Lose connection while reading
- **Actor:** Reader
- **Goal:** Keep reading cached content and apply actions later.
- **Preconditions:** App used online so content cached; connection drops.
- **Trigger:** Device goes offline during use.
- **Main scenario:**
  1. List visible with banner **"Offline — showing saved articles. Changes will sync when you're back online."**
  2. Reader opens cached articles; the same reading-state rules as online apply (opening stays unread until the first user-driven scroll; end/fit rules as applicable) and reading state/progress update locally.
  3. Dismiss/star/read/later actions apply optimistic locally with **no per-item pending marker**; Undo works locally.
  4. Reconnect clears banner, syncs queued changes quietly only (never fetches new articles); no duplicates.
  5. Failed sync restores affected card/state + explanation + Try again.
- **Extensions:** Uncached article shows metadata + offline notice + Open original when online/Retry; sign-out with pending uses the F-02 explicit list; offline/rollback messages announced.
- **Postconditions:** Reading continues; changes reconcile; no counts.
