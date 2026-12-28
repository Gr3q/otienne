# UC-06 — Mark an article read or unread

- **Actor:** Reader
- **Goal:** Reset an article to unread (clearing progress) or mark it read deliberately.
- **Preconditions:** Article is visible and has a reading state (unread, in progress, or read).
- **Trigger:** Chooses Mark as unread or Mark as read from Reader More or the card overflow menu.
- **Main scenario:**
  1. Action applies immediately.
  2. Mark as unread clears saved progress, removes any Read marker/progress line, and returns full-contrast unread style. Mark as read finishes it and removes progress.
  3. On the next list load with Show read off, an unread card remains visible; a read card is hidden according to Show read.
- **Extensions:** If the action fails, the reading state/progress reverts and an error message appears.
- **Postconditions:** Article is unread (or read) and independent of read-later, star, and dismiss states.
