# UC-20 — Find a capped or excluded article via Source view

- **Actor:** Reader
- **Goal:** Access older items from a source when Feed shows only the newest X or excludes that source.
- **Preconditions:** A First X limit is active for a source, or a source is excluded from Feed.
- **Trigger:** Reader taps the source name/favicon on a card, or Feed controls → Your sources → source.
- **Main scenario:**
  1. Source view (S-21) opens for that source, showing all non-dismissed eligible articles newest-first with no First X cap (Show read default off; unread and in-progress stay).
  2. If a limit applies, an inline note reads: "Feed shows the newest 5 from this source. You're seeing everything here." with Change action.
  3. If the source is excluded from Feed, an inline note reads "Not included in Feed" with an Include action.
  4. Reader can open (with reading progress), read-later, star, or dismiss cards here exactly as in Feed; deferred cards remain visible here. Back returns to the previous screen.
- **Extensions:**
  - *Tone/controls:* sliders icon in Source view opens Source controls (S-20) for this source.
  - *Default Show read off:* read cards hidden until toggled; in-progress cards stay visible; empty state if none visible.
- **Postconditions:** Reader finds the capped/excluded content without changing Feed's composition; no counts shown.
