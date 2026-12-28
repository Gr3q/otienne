# UC-15 — Lose connection while reading

- **Actor:** Reader
- **Goal:** Keep reading cached articles and have actions applied later.
- **Preconditions:** App was used online before, so content is cached; connection drops.
- **Trigger:** Device goes offline during use.
- **Main scenario:**
  1. List remains visible with a small Offline banner: **"Offline — showing saved articles. Changes will sync when you're back online."**
  2. Reader can open cached articles.
  3. Dismiss/star/read actions apply locally immediately with no per-item pending marker; Undo still works locally.
  4. When online returns, banner disappears and queued changes sync; no repeated actions.
  5. If sync fails, the affected card restores/rolls back with an explanation.
- **Extensions:** Opening an uncached article offline shows a clear unavailable state with Retry/Open original when online.
- **Postconditions:** Reading continues calmly; changes reconcile when online.
