# UC-04 — Show or hide read articles
- **Actor:** Reader
- **Goal:** Control whether finished/read articles appear in a list.
- **Preconditions:** List visible; each list has own remembered Show read state (Feed/Source default off; Later/Favourites/Dismissed on).
- **Trigger:** Top-bar Show read toggle (mirrored in Feed controls).
- **Main scenario:**
  1. Off hides finished/read cards immediately; unread + in-progress stay (progress line stays).
  2. On shows read cards dimmed with Read marker in chronological order.
- **Extensions:** Toggling anchors scroll nearest remaining card; dismissed never shown outside Dismissed; empty result shows calm empty state + Show read action. State never changes reading state; persisted per page/synced where available.
- **Postconditions:** Chosen visibility state stored per page; no counts.
