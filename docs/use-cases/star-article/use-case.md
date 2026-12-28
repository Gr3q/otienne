# UC-10 — Star / unstar (Favourites)

- **Actor:** Reader
- **Goal:** Save interesting articles or remove them from favourites.
- **Preconditions:** A non-dismissed card is visible; or a dismissed card on Dismissed page can be starred too.
- **Trigger:** Swipe right (Star/Unstar), tap star button, or use overflow/Reader menu.
- **Main scenario:**
  1. Star toggles immediately; icon fills/unfills.
  2. On Feed/Tag/Dismissed, the card stays in place.
  3. On Favourites, unstarring removes the card with Undo.
- **Extensions:** Failure rolls back icon and shows a brief message; offline taps queue.
- **Postconditions:** Starred state is durable and reflected on Favourites page.
