# UC-10 — Star / unstar (Favourites)
- **Actor:** Reader
- **Goal:** Mark/unmark favourites independently of reading/later/dismiss.
- **Trigger:** Visible star button, Reader star, overflow menu, desktop `s`.
- **Main scenario:**
  1. Tap star toggles state immediately (filled/outline), optimistic save; label includes article title.
  2. On Favourites, unstar removes card with **"Removed from favourites · Undo"**; elsewhere card stays and icon updates.
- **Extensions:** Failure rolls back icon + brief message; dismissed starred card hidden from Favourites but star preserved on Dismissed; restore returns to Favourites if starred; swipe right still Read later not Star.
- **Postconditions:** Starred durable/synced per user; other states unchanged.
