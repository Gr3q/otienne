# UC-17 — Customise swipe actions (future)

- **Actor:** Reader
- **Goal:** Assign different actions to the two horizontal swipe directions.
- **Preconditions:** Feature enabled in a future release.
- **Trigger:** Settings → Swipe actions.
- **Main scenario:**
  1. Reader sees the two gesture slots (left, right) with current assignments (left = Dismiss/Restore contextually; right = Read later/Remove from Later) and available actions (Dismiss/Restore, Read later, Star, Mark read/unread; future actions may be added).
  2. Reader changes assignments; a preview explains contextual differences (e.g., Dismissed page left slot = Restore).
  3. Existing card gestures use the new mapping immediately.
- **Extensions:** Reset to defaults restores Dismiss / Read later.
- **Postconditions:** Gesture mapping is consistent; non-gesture controls remain available for every action.
