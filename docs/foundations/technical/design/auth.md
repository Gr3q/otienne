# Auth

> **Status:** Approved: backend connection, authentication, session lifecycle, and ownership. Authentication is independent of any API transport or data wire format; the [Backend](backend.md) doc consumes the signed-in session it establishes. No APIs, protocols, data formats, or stack choices; those remain implementation and architecture decisions as Version 0 proceeds.

## Purpose

Every screen/flow/feature that connects, signs in, restores a session, re-authenticates, or signs out uses the app's approved authentication behavior, never a backend's specific sign-in mechanism. That behavior answers: *How does the app connect to this backend and obtain, keep, or end a per-user session without knowing the backend, and without tying authentication to any one API?* UX defines required auth behavior; backend access-control modes never drive UX.

Authentication is separate from [Backend](backend.md) because it varies independently of data capabilities. The same backend deployment may expose more than one sign-in method, and different backends need different sign-in mechanisms behind the same app behaviour.

## Auth options

A backend connection exposes one or more sign-in options. Each option has one of three kinds:

- **Redirect** — SSO/OIDC/reverse-proxy handoff to the reader or identity provider.
- **Credentials** — username/password or API password, with backend-supplied labels and plain-language help.
- **None** — no sign-in step.

If one option is available, the app proceeds with it. If a deployment offers several, the reader chooses between them; the choice UI is designed when such a backend is in scope. No backend assumes SSO-only or password-only access.

## Ownership

### Backend/identity side owns
- Accounts/identity, access-control configuration, credential validation, redirect/identity-provider exchange, sessions, and per-user isolation.
- Auth option metadata: available option kinds, credential labels/help, and plain-language error categories.
- Ending backend sessions on sign-out where supported.

### Auth adapter owns
- Translating a backend's auth mechanism(s) into app auth operations: start/cancel, redirect handoff, credential submission, session establish/restore/renew, expiry detection, and sign-out.
- Keeping backend-specific auth details inside the adapter; FreshRSS access-control modes never reach other backends or UI.
- Exposing every auth option a backend deployment supports through the same auth behavior.

### App owns
- Backend connection selection (backend type + server address) and local stored connection/session state.
- Rendering generic auth screens from backend-supplied labels/help; preserving current page, open article, scroll, and unsaved form input across re-authentication.
- Sign-out confirmation and clearing per-user caches/queues/settings/credentials/connection state; multiple users or servers over time on one device stay isolated.

### Never part of auth
Unread counts or reader content/state; backend-specific identifiers, concepts, or logic in UI; assumptions that sign-in is SSO, one credential type, or FreshRSS-specific; transport or API security-scheme details dictating the app's auth flow; credentials exposed to other parts of the app, logs, analytics, or tracking.

## Auth capabilities

### Connection & auth options
First use selects backend type and server address; the backend/adapter reports available auth option(s) and metadata. The chosen option runs (or **None** proceeds directly); success reaches the requested screen or Feed. Already connected and signed in opens the requested screen directly. Cancelled/denied/invalid credentials/unavailable/network errors return a plain-language explanation and next step, never a raw error; invalid credentials preserve username, clear password, and never echo password. No app account creation, password reset, or password change; point to the backend or administrator.

### Session lifecycle
- Establish a per-user session and expose signed-in identity/profile information the app needs.
- Restore a stored session on launch; offline launch with a previously valid session shows cached content plus the offline indicator; validation when online failing uses the normal expiry flow.
- Detect expiry during use and prompt in place; re-authentication uses the backend's auth option(s) and preserves current page, article, scroll, and unsaved form input where possible. Failed/cancelled re-auth keeps cached content visible read-only for synced actions and prompts again when needed.
- Sign out ends the backend session where supported; always clears local credentials, per-user caches/queues/settings, and backend connection; a no-auth backend has no session to end but still clears local state. Pending unsynced changes are handled by the sign-out flow before clearing.
- Multiple users or servers over time on one device stay fully isolated; the next user never sees previous content, settings, or connection state.
- Future local/self-hosted user-switching UX is designed when those backends are in scope; every backend has users from the start.

### Errors & cancellation
Plain-language structured error categories map to UI next steps: unreachable/retry/change server, invalid credentials, cancelled/denied, account not set up/disabled, unauthorised, MFA timeout, network failure. Never expose raw backend errors or private content before authentication; preserve the destination and input where possible.

### Privacy & security
Credentials and redirect exchanges are used only to establish the session; they are never sent to third-party tracking/analytics/profiling or other backends and are not shown beyond the auth flow. Auth state stays scoped per user and connection. Authentication never adds unread counts, notifications, automatic refresh, or feed changes; it responds only to reader actions and session validity.

## FreshRSS
- All FreshRSS access-control modes work through the same auth behavior: Form Authentication (credentials; FreshRSS API access uses the API password from Profile, with backend-supplied help), HTTP Authentication including reverse-proxy SSO/OIDC (redirect or credentials as configured), and No Authentication (none).
- Version 0 works without the optional extension. The FreshRSS auth adapter handles plain FreshRSS and any optional extension path; if the extension adds server-side endpoints for Otienne, FreshRSS authentication stays inside that adapter and the extension must enforce FreshRSS access rules for its endpoint rather than assuming authentication from transport.
- Session expiry and sign-out follow F-01/F-02/F-13; sign-out ends the FreshRSS session where supported.
- No FreshRSS-specific auth labels, modes, identifiers, or concepts leak into UI or other backends.

## Future backend notes

### Fully local backend
All auth/session stays on device; no network required. Uses the same auth behavior with **None** or local user selection/credentials as that backend's UX is designed; users isolated on device; no cross-device session.

### Fully self-hosted backend
Own accounts and sessions from the start. May offer multiple auth options for one deployment (redirect, credentials, or none) through the same auth behavior; server selection and connection follow the same app flow; no FreshRSS API or auth assumptions.

## Implications for the current UX docs
- Backend connection, sign-in, session expiry, and sign-out are governed by this doc; the [Backend](backend.md) doc handles per-user reader data once a session exists.
- Existing S-01/S-02/S-09, F-01/F-02/F-13, AUTH-01–09, and copy rules stay backend-agnostic. Multiple auth options for one deployment require a choice UI design update when such a backend enters scope.
- Account creation, password reset/change, and user administration remain with the backend/administrator; the app only provides credential entry.
- No other technical direction beyond [Backend](backend.md) and Auth is approved; new technical direction is added only when accepted.

## Open questions for auth
Open questions tracked in [decisions](../../../decisions.md):
- **OQ-34:** user-switching/sign-in UX for future fully local/self-hosted backends designed when those backends are in scope; users from start; the same auth behavior applies to all backends.
