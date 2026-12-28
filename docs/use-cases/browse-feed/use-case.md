# UC-03 — Browse the Feed calmly

- **Actor:** Reader
- **Goal:** See recent, non-dismissed, non-deferred articles without pressure or counts.
- **Preconditions:** Signed in; at least one feed may or may not be subscribed.
- **Trigger:** Opens the app or selects Feed.
- **Main scenario:**
  1. Reader sees the Feed with cards newest first (or the relevant calm empty state: no sources yet, no sources included, all caught up, or waiting for articles).
  2. Each card shows source, relative publication time (exact date/time in Reader and accessible label/tooltip), title, optional excerpt, star control, Read later state, reading state/progress, and overflow menu. No unread counts appear.
  3. Reader scrolls; more cards load progressively.
  4. At the end of the list, the list simply ends.
- **Extensions:**
  - *1a. Saved Feed view exists:* restored exactly as left; no automatic refresh.
  - *2a. No articles match the current view:* calm empty state with guidance (Show read / Refresh / Feed controls as appropriate). Show read off still includes unread and in-progress cards. Epoch 0 has no Add feed CTA.
  - *3a. Loading fails:* error message with Try again and cached content if available.
  - *3b. Offline:* cached cards shown with an offline banner; actions queue. Reconnect syncs queued actions only; no new content is fetched.
  - *4a. Explicit refresh:* the Refresh control, pull-to-refresh, or `r` fetches new articles and applies current controls; no freshness cue, only transient action-result status. Later, Favourites, and Dismissed have no refresh.
- **Postconditions:** Reader can scan available articles; no numeric unread state is introduced.
