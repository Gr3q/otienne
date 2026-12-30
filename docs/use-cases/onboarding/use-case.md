# UC-18 — First-run onboarding (Post-Version 0 — deferred)
> **Deferred to Post-Version 0.** First-run onboarding moves with Add feed to Post-Version 0; Version 0 opens directly to Feed. One-time first-list gesture hint/Help remain Version 0 (M-27).
- **Actor:** Reader
- **Goal:** Start using app calmly and add first feed.
- **Preconditions:** Backend signed in; no sources; onboarding not completed/skipped (Post-Version 0).
- **Trigger:** First launch after sign-in.
- **Main scenario:**
  1. Welcome S-17 mark + primary **Add your first feed** + **Skip for now**; no headline or supporting copy. No Import unless OPML later.
  2. **Add your first feed** → normal Add feed flow (no category picker).
  3. First-feed success S-18 confirms feed + **Start reading** / **Add another feed**.
  4. Start reading → Feed; if cards visible one quiet dismissible gesture hint at top of first populated list; no onboarding overlays remain.
- **Extensions:** Skip for now marks skipped/empty Feed, Welcome never auto-repeats; add feed fails/cancels → inline errors/back to Welcome/Skip available; add another returns to Add feed/success; existing feeds skip onboarding.
- **Postconditions:** Feed added or skipped; onboarding state saved; hint shown once first populated list if not dismissed.
