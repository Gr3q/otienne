# UC-06 — Mark an article read or unread
- **Actor:** Reader
- **Goal:** Manually mark an article finished or unread.
- **Trigger:** Card overflow, Reader More, desktop `u`, as applicable.
- **Main scenario:**
  1. Mark as read: dimmed read style + Read marker; progress line removed.
  2. Mark as unread: unread full-contrast style; saved progress cleared; reappears on next explicit refresh even Show read off.
- **Extensions:** Card stays in place until next explicit refresh when read; defer/star/dismiss unchanged; failure rolls back state/progress + brief message.
- **Postconditions:** Reading state changed; other states preserved; no counts.
