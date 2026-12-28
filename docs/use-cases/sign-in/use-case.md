# UC-01 — Sign in with SSO
- **Actor:** Reader
- **Goal:** Enter using the organisation's existing identity.
- **Preconditions:** Active FreshRSS account linked to organisation IdP.
- **Trigger:** Open app without active session.
- **Main scenario:**
  1. Brief "Signing you in…" page.
  2. Redirect to IdP; reader authenticates/MFA as required.
  3. Return to Feed (or originally requested page) with articles.
- **Extensions:**
  - *2a. Already signed in:* skip redirect, open Feed.
  - *3a. Cancelled/denied:* explain sign-in not completed + Try again.
  - *4a. Account not set up/disabled:* explain access unavailable + who to contact.
  - *4b. Network failure:* retry state; never show private content.
- **Postconditions:** Authenticated; no account created inside app. Version 0 lands Feed directly (no onboarding).
