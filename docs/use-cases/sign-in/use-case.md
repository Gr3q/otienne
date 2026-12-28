# UC-01 — Sign in with SSO

- **Actor:** Reader
- **Goal:** Enter the app using the organisation's existing identity.
- **Preconditions:** The reader has an active FreshRSS account linked to the organisation's identity provider.
- **Trigger:** Opens the app without an active session.
- **Main scenario:**
  1. App shows a brief "Signing you in…" page.
  2. App redirects to the identity provider.
  3. Reader authenticates (and completes MFA if required by the IdP).
  4. App returns to the Feed (or the originally requested page) and shows the reader's articles.
- **Extensions:**
  - *2a. Already signed in:* skips the redirect and opens the Feed.
  - *3a. Reader cancels or is denied:* app explains sign-in was not completed with a Try again action.
  - *4a. Account not set up / disabled:* app explains access is not available and tells them who to contact.
  - *4b. Network fails during redirect/callback:* app shows a retry state without showing private content.
- **Postconditions:** Reader is authenticated; no account is created inside the app.
