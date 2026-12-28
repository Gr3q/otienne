# UC-23 — Adjust reading display and navigate a long article

- **Actor:** Reader
- **Goal:** Make long-form reading comfortable and accessible, and move through a long article without losing place.
- **Preconditions:** A reader is signed in; an article can be opened in Reader.
- **Trigger:** Opens Account → **Reading settings**, or opens a long article and chooses **Contents** / uses immersive mode / follows a footnote.
- **Main scenario:**
  1. Reader opens Account → Reading settings (S-24), sees a live preview, and adjusts a preset or controls for text size, line spacing, page width, reading typeface (including an accessibility-oriented option), or visibility of reading progress.
  2. Reader chooses whether immersive mode is off or tap-to-toggle; in Reader, tapping a non-link area hides or reveals Reader chrome without auto-hiding on scroll.
  3. Reader opens a long article; Reader shows word count and estimated reading time in metadata when content is available, and an outline (Contents) action appears in More when the article has multiple headings.
  4. Reader opens Contents, selects a heading, and jumps there; footnote links open a readable note view or jump with a clear return-to-position control.
  5. Reader returns to the article position; all settings persist per reader and sync where preferences sync.
- **Extensions:**
  - *Content unavailable or link-only feed:* word count/read time are omitted rather than guessed; outline is omitted if no headings.
  - *Progress hidden:* visual progress lines are hidden on cards and Reader; In progress state, Later → In progress, and resume position remain.
  - *Keyboard/screen reader:* all settings, outline, immersive reveal, and footnote return controls are operable and announced; no focus lost.
  - *Reduced motion:* immersive toggle and preview updates are instant.
- **Postconditions:** Reading settings apply to Reader; article position/progress remain accurate; no reading statistics, streaks, countdowns, or time-left pressure are created.
