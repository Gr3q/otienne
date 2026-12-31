# UC-05 — Read an article
- **Actor:** Reader
- **Goal:** Read comfortably with quiet state controls.
- **Trigger:** Tap card or focused card Enter.
- **Main scenario:**
  1. Reader shows title, source, exact date/time, word count/reading time when available, body, Open original.
  2. Unread stays unread at top; the first user-driven scroll (any actual movement) moves to in progress; in-progress resumes saved position with quiet progress; end/content fitting marks read.
  3. More has Contents (multi-heading), reading actions by state (unread: Mark as read only; in progress: Mark as read and Mark as unread; read: Mark as unread only), Dismiss, Open original; bookmark toggles Read later; star toggles favourite; contents/footnotes accessible.
  4. Back returns exact list/scroll/toggle; read card stays in place until next explicit refresh; in-progress stays with line.
- **Extensions:** Offline cached available; uncached shows metadata + notice + Open original/Retry; load error message + Retry/Open original; immersive tap-to-toggle; dismiss from Reader closes to list + Undo without reopening.
- **Postconditions:** State/progress updated quietly; no counts/percentages/timers/stats.
- **Evidence:** [Reading state and external content](../../experience/research/reading-state-and-external-content.md); [product and UX research](../../ethos/research.md).
