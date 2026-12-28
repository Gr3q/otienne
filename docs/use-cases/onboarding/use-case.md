# UC-18 — First-run onboarding

- **Actor:** Reader
- **Goal:** Start using the app calmly and add a first feed.
- **Preconditions:** Signed in via SSO; no source feeds; onboarding not completed/skipped.
- **Trigger:** First launch after sign-in.
- **Main scenario:**
  1. Welcome (S-17) presents a calm value statement, three principles (no unread counts, swipe left to dismiss, swipe right to star), and **Add your first feed** as the primary action, with optional **Import feeds** (if in scope) and **Maybe later**.
  2. Reader taps **Add your first feed** and completes the normal Add feed flow.
  3. First-feed success (S-18) confirms the feed and shows a one-time, non-blocking gesture hint plus an optional **How much from each feed?** choice (Everything default, First 5, First 10).
  4. Reader taps **Start reading** and lands in Feed; no onboarding overlays remain.
- **Extensions:**
  - *Maybe later:* onboarding marked skipped; lands on empty Feed with Add a feed CTA; Welcome not shown again automatically.
  - *Add feed fails/cancels:* inline errors in Add feed; back returns to Welcome; Maybe later always available.
  - *Add another feed:* returns to Add feed; success returns to S-18 for the newly added feed.
  - *Existing feeds:* onboarding is skipped; reader goes straight to Feed.
- **Postconditions:** Reader has a feed (or chose to skip), onboarding state is saved, optional limit choice is saved if selected.
