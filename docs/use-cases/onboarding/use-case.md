# UC-18 — First-run onboarding (Epoch 1 — deferred)

> **Deferred to Epoch 1 (OQ-09 resolved).** First-run onboarding moves with Add feed to Epoch 1; Epoch 0 opens directly to Feed (no Welcome). The one-time first-list gesture hint and Help remain Epoch 0 (M-27). Design retained for Epoch 1.


- **Actor:** Reader
- **Goal:** Start using the app calmly and add a first feed.
- **Preconditions:** Signed in via SSO; no source feeds; onboarding not completed/skipped.
- **Trigger:** First launch after sign-in.
- **Main scenario:**
  1. Welcome (S-17) presents a calm value statement and **Add your first feed** as the primary action, with **Skip for now**. OPML Import feeds is deferred if ever implemented.
  2. Reader taps **Add your first feed** and completes the normal Add feed flow.
  3. First-feed success (S-18) confirms the feed and offers **Start reading** and **Add another feed**.
  4. Reader taps **Start reading** and lands in Feed. If cards are visible, a single quiet, dismissible gesture hint appears at the top of the first populated list; no onboarding overlays remain.
- **Extensions:**
  - *Skip for now:* onboarding marked skipped; lands on empty Feed with Add a feed CTA; Welcome not shown again automatically.
  - *Add feed fails/cancels:* inline errors in Add feed; back returns to Welcome; Skip for now always available.
  - *Add another feed:* returns to Add feed; success returns to S-18 for the newly added feed.
  - *Existing feeds:* onboarding is skipped; reader goes straight to Feed.
- **Postconditions:** Reader has a feed (or chose to skip), onboarding state is saved, and the one-time gesture hint is shown on the first populated list if not yet dismissed.
