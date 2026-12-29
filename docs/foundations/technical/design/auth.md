# Auth

> **Status:** Approved: backend connection, authentication, session lifecycle, and ownership. Authentication is independent of any API transport or data wire format; the [Backend](backend.md) doc consumes the signed-in session it establishes. No APIs, protocols, data formats, or stack choices; those remain implementation and architecture decisions as Version 0 proceeds.

## Purpose

Every screen/flow/feature that connects, signs in, restores a session, re-authenticates, or signs out uses the app's approved authentication behavior, never a backend's specific sign-in mechanism. That behavior answers: *How does the app connect to this backend and obtain, keep, or end a per-user session without knowing the backend, and without tying authentication to any one API?* UX defines required auth behavior; backend access-control modes never drive UX.

Authentication is separate from [Backend](backend.md) because it varies independently of data capabilities. The same backend deployment may expose more than one sign-in method, and different backends need different sign-in mechanisms behind the same app behaviour.

## Auth options

A backend connection exposes one or more sign-in options. Each option has one of three kinds:

- **Redirect** — browser handoff to the reader/backend or identity provider (for example SSO/OIDC/reverse proxy, backend-hosted login, or passkey).
- **Credentials** — ordered, backend-defined credential fields with backend-supplied labels and plain-language help, such as username/password, API password, API key/token, or app password; may include an optional continuation challenge such as MFA/OTP.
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
- Keeping backend-specific auth details inside the provider; server-specific auth/access-control modes never reach other backends or UI. Where a backend client library bundles auth and data (for example GReader), a private runtime may own the library instance and expose only auth control to the provider and a data-only capability to the Backend adapter.
- Exposing every auth option a backend deployment supports through the same auth behavior; where a current backend version/scope deliberately uses one mechanism (GReader Version 0 API-password credentials), the provider exposes that mechanism only.

### App owns
- Backend connection selection (backend type + server address) and local stored connection/session state.
- Rendering generic auth screens from backend-supplied labels/help; preserving current page, open article, scroll, and unsaved form input across re-authentication.
- Sign-out confirmation and clearing per-user credentials/session material and active connection state while keeping per-user local data isolated and inaccessible until the same user signs in again; account removal clears local data. Multiple users or servers over time on one device stay isolated.

### Never part of auth
Unread counts or reader content/state; backend-specific identifiers, concepts, or logic in UI; assumptions that sign-in is SSO, one credential type, or FreshRSS-specific; transport or API security-scheme details dictating the app's auth flow; credentials exposed to other parts of the app, logs, analytics, or tracking.

## Auth capabilities

### Connection & auth options
First use selects backend type and server address; the auth provider reports available auth option(s) and metadata. The chosen option runs (or **None** proceeds directly); success reaches the requested screen or Feed. Already connected and signed in opens the requested screen directly. Cancelled/denied/invalid credentials/unavailable/network errors return a plain-language explanation and next step, never a raw error; invalid credentials preserve username, clear password, and never echo password. No app account creation, password reset, or password change; point to the backend or administrator.

### Session lifecycle
- Establish a per-user session and expose signed-in identity/profile information the app needs.
- Restore a stored session on launch; offline launch with a previously valid session shows cached content plus the offline indicator; validation when online failing uses the normal expiry flow.
- Detect expiry during use and prompt in place; re-authentication uses the backend's auth option(s) and preserves current page, article, scroll, and unsaved form input where possible. Failed/cancelled re-auth keeps cached content visible read-only for synced actions and prompts again when needed.
- Sign out ends the backend session where supported; always clears local credentials/session material and the active connection. Per-user local data (caches, queues, settings, reader state) stays on the device, isolated and inaccessible until the same user signs in again. A no-auth backend has no session to end but still clears session material. Pending unsynced changes remain queued and sync after re-authentication; no silent loss.
- Multiple users or servers over time on one device stay fully isolated; the next user never sees previous content, settings, or connection state without signing in as that user.
- Future local/self-hosted user-switching UX is designed when those backends are in scope; every backend has users from the start.

### Errors & cancellation
Plain-language structured error categories map to UI next steps: unreachable/retry/change server, invalid credentials, cancelled/denied, account not set up/disabled, unauthorised, MFA timeout, network failure. Never expose raw backend errors or private content before authentication; preserve the destination and input where possible.

### Privacy & security
Credentials and redirect exchanges are used only to establish the session; they are never sent to third-party tracking/analytics/profiling or other backends and are not shown beyond the auth flow. Auth state stays scoped per user and connection. Authentication never adds unread counts, notifications, automatic refresh, or feed changes; it responds only to reader actions and session validity.

## GReader (Version 0)
- **Version 0 reader access uses GReader API-password credentials.** The generic GReader backend authenticates through the GReader API (`ClientLogin`/API password), exposed as backend-supplied credential fields with labels and plain-language help. Plain FreshRSS works through its standard GReader API (enable API access and set the API password in Profile); other GReader-compatible servers may supply their own credential labels/help. Server web access-control modes (Form, HTTP/SSO/OIDC, No Authentication) govern the server's web interface, do not authenticate GReader API requests, and are not app auth options: Version 0 exposes no redirect or `none` option for the GReader backend.
- **Session expiry and sign-out:** rejected GReader sessions map to `session_expired`; GReader API authentication has no remote sign-out endpoint, so sign-out clears local credentials/session material, leaves local data hidden on device, and reports `not_supported`.
- **FreshRSS extension (Post-Version 0, unimplemented):** FreshRSS-specific behavior is extension-only and not yet implemented. If the optional FreshRSS extension later adds endpoints for Otienne, FreshRSS authentication (including SSO/redirect sign-in) stays inside the FreshRSS auth provider under the approved Auth doc; the extension must enforce FreshRSS access rules for its endpoint rather than assuming authentication from transport. Migration between plain FreshRSS via GReader and the extension backend is deferred.
- No GReader/FreshRSS-specific auth labels, modes, identifiers, or concepts leak into UI or other backends beyond provider-supplied labels/help.

## Future backend notes

### Fully local backend
All auth/session stays on device; no network required. Supports multiple local users from the start with isolated data, preferences, queues, and sessions. Uses the same Auth behavior with **None** (for a specific implicit/default local user) or local user selection/credentials as that backend's UX is designed (OQ-34); no cross-device session.

### Fully self-hosted backend
Own accounts and sessions from the start. May offer multiple auth options for one deployment through the same Auth behavior, including **Redirect** for SSO/OIDC/passkey/browser handoff, **Credentials** for passwords, tokens, or app passwords (with optional MFA/OTP), and **None** where deliberately configured; server selection and connection follow the same app flow; no FreshRSS API or auth assumptions.

## Implications for the current UX docs
- Backend connection, sign-in, session expiry, and sign-out are governed by this doc; the [Backend](backend.md) doc handles per-user reader data once a session exists.
- Existing S-01/S-02/S-09, F-01/F-02/F-13, AUTH-01–09, and copy rules stay backend-agnostic. Multiple auth options for one deployment require a choice UI design update when such a backend enters scope.
- Account creation, password reset/change, and user administration remain with the backend/administrator; the app only provides credential entry.
- No other technical direction beyond [Backend](backend.md) and Auth is approved; new technical direction is added only when accepted.

## Open questions for auth
Open questions tracked in [decisions](../../../decisions.md):
- **OQ-34:** user-switching/sign-in UX for future fully local/self-hosted backends designed when those backends are in scope; users from start; the same auth behavior applies to all backends.
