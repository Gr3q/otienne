# UC-19 — Use controls to shape Feed content

- **Actor:** Reader
- **Goal:** Decide how much of each source appears and what is included in Feed.
- **Preconditions:** At least one source feed exists; Feed visible.
- **Trigger:** Taps the sliders icon (Feed controls).
- **Main scenario:**
  1. Reader opens Feed controls (S-19) and sees Reading, Each feed, and Your sources.
  2. In Each feed, reader chooses **Newest per feed** → First 5 (presets All/First 1/3/5/10/Custom).
  3. Helper explains: limits how many newest eligible articles each source adds to Feed; older articles stay unread and are available from the source.
  4. Reader closes the sheet; Feed updates calmly; a brief toast "Feed limit updated" appears. No counts.
  5. Optionally, reader opens a source's Source controls (S-20) and sets an override (e.g., All for a quiet personal blog) or turns **Include in Feed** off for a noisy source.
- **Extensions:**
  - *Custom value invalid:* inline "Enter a whole number from 1 to 100, or choose All."; value not saved until valid.
  - *Include in Feed off for all sources:* Feed shows "No sources are included in Feed" with Open Feed controls.
  - *Reset presentation settings:* confirmation dialog; resets include/limits, leaves reading state, progress, read later, star, dismiss, and  unchanged.
- **Postconditions:** Reader's controls are saved; Feed reflects them; older/capped/excluded/deferred items remain accessible via Source view//Favourites/Later; no article was marked read, deferred, dismissed, or deleted by the controls.
