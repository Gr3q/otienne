# UC-06 — Mark an article unread (or read later)

- **Actor:** Reader
- **Goal:** Keep something unread for later, or undo an accidental read.
- **Preconditions:** Article is read (or currently open).
- **Trigger:** Chooses Mark unread from Reader More menu or from a read card's overflow menu.
- **Main scenario:**
  1. Action applies immediately.
  2. Card loses the Read marker and returns to full-contrast unread style.
  3. On the next list load with Show read off, the card remains visible because it is unread.
- **Extensions:** If the action fails, the read state reverts and an error message appears.
- **Postconditions:** Article is unread and behaves as a read-later item (stays in Feed).
