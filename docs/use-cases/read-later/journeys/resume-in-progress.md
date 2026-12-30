# J12 — Maya resumes from Later → In progress

**Primary use case:** [UC-22](../use-case.md)

**Step mocks:** [M-110–M-117 storyboard](resume-in-progress-mocks.html)

**Persona:** Maya · **Duration:** two short sessions and a quick settings check · **Device:** phone, installed app

1. Opens **Later**: the paused article sits under **In progress** (most recently read first), separate from **Read later**; no counts.
2. Opens it from **In progress**: Reader restores the saved position with a quiet progress line; opening does not mark it read or finish it.
3. Closes the app and reopens later: the article remains under **Later → In progress**; opening resumes the same place after the pause.
4. In Account → Reading settings ([canonical M-32](../../reading-display/mocks.html#M-32)), adjusts text size and spacing with live preview; reading position and In progress state stay intact.
5. Turns **Show reading progress** off: visual progress lines hide in Reader and cards, while In progress state, Later placement, quiet label, and resume position remain.
6. Uses **Immersive reading**: chrome hides; tapping the body or Back reveals controls; reading state and position are unchanged.
7. Returns to Feed with Show read off: the in-progress card stays visible with its quiet line; explicit Refresh preserves state and progress, and launch/resume never auto-refreshes.
8. Reads to the end: reaching the end marks **Read** and leaves Later → In progress. With Show read off the finished card is hidden in Feed/Source; where saved to Later or starred it stays under that section while eligible; no celebration or notification.

**Emotional arc:** reassurance (still there) → continuity (same place) → comfort (my settings) → quiet completion.

**Design implication:** In-progress reading is durable across Later → In progress, pause/restart, live settings changes, hidden progress, immersive mode, and explicit refresh; settings and progress visibility never alter reading state or saved place.
