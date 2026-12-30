# UC-01 — Connect to a reader and sign in
- **Actor:** Reader
- **Goal:** Connect to their reader service and enter using its supported sign-in method.
- **Preconditions:** Reader service reachable when connecting or signing in; saved accounts with stored access can restore and switch while offline. Reader has the credentials/identity/access its backend requires. Version 0 exposes the FreshRSS over GReader service representation (`FreshRSS (GReader)`) backed by the GReader backend; further GReader-compatible representations are added only after testing, and future backends use the same contract. Saved accounts may exist from earlier sign-in.
- **Trigger:** Open app without an active session, choose Switch account from Account, or add another account.
- **Main scenario:**
  1. If saved accounts exist and there is no active session (or Switch account is chosen): S-01 Saved accounts — choose a saved account, Add another account, or Remove an account. A saved account with stored access restores its session locally and activates, validating/renewing online when available. When offline or validation cannot connect, times out, or is inconclusive, treat as offline: activate that account with its cached content and offline indicator, no sign-in flow; previous account data stays hidden and isolated, and switching deletes no credentials/data. A saved account needing sign-in (missing saved access, genuine backend rejection/expiry, or required interactive sign-in/redirect/MFA) opens its sign-in form with connection/identity prefilled. If no saved accounts: S-01 Connect — service (Version 0: FreshRSS (GReader)), data-location help ("Feeds, articles, and read state stay on your server. Reading progress, read later, dismissed articles, and settings stay on this device and can be exported."), and server address → Continue.
  2. If connecting/adding or a saved account needs sign-in, app asks the backend how to sign in:
     - *Redirect:* brief "Signing you in…" → redirect to the reader/identity provider; authenticate/MFA as required.
     - *Credentials:* S-01 credential form → enter FreshRSS username and API password (enable API access and use the API password in FreshRSS) → Sign in.
     - *None:* brief connecting → proceed directly.
     - In Version 0, the FreshRSS (GReader) representation reports the credentials option (GReader API password) regardless of the server web access mode; redirect and none apply to future backends and the FreshRSS extension representation/backend.
  3. Return to Feed (or originally requested page) with articles.
- **Extensions:**
  - *Already signed in or restored stored access:* skip connect/sign-in, open Feed with cached content; offline or inconclusive validation shows the offline indicator.
  - *Server unreachable/invalid address (connecting or interactive sign-in):* inline explanation + Try again / Change server; never show private content. A saved account with stored access instead restores offline as above.
  - *Invalid credentials:* "That username or password didn't work."; preserve entered values (password stays masked); retry; error replaces the last field's helper in place.
  - *Cancelled/denied:* explain sign-in not completed + Try again.
  - *Account not set up/disabled:* explain access unavailable + who to contact; Sign out.
  - *Network failure during connecting or interactive sign-in:* retry state; never show private content. For a saved account with stored access, offline/network/timeout/inconclusive validation is treated as offline instead (cached content + offline indicator, no sign-in).
  - *Saved account needs sign-in:* open its sign-in flow with connection/identity prefilled; cancel returns to saved accounts preserving local data hidden; no private content before auth.
  - *Silent re-authentication:* when a session is genuinely rejected/expired and saved credentials exist for the account, attempt silent renewal first; network/timeout/inconclusive validation or renewal failures are treated as offline without prompting; only prompt when saved access is missing, genuinely rejected/expired, or interactive sign-in/redirect/MFA is required, preserving context.
  - *Sign in as a different user:* creates a new `(connectionId, userId)` account scope; previous saved-account data stays isolated and hidden; no leak into the new account.
  - *Remove saved account:* from the saved-accounts view, confirmation explains that account's saved sign-in, local articles/settings/reader state/queued changes, and connection are removed; other accounts are unaffected; confirm removes it even if inactive; no silent loss.
- **Postconditions:** One active selected account/saved account entry with a restored or newly authenticated session (or connected to a no-auth backend); no app account created. Version 0 lands Feed directly (no onboarding).
