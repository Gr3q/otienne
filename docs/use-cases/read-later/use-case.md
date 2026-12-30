# UC-22 — Save for later and resume long reads
- **Actor:** Reader
- **Goal:** Save articles for later and resume long reads across sessions.
- **Preconditions:** Signed in.
- **Trigger:** Reader bookmark, card overflow, right swipe; Later bottom-nav tab.
- **Main scenario:**
  1. Explicit Read later state; deferring removes article from Feed only, preserves Source/Favourites where eligible, adds to Later → Read later.
  2. First user-driven scroll (any actual movement) starts in progress; started-unfinished non-deferred appears Later → In progress and remains Feed/eligible lists.
  3. Later has two sections (Read later newest saved first, stays even after read until removed; In progress most recently read first), no duplicates/counts; Show read default on; no Refresh.
  4. Finish removes from In progress but stays Read later if deferred; remove from Later Undo returns Feed next explicit refresh if eligible.
  5. Dismiss excludes from Later, preserves defer/progress; restore returns Later if deferred, Feed if eligible/not deferred, Favourites if starred.
- **Extensions:** Remove from Later Undo preserves other states; offline queues; empty Later state; accessibility headings/alternatives.
- **Postconditions:** Read later/progress durable per user; no counts/notifications.
