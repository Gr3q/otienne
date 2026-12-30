# Auth

> **Status:** Approved: backend connection, authentication, session lifecycle, and ownership. Authentication is independent of any API transport or data wire format; the [Backend](backend.md) doc consumes the signed-in session it establishes. No APIs, protocols, data formats, or stack choices; those remain implementation and architecture decisions as Version 0 proceeds.

## Purpose

Every screen/flow/feature that connects, signs in, restores a session, re-authenticates, or signs out uses the app's approved authentication behavior, never a backend's specific sign-in mechanism. That behavior answers: *How does the app connect to this backend and obtain, keep, or end a per-user session without knowing the backend, and without tying authentication to any one API?* UX defines required auth behavior; backend access-control modes never drive UX.

Authentication is separate from [Backend](backend.md) because it varies independently of data capabilities. The same backend deployment may expose more than one sign-in method, and different backends need different sign-in mechanisms behind the same app behaviour.

## Auth options

A backend connection exposes one or more sign-in options. Each option has one of three kinds:

- **Redirect** — browser handoff to the reader/backend or identity provider (for example SSO/OIDC/reverse proxy, backend-hosted login, or passkey).
- **Credentials** — ordered, backend-defined credential fields with provider-supplied labels and plain-language help (optionally tailored by the selected service representation), such as username/password, API password, API key/token, or app password; may include an optional continuation challenge such as MFA/OTP.
- **None** — no sign-in step.

If one option is available, the app proceeds with it. If a deployment offers several, the reader chooses between them; the choice UI is designed when such a backend is in scope. No backend assumes SSO-only or password-only access; a backend's current version or scope may expose only one option.

## Ownership

### Backend/identity side owns
- Accounts/identity, access-control configuration, credential validation, redirect/identity-provider exchange, sessions, and per-user isolation.
- Auth option metadata: available option kinds, credential labels/help, and plain-language error categories.
- Ending backend sessions on sign-out where supported.

### Auth provider owns
The auth provider implements authentication for one backend, separate from the Backend adapter, which consumes the established session and handles no credentials or sign-in flow.

- Translating a backend's auth mechanism(s) into auth operations: start/cancel, redirect handoff, credential submission, session establish/restore/renew, expiry detection, and sign-out.
- Keeping backend-specific auth details inside the provider; the provider implements one actual backend/profile, receives the resolved backend target and behavior profile rather than the reader-facing service selection, and owns profile-specific wire behavior that cannot safely be inferred. Server-specific auth/access-control modes never reach other backends or UI. Where a backend client library bundles auth and data (for example GReader), a private runtime may own the library instance and expose only auth control to the provider and a data-only capability to the Backend adapter.
- Exposing every auth option a backend deployment supports through the same auth behavior; where a current backend version/scope deliberately uses one mechanism (GReader Version 0 API-password credentials), the provider exposes that mechanism only.
- Storing per-account credentials and session material in protected platform storage where available (OS secure store; otherwise session-only) for saved-account switching and silent re-authentication; never exposing secrets to the app database, logs, wire, analytics, or other backends.

