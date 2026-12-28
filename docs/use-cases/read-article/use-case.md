# UC-05 — Read an article

- **Actor:** Reader
- **Goal:** Read an article and have it count quietly as read.
- **Preconditions:** A card is visible.
- **Trigger:** Taps the card.
- **Main scenario:**
  1. Reader opens; title, source, time, all tags, content, and Open original are shown.
  2. Opening marks the article read.
  3. Reader taps Back.
  4. Previous list is shown at the same position; the opened card is now dimmed with a Read marker and remains in place until the next natural list refresh.
- **Extensions:**
  - *1a. Content unavailable offline:* reader opens with cached content or a clear explanation; read state still updates; Open original may require connectivity.
  - *3a. Article is later marked unread from the reader menu:* read state flips back; card style updates.
- **Postconditions:** Article is read; list state/scroll preserved.
