# UC-13 — Add a feed quickly (common path, Post-Version 0 — deferred)
> **Deferred to Post-Version 0 (OQ-09 resolved).** Entire Add feed flow moved to Post-Version 0; Version 0 has no Add feed entry points. Design retained for Post-Version 0.
- **Actor:** Reader
- **Goal:** Subscribe to a website feed in under a minute.
- **Preconditions:** Signed in (Post-Version 0).
- **Trigger:** Feed controls → Your sources → Add a feed; Add feed in empty state/onboarding.
- **Main scenario:**
  1. Enter/paste site/feed address; confirm.
  2. "Looking for a feed…"; discovery one/multiple/none/duplicate/error.
  3. One feed → preview title, site, feed address, description, 1–3 sample titles, editable name (no category picker).
  4. Add feed → success confirmation Done / Add another.
- **Extensions:** Multiple → chooser S-11; none → guidance/edit; already subscribed → duplicate message Done, no duplicate; invalid/unreachable → inline Try again/Edit; add fails → inline error, values preserved.
- **Postconditions:** Source subscribed; articles appear next explicit refresh; no partial subscription.