### App owns
- Backend connection selection: a service representation (a reader-facing service that maps many-to-one to an actual backend kind, such as FreshRSS over GReader) plus server address, with plain-language help stating where that service keeps reader data; non-secret saved-account metadata (including the selected service representation), active-account selection, and local stored connection/session lifecycle state.
- Rendering generic auth screens from provider-supplied labels/help with optional representation-tailored help; preserving current page, open article, scroll, and unsaved form input across re-authentication.
- Switching between saved accounts, signing out (clearing per-user credentials/session and active connection while keeping that account's local data isolated and hidden until the same user signs in again), and removing an account (clearing its credentials, local data, and connection). Multiple users, accounts, or servers over time on one device stay isolated.

### Never part of auth
Unread counts or reader content/state; backend-specific identifiers, concepts, or logic in UI; assumptions that sign-in is SSO, one credential type, or FreshRSS-specific; transport or API security-scheme details dictating the app's auth flow; credentials exposed to other parts of the app, logs, analytics, or tracking.

## Saved accounts and account actions

A device may keep multiple saved accounts. Each saved account belongs to one backend connection and one signed-in user scope `(connectionId, userId)`; different saved accounts may use the same or different backend kinds or server addresses. Only one account/session is active in the app UI at a time; other saved accounts and their data stay isolated and inaccessible until switched to with a session restored or authenticated.

The app stores only non-secret saved-account metadata (backend kind, server address/display label, identity/profile fields when known, and local bookkeeping). Credentials and session material stay with the Auth provider in protected platform storage where available (OS secure store); when no secure store is available, credentials are session-only and saved-account metadata and local data still persist. Device unlock/biometric gating is deferred until after Version 0 and is not a backend auth option. A saved account with **stored access** has provider-held credentials/session material that can restore its session locally without network; a credential-less account has no stored access.

- **Save for switching:** after successful sign-in, the provider may store credentials/session material for that account where the platform permits, so switching back or silent re-authentication can avoid re-entering credentials. The provider never exposes secrets to the app database, UI, logs, wire, analytics, or other backends.
- **Switch account:** available from the Account menu and from the signed-out saved-accounts view. Selecting a saved account with stored access restores its session locally and activates that account; when online, validation/renewal may run and silently renew it. When the app is offline, or validation cannot connect, times out, or is otherwise inconclusive, that is treated as offline: the restored session stays active, the account activates with its cached content, and the offline indicator shows; no sign-in flow opens. Only when saved access is missing, genuinely rejected/expired by the backend, or interactive sign-in/redirect/MFA is required does that account's sign-in flow open, with its connection and identity prefilled. Switching hides the previous account's data and exposes no private content before the target session is restored or sign-in completes. Offline switching keeps the previous account's data hidden and isolated. It does not delete either account's credentials or local data and does not affect other saved accounts. Signing in as a different user on the same connection creates a new `(connectionId, userId)` scope; earlier account data stays isolated.
- **Sign out:** ends the backend session where supported, removes that account's saved credentials/session material and active connection, and leaves a credential-less saved-account entry. Its local per-user data (caches, queues, settings, reader state) stays on device, isolated and hidden until the same user signs in again; queued unsynced changes remain queued and replay after re-authentication. Other saved accounts are unaffected.
- **Remove account:** explicit destructive action from the saved-accounts view with confirmation. It removes the saved-account entry, provider-held credentials/session material (including inactive accounts), and all local per-user data, settings, caches, queues, and connection state for that account; other accounts are unaffected. If pending unsynced changes exist, the confirmation explains they will be discarded. It attempts to end a remote session where supported but always completes local removal and cannot be undone.
- **Silent re-authentication:** when a session is genuinely rejected/expired by the backend and the provider holds saved access for that account, the provider may silently re-establish or renew the session without prompting. Network-related, timeout, or inconclusive validation failures are not expiry and are treated as offline: cached content stays available with the offline indicator and no sign-in prompt opens; validation may retry later. Only when saved access is missing, genuinely rejected/expired, or interactive sign-in/redirect/MFA is required does the app prompt the reader, preserving context per session-expiry behavior. A credential-less saved account never re-authenticates silently; it requires its sign-in flow.
- **Saved accounts view:** lists saved accounts' non-secret identity/service/server metadata, marks accounts that need sign-in, offers Add another account (Connect flow) and per-account Remove, and shows no private content or counts before that account's session is restored or authentication completes.

## Auth capabilities

### Connection & auth options
First use selects a service representation and server address; the auth provider reports available auth option(s) and metadata. With saved accounts and no active session the app shows the saved-accounts view and offers Add another account / Connect. The chosen option runs (or **None** proceeds directly); success reaches the requested screen or Feed. Already connected and signed in opens the requested screen directly. For connecting or interactive sign-in, cancelled/denied/invalid credentials/unavailable/network errors return a plain-language explanation and next step, never a raw error; invalid credentials preserve entered values (password stays masked) and never echo password. For a saved account with stored access, offline/network/timeout/inconclusive validation instead follows the offline saved-account behavior below. No app account creation, password reset, or password change; point to the backend or administrator.

### Session lifecycle
- Establish a per-user session and expose signed-in identity/profile information the app needs.
- Restore a stored session on launch; saved accounts with stored access restore locally and activate, while credential-less accounts open their sign-in flow. When online, validation/renewal may run. Offline launch or saved-account switching with stored access—and launch/switch validation that cannot connect, times out, or is inconclusive—is treated as offline: the restored session stays active, cached content shows with the offline indicator, previous account data stays hidden and isolated, and no credentials or data are deleted. If online validation later genuinely rejects/expires the session, the normal expiry flow applies. Only missing saved access, genuine backend rejection/expiry, or interactive sign-in/redirect/MFA opens the sign-in flow.
- Detect genuine expiry during use; if the provider holds saved credentials, attempt silent re-authentication first and continue/retry without prompting where successful. Network-related, timeout, or inconclusive validation/silent-renewal failures are treated as offline, keeping cached content available with the offline indicator and no sign-in prompt. Otherwise prompt in place; re-authentication uses the backend's auth option(s) and preserves current page, article, scroll, and unsaved form input where possible. Failed/cancelled re-auth keeps cached content visible read-only for synced actions and prompts again when needed.
- Sign out ends the backend session where supported; always clears that account's saved credentials/session material and active connection while leaving a credential-less saved-account entry and keeping per-user local data (caches, queues, settings, reader state) isolated and hidden until the same user signs in again. A no-auth backend has no session to end but still clears session material. Pending unsynced changes remain queued and sync after re-authentication; no silent loss. Other saved accounts are unaffected.
- Multiple saved accounts, users, or servers over time on one device stay fully isolated; switching accounts hides the previous account's data, and the next user never sees previous content, settings, or connection state without that user's session being restored from stored access or signing in as that user.
- Saved-account switching is available for network backends in Version 0; future local/self-hosted local-user provisioning and first-user setup UX is designed when those backends are in scope (OQ-34).

### Errors & cancellation
Plain-language structured error categories map to UI next steps: unreachable/retry/change server, invalid credentials, cancelled/denied, account not set up/disabled, unauthorised, MFA timeout, network failure. Never expose raw backend errors or private content before that account's session is restored or authentication completes; preserve the destination and input where possible. For a saved account with stored access, unreachable/network/timeout/inconclusive validation maps to offline cached use, not a sign-in error or session expiry.

### Privacy & security
Credentials and redirect exchanges are used only to establish and maintain the session; saved credentials follow the same protected-storage and non-exposure rules and are never shown outside the auth flow. Auth state stays scoped per user and connection. Authentication never adds unread counts, notifications, automatic refresh, or feed changes; it responds only to reader actions and session validity.

## GReader (Version 0)
- **Version 0 service representation:** the GReader backend is exposed through one service representation, FreshRSS over GReader (`freshrss-greader`), displayed as `FreshRSS (GReader)`. App/core maps the service representation to the GReader backend and FreshRSS behavior profile and selects that provider; the provider receives the resolved profile/target, not the reader-facing service id. The selected representation is stored with saved-account metadata and displayed on saved-account cards and Account; further GReader-compatible representations are added only after their profile behavior is implemented and tested.
- **Version 0 reader access uses GReader API-password credentials.** The generic GReader backend authenticates through the GReader API (`ClientLogin`/API password), exposed as provider-defined credential fields with labels and plain-language help. The selected service representation may tailor field help for its product (FreshRSS points to enabling API access and using the API password in FreshRSS); future GReader-compatible representations add their own help without changing the backend. Server web access-control modes (Form, HTTP/SSO/OIDC, No Authentication) govern the server's web interface, do not authenticate GReader API requests, and are not app auth options: Version 0 exposes no redirect or `none` option for the GReader backend.
- **Session expiry and sign-out:** genuinely rejected GReader sessions map to `session_expired`; the provider may silently re-authenticate using saved API credentials where accepted and otherwise prompts. Stored access restores a saved GReader account locally for offline launch and switching with cached content and the offline indicator; validation that cannot connect, times out, or is inconclusive is treated as offline rather than expiry or sign-in. GReader API authentication has no remote sign-out endpoint, so sign-out clears local credentials/session material, leaves a credential-less saved account and local data hidden on device, and reports `not_supported`. Multiple GReader accounts (same or different servers) use the saved-account switching behavior.
- **FreshRSS extension (Post-Version 0, unimplemented):** FreshRSS-specific behavior is extension-only and not yet implemented. If the optional FreshRSS extension later adds endpoints for Otium, FreshRSS authentication (including SSO/redirect sign-in) stays inside the FreshRSS auth provider under the approved Auth doc; the extension must enforce FreshRSS access rules for its endpoint rather than assuming authentication from transport. Migration between plain FreshRSS via GReader and the extension backend is deferred.
- No GReader/FreshRSS-specific auth labels, modes, identifiers, or concepts leak into UI or other backends beyond provider/representation-supplied labels/help.

## Future backend notes

### Fully local backend
All auth/session stays on device; no network required. Supports multiple local users from the start with isolated data, preferences, queues, and sessions. Uses the same Auth behavior with **None** (for a specific implicit/default local user) or local user selection/credentials as that backend's UX is designed (OQ-34); no cross-device session.

### Fully self-hosted backend
Own accounts and sessions from the start. May offer multiple auth options for one deployment through the same Auth behavior, including **Redirect** for SSO/OIDC/passkey/browser handoff, **Credentials** for passwords, tokens, or app passwords (with optional MFA/OTP), and **None** where deliberately configured; server selection and connection follow the same app flow; no FreshRSS API or auth assumptions.

## Implications for the current UX docs
- Backend connection, sign-in, session expiry, and sign-out are governed by this doc; the [Backend](backend.md) doc handles per-user reader data once a session exists.
- Existing S-01/S-02/S-09, F-01/F-02/F-13, AUTH-01–13, and copy rules stay backend-agnostic. Saved accounts add the saved-accounts view and remove-account confirmation to S-01 and Switch account to S-09; stored access restores locally for offline launch/switching, network/timeout/inconclusive validation is treated as offline, and silent re-authentication precedes the S-02 prompt only for genuine rejection/expiry or required interactive sign-in. Multiple auth options for one deployment require a choice UI design update when such a backend enters scope.
- Account creation, password reset/change, and user administration remain with the backend/administrator; the app only provides credential entry.
- No other technical direction beyond [Backend](backend.md) and Auth is approved; new technical direction is added only when accepted.

## Open questions for auth
Open questions tracked in [decisions](../../../decisions.md):
- **OQ-34:** local user provisioning/first-user setup and local user-selection sign-in UX for future fully local/self-hosted backends designed when those backends are in scope; users from start; saved-account switching for authenticated accounts follows this doc.
