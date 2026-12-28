> **Deferred to Post-Version 0 if ever implemented (OQ-23 resolved).** This use case is retained as deferred design; it is not part of Version 0.

# UC-21 — Import feeds during onboarding (optional/later)

- **Actor:** Reader
- **Goal:** Bring existing subscriptions in quickly during onboarding/empty Feed.
- **Preconditions:** Only if implemented Post-Version 0 (not Version 0); no feeds or opens Import feeds.
- **Trigger:** Taps Import feeds on Welcome/empty Feed.
- **Main scenario:**
  1. File picker for OPML; cancel returns previous screen.
  2. "Importing your feeds…" → success "Your feeds were imported" + Start reading.
  3. Feed shows imported sources; first populated list shows one-time gesture hint if not shown (no counts).
- **Extensions:** Empty/invalid file → "We couldn't find any feeds in that file." + Try another/Add manually; partial errors plain list + Continue/Retry, valid remain; session/network error preserves input/retry available.
- **Postconditions:** Valid feeds imported; Feed reached; no counts in messages.

---

## Use case → flow/screen index

| Use case | Flow | Key screens |
| --- | --- | --- |
| UC-01 Sign in | F-01 | S-01 |
| UC-02 Sign out | F-02 | S-09 |
| UC-03 Browse Feed | F-03 | S-03 |
| UC-04 Show/hide read | F-04 | S-03, S-04, S-05, S-23, S-21 |
| UC-05 Read article | F-05 | S-06 |
| UC-06 Mark read/unread | F-06 | S-06, S-03 |
| UC-07 Dismiss | F-07 | S-03, S-23, S-04, S-05, S-06, S-21 |
| UC-08 Undo dismiss | F-07 | Snackbar on any list |
| UC-09 Dismissed page | F-09 | S-05 |
| UC-10 Star/unstar | F-08 | S-03, S-04, S-06 |
| UC-11 Favourites | F-08, F-09 | S-04 |
| UC-13 Add feed (Post-Version 0) | F-11 | S-10–S-12, S-14 |
| UC-14 Add feed advanced (Post-Version 0) | F-12 | S-10–S-14 |
| UC-15 Offline | F-14, F-15 | Cross-cutting |
| UC-16 Session expiry | F-13 | S-02 |
| UC-17 Custom swipe (future) | F-16 | Future settings screen |
| UC-18 First-run onboarding (Post-Version 0) | F-17 | S-17, S-18, S-10–S-14 |
| UC-19 Shape Feed content | F-18 | S-19, S-20 |
| UC-20 Source view access | F-19 | S-20, S-21 |
| UC-21 OPML import (Post-Version 0 if ever) | F-20 | S-17, S-03 |
| UC-22 Read later & progress | F-21 | S-23, S-06, S-03 |
| UC-23 Reading display & long articles | F-22 | S-24, S-06, S-03 |
