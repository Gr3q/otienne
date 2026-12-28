# UC-20 — Find a capped or excluded article via Source view
- **Actor:** Reader
- **Goal:** Reach older items from a source when Feed caps/excludes it.
- **Preconditions:** First X active or source excluded from Feed.
- **Trigger:** Tap source name/favicon on any card, or Feed controls → Your sources → source.
- **Main scenario:**
  1. Source view S-21 opens for source: all non-dismissed eligible articles newest-first, no First X cap (Show read default off; unread/in-progress stay).
  2. Limit note "Feed shows the newest 5 from this source. You're seeing everything here." + Change; exclusion note "Not included in Feed" + Include.
  3. Reader can open/progress/later/star/dismiss exactly as Feed; deferred remain; Back returns previous screen/scroll.
- **Extensions:** Sliders → Source controls (S-20); Show read off hides read; empty state if none visible; no counts. Entry/defaults kept for now (OQ-30; revisit if better entry emerges).
- **Postconditions:** Reader finds capped/excluded content without changing Feed composition; no counts.
