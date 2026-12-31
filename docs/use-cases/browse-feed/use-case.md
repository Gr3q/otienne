# UC-03 — Browse the Feed calmly
- **Actor:** Reader
- **Goal:** See recent non-dismissed/non-deferred articles without pressure/counts.
- **Preconditions:** Signed in; sources may/may not exist. Trigger: open app or select Feed.
- **Main scenario:**
  1. Feed shows cards newest-first (or calm empty state for no sources/all caught up/no cards/no included sources/waiting).
  2. Card shows source, relative time, title, optional excerpt, star, later/read state/progress, overflow; no counts.
  3. Scroll loads progressively; list ends quietly.
- **Extensions:**
  - *1a. Saved view:* restored exactly as left; no automatic refresh.
  - *1b. No saved view or local snapshot on first load:* skeleton plus one automatic initial snapshot pull; failure shows error + Try again.
  - *2a. No matching cards:* calm empty state with relevant action (Show read/Refresh/Feed controls); unread/in-progress stay when Show read off.
  - *3a. Load fails:* error + Try again + cached content if any.
  - *3b. Offline:* cached cards + banner; actions queue; reconnect syncs queued actions only.
  - *4a. Explicit refresh:* Refresh control / pull-to-refresh at top / `r` fetches/applies controls; new cards animate in calmly; scrolling about three screens deep offers Back to top; no freshness cue; Later/Favourites/Dismissed no refresh.
- **Postconditions:** Reader can scan; no unread counts.
