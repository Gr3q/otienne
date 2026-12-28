# UC-05 — Read an article

- **Actor:** Reader
- **Goal:** Read an article, pause or resume, and have it finish quietly when done.
- **Preconditions:** A card is visible.
- **Trigger:** Taps the card.
- **Main scenario:**
  1. Reader opens; title, source, time, estimated reading time/word count (when available), all tags, content, Read later bookmark, Star, More, and Open original are shown. The article stays unread at the top until a meaningful scroll (or finishes immediately if the whole article fits). Reading settings control typography/spacing/width, progress visibility, and immersive mode; More offers Contents when headings exist and footnote links work with return-to-position.
  2. A first meaningful scroll (about one viewport) moves the article to in progress; reading position is remembered and a quiet progress indicator appears.
  3. Reaching the end marks it read; Reader can tap the bookmark to save it to Later at any time.
  4. Reader taps Back. Previous list is shown at the same position; an in-progress card shows its progress line, and a completed card stays dimmed with a Read marker until the next explicit refresh.
- **Extensions:**
  - *1a. Content unavailable offline:* reader opens with cached content or a clear explanation; reading state/progress still update; Open original may require connectivity.
  - *3a. Article is marked unread from the reader menu:* state resets to unread and saved progress is cleared; card style updates.
  - *3b. Reader opens and closes at the top without scrolling:* article stays unread with no progress bar; it remains in Feed.
- **Postconditions:** Article is unread, in progress, or read as appropriate; progress is saved; list state/scroll preserved.
