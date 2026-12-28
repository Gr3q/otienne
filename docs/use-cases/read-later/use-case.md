# UC-22 — Save for later and resume long reads

- **Actor:** Reader
- **Goal:** Save an article for later or pause partway through a long read, then find it again and pick up where they left off.
- **Preconditions:** At least one non-dismissed article exists (in Feed, Later, Favourites, Tag view, Source view, or Reader).
- **Trigger:** Opens an article; scrolls; taps the Reader bookmark; swipes right on a card; opens Later from the bottom navigation.
- **Main scenario:**
  1. Reader opens a long article. It starts unread at the top; it does not become read on open.
  2. After a meaningful scroll (about one viewport into the article), it moves to **in progress**, its reading position is remembered, and a quiet progress line appears on the card and in the Reader.
  3. Reader may tap the bookmark to put it in **Later → Read later**; it leaves Feed only and keeps its reading state, progress, star, and dismiss state.
  4. Opening **Later** shows **Read later** and **In progress** sections. In-progress items that were not explicitly saved appear under In progress while also remaining in Feed in their normal position.
  5. Tapping an in-progress item resumes at the saved position with a clear, quiet indicator. Reaching the end marks it read; if it was saved for later, it remains under Read later until explicitly removed.
  6. Removing from Later returns the article to Feed on the next explicit refresh if eligible (included source, Show read/open, within First X); otherwise it remains available in Source view, Tag views, and Favourites where eligible.
- **Extensions:**
  - *Dismiss while deferred or in progress:* article moves to Dismissed only; all states are preserved. Restoring returns it to Later if deferred, Feed if eligible and not deferred, and Favourites if starred.
  - *Star while deferred:* independent; appears in Favourites and remains in Later.
  - *Offline:* reading state, progress updates, and defer/un-defer queue and sync; no counts or notifications.
  - *Mark as unread:* resets to unread and clears saved progress; defer state is unchanged.
  - *First X cap:* Later is not capped; deferred articles do not count toward Feed's cap.
- **Postconditions:** Reading state, progress, and read-later state are durable per user and sync when backend state sync is available. No counts, percentages, notifications, or pressure mechanics are created.
