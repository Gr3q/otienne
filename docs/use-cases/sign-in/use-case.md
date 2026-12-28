# UC-01 — Connect to a reader and sign in
- **Actor:** Reader
- **Goal:** Connect to their reader service and enter using its supported sign-in method.
- **Preconditions:** Reader service reachable; reader has the credentials/identity/access its backend requires. Version 0 uses the GReader backend (plain FreshRSS standard API and GReader-compatible servers); future backends use the same contract.
- **Trigger:** Open app without a configured backend connection or active session.
- **Main scenario:**
  1. If no backend is configured: S-01 Connect — choose service (Version 0: GReader) and enter server address → Continue.
  2. App asks the backend how to sign in:
     - *Redirect:* brief "Signing you in…" → redirect to the reader/identity provider; authenticate/MFA as required.
     - *Credentials:* S-01 credential form → enter username and password/API password (GReader API access; plain FreshRSS uses its API password from Profile) → Sign in.
     - *None:* brief connecting → proceed directly.
     - In Version 0, the GReader backend reports the credentials option (GReader API password) regardless of the server web access mode; plain FreshRSS connects through GReader; redirect and none apply to future backends and the FreshRSS extension backend.
  3. Return to Feed (or originally requested page) with articles.
- **Extensions:**
  - *Already signed in:* skip connect/sign-in, open Feed.
  - *Server unreachable/invalid address:* inline explanation + Try again / Change server; never show private content.
  - *Invalid credentials:* "That username or password didn't work."; preserve username, clear password; retry; backend-supplied help.
  - *Cancelled/denied:* explain sign-in not completed + Try again.
  - *Account not set up/disabled:* explain access unavailable + who to contact; Sign out.
  - *Network failure:* retry state; never show private content.
- **Postconditions:** Connected and authenticated (or connected to a no-auth backend); no app account created. Version 0 lands Feed directly (no onboarding).
