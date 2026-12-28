# UC-07 — Dismiss a card with a swipe

- **Actor:** Reader
- **Goal:** Remove an unwanted card from all active lists quickly.
- **Preconditions:** A non-dismissed card is visible in Feed, Later, Favourites, a , or Source view.
- **Trigger:** Reader swipes the card left past the threshold (or uses the card's overflow menu → Dismiss).
- **Main scenario:**
  1. While dragging, a Dismiss underlay with icon and label is revealed; the card follows the finger.
  2. On release past the threshold, the card animates out of the list.
  3. An Undo snackbar appears for about 6 seconds.
  4. The article is marked dismissed without changing reading state, progress, read-later state, or star state.
  5. The card is absent from Feed, Later, Favourites, and Source views.
- **Extensions:**
  - *1a. Drag released below threshold:* card returns to rest; nothing changes.
  - *3a. Reader taps Undo:* card returns to its original position with its previous state.
  - *2a. Reader started from Reader menu:* Reader closes to the list where the card is removed; same Undo toast.
  - *Offline/failure:* card is removed optimistically and queued; the offline banner explains that changes will sync when back online. If the change cannot be saved, it returns with an error + Try again.
- **Postconditions:** Article is dismissed, durable and synced; accessible only via Dismissed page after Undo expires.
