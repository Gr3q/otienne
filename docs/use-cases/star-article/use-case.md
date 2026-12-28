# UC-10 — Star / unstar (Favourites)

- **Actor:** Reader
- **Goal:** Save interesting articles or remove them from favourites.
- **Preconditions:** A non-dismissed card is visible; or a dismissed card on Dismissed page can be starred too.
- **Trigger:** Tap the visible star button, or use card overflow/Reader star/menu. Swipe right is for Read later.
- **Main scenario:**
  1. Star toggles immediately; icon fills/unfills.
  2. On Feed/Later/Tag/Source/Dismissed, the card stays in place.
  3. On Favourites, unstarring removes the card with Undo.
- **Extensions:** Failure rolls back icon and shows a brief message; offline taps queue.
- **Postconditions:** Starred state is durable, independent of reading state/progress/read later/dismiss, and reflected on Favourites.
