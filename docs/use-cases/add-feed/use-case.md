# UC-13 — Add a feed quickly (common path)

- **Actor:** Reader
- **Goal:** Subscribe to a website's feed in under a minute.
- **Preconditions:** Signed in.
- **Trigger:** Chooses **Feed controls → Your sources → Add a feed**, or Add feed in an empty state/onboarding.
- **Main scenario:**
  1. Reader enters or pastes a site/feed address and confirms.
  2. App shows "Looking for a feed…".
  3. One feed is found → Preview shows feed title, site, feed address, description, sample items, editable name, category (existing or create new).
  4. Reader taps Add feed.
  5. Success state confirms the feed and offers Done and Add another.
- **Extensions:**
  - *Multiple feeds found:* chooser lists candidates; selecting one goes to Preview.
  - *No feed found:* explanation with guidance to try the direct feed address or another URL; form stays editable.
  - *Already subscribed:* duplicate message with Done; no duplicate created.
  - *Invalid/unreachable/blocked address:* inline error with Try again / Edit address.
  - *Add fails:* inline error after the button stops loading; entered data preserved for retry.
- **Postconditions:** New source feed is subscribed; its articles appear in Feed on the next explicit refresh; no partial subscription on failure.
