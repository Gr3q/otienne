# UC-04 — Show or hide read articles

- **Actor:** Reader
- **Goal:** Control whether finished/read articles are included in a list.
- **Preconditions:** On any card list page.
- **Trigger:** Taps the Show read toggle in the top bar.
- **Main scenario:**
  1. Toggle changes between off (hide finished/read) and on (show read).
  2. The list updates immediately in place: read cards disappear when off, while unread and in-progress cards stay visible; read cards appear dimmed with a Read marker when on.
  3. The setting is remembered for that page.
- **Extensions:** Toggling while scrolled preserves position on the nearest visible card; if the list becomes empty, show the appropriate empty state.
- **Postconditions:** Dismissed cards remain hidden regardless of this toggle (outside the Dismissed page); in-progress cards remain visible either way.
