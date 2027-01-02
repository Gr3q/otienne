# UC-23 — Adjust reading display and navigate a long article
- **Actor:** Reader
- **Goal:** Make long-form reading comfortable/accessible and navigate long articles.
- **Trigger:** Account → Reading settings (S-24); Reader More/Contents/footnote links; immersive tap.
- **Main scenario:**
  1. Reading settings live preview; presets Compact/Open/Relaxed; adjust text size, line spacing, page width, reading font serif/sans/accessibility (default serif direction; final faces tested later), Show reading progress (visual lines only), Immersive reading tap-to-show/hide (default)/Off, Reset reading settings.
  2. Settings apply immediately and persist locally per user in Version 0 (sync when deferred server-side preference sync is implemented); Reader respects them.
  3. Contents sheet (multi-heading) lists headings/jumps/marks current; footnote/endnote opens readable note view or jumps with clear return/Back.
  4. Immersive tap non-link body toggles chrome; no scroll auto-hide; Escape/keyboard/assistive reveal.
- **Extensions:** Reset reading settings; no counts/stats/streaks/countdowns; preview accessible; reduced motion; focus management.
- **Postconditions:** Reader preferences persisted locally per user; long article navigable; calm reading.
- **Evidence:** [Reading surfaces and ebook-reader patterns](../../foundations/visual/research.md#reading-surfaces-and-ebook-reader-patterns); [reading state and external content](../../experience/research/reading-state-and-external-content.md).
