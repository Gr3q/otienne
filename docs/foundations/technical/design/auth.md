# Auth

> **Status:** Approved: backend connection, authentication, session lifecycle, and ownership. Authentication is independent of any API transport or data wire format; the [Backend](backend.md) doc consumes the signed-in session it establishes. No APIs, protocols, data formats, or stack choices; those remain implementation and architecture decisions as Version 0 proceeds.

Evidence and review decisions: [technical research](../research/README.md), [auth storage and device unlock](../research/auth-storage-and-device-unlock.md), and [backend, auth, and protocol research](../research/backend-and-auth.md). These are evidence and proposals, not approved design direction.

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
- Storing per-account credentials and session material for saved-account switching and silent re-authentication in protected platform storage where available (OS secure store; otherwise session-only for the current run), per [Protected storage and stored access](#protected-storage-and-stored-access); never exposing secrets to the app database, logs, wire, analytics, or other backends.

### App owns
- Backend connection selection: a service representation (a reader-facing service that maps many-to-one to an actual backend kind, such as FreshRSS over GReader, FreshRSS with the extension, or the on-device local backend) plus server address when the selected service requires one, with plain-language help stating where that service keeps reader data; non-secret saved-account metadata (including the selected service representation), active-account selection, and local stored connection/session lifecycle state.
- Rendering generic auth screens from provider-supplied labels/help with optional representation-tailored help; preserving current page, open article, scroll, and unsaved form input across re-authentication.
- Switching between saved accounts, signing out, and removing an account per [Saved accounts and account actions](#saved-accounts-and-account-actions). Multiple users, accounts, or servers over time on one device stay isolated.

### Never part of auth
Unread counts or reader content/state; backend-specific identifiers, concepts, or logic in UI; assumptions that sign-in is SSO, one credential type, or FreshRSS-specific; transport or API security-scheme details dictating the app's auth flow; credentials exposed to other parts of the app, logs, analytics, or tracking.

## Saved accounts and account actions

A device may keep multiple saved accounts. Each saved account belongs to one backend connection and one signed-in user scope `(connectionId, userId)`; different saved accounts may use the same or different backend kinds or server addresses. Only one account/session is active in the app UI at a time; other saved accounts and their data stay isolated and inaccessible until switched to with a session restored or authenticated.

The app stores only non-secret saved-account metadata (backend kind, selected service representation, server address/display label when applicable, identity/profile fields when known, and local bookkeeping). Credentials and session material stay with the Auth provider in protected platform storage where available (OS secure store); a provider whose backend has no credentials (the local backend) owns non-secret on-device session material that restores offline without the OS secure store.

### Protected storage and stored access

A saved account with **stored access** has provider-held credentials/session material that can restore its session locally without network; a credential-less account has no stored access. Device unlock/biometric gating is deferred until after Version 0 and is not a backend auth option.

- **Session-only mode (no OS secure-store implementation):** credentials are session-only for the current run while saved-account metadata and local data still persist. Restart leaves credential-backed saved accounts credential-less and requiring sign-in without losing local data; providers with their own non-secret on-device session material (the local backend) restore normally. Sign-out and removal clear current-session secrets, complete locally, and do not queue OS-store cleanup that cannot run, while existing pending cleanup entries can resolve.
- **Supported or configured store temporarily unavailable:** a supported platform store that fails to open or probe, or a configured protected platform store that is temporarily unreachable, is unavailable, not absent. It preserves stored access, secrets, and pending cleanup for retry; missing or corrupt/unreadable stored session material is different and requires sign-in and clears provider access.
  - The fallback serves current-session secrets and reports missing persistent access as unavailable rather than absent; it retries opening/probing the store on saved-access reads and new sign-in writes, and switches to persistent operation once available in the same run without clearing current-session secrets.
  - When the store cannot be reached temporarily, sign-out and removal still complete locally and keep a non-secret pending cleanup record. Pending cleanup retries clearing provider-held secrets on later launches, app resume/window focus or auth-state refresh, and when the store becomes available.
  - Signing in through a working persistent platform store replaces stale stored secrets and resolves pending cleanup; signing in through session-only or temporarily unavailable fallback keeps it queued so old persistent secrets are cleared later without deleting new persistent access.
- **No credential exposure:** secrets never reach the app database, UI, logs, wire, analytics, or other backends.

### Account actions

#### Save for switching
After successful sign-in, the provider may store credentials/session material for that account where the platform permits, so switching back or silent re-authentication can avoid re-entering credentials.

#### Switch account
Available from the Account menu and from the signed-out saved-accounts view. Selecting a saved account with stored access restores its session locally and activates that account; when online, validation/renewal may run and silently renew it. When the app is offline, or validation cannot connect, times out, or is otherwise inconclusive, that is treated as offline: the restored session stays active, the account activates with its cached content, and the offline indicator shows; selection reports whether validation completed or was deferred so the app can preserve the offline indicator and retry validation later; no sign-in flow opens. Only when saved access is missing, genuinely rejected/expired by the backend, or interactive sign-in/redirect/MFA is required does that account's sign-in flow open, with its connection and identity prefilled. Storage unavailability, session-only mode, and corrupt/unreadable stored material follow [Protected storage and stored access](#protected-storage-and-stored-access). Switching hides the previous account's data and exposes no private content before the target session is restored or sign-in completes. Offline switching keeps the previous account's data hidden and isolated. It does not delete either account's credentials or local data and does not affect other saved accounts. Signing in as a different user on the same connection creates a new `(connectionId, userId)` scope; earlier account data stays isolated.

#### Sign out
Ends the backend session where supported, removes that account's saved credentials/session material and active connection, and leaves a credential-less saved-account entry. A no-auth backend has no session to end but still clears session material. When a configured protected platform store is unreachable temporarily, local sign-out still completes and pending provider-secret cleanup follows [Protected storage and stored access](#protected-storage-and-stored-access); in session-only mode, sign-out completes without pending cleanup. Its local per-user data (caches, queues, settings, reader state) stays on device, isolated and hidden until the same user signs in again; queued unsynced changes remain queued and replay after re-authentication, with no silent loss. Other saved accounts are unaffected.

#### Remove account
Explicit destructive action from the saved-accounts view with confirmation. It removes the saved-account entry, provider-held credentials/session material (including inactive accounts), and all local per-user data, settings, caches, queues, local migration snapshots containing its metadata, and connection state for that account; other accounts are unaffected. When a configured protected platform store is unreachable temporarily, local removal still completes and a non-secret pending cleanup record follows [Protected storage and stored access](#protected-storage-and-stored-access); in session-only mode, removal completes without pending cleanup. If pending unsynced changes exist, the confirmation explains they will be discarded. It attempts to end a remote session where supported but always completes local removal and cannot be undone.

#### Silent re-authentication
When a session is genuinely rejected/expired by the backend and the provider holds saved access for that account, the provider may silently re-establish or renew the session without prompting. Network-related, timeout, or inconclusive validation failures are not expiry and are treated as offline: cached content stays available with the offline indicator and no sign-in prompt opens; validation may retry later. Only when saved access is missing, genuinely rejected/expired, or interactive sign-in/redirect/MFA is required does the app prompt the reader, preserving context per session-expiry behavior. A credential-less saved account never re-authenticates silently; it requires its sign-in flow.

#### Saved accounts view
Lists saved accounts' non-secret identity/service/server metadata, marks accounts that need sign-in, offers Add another account (Connect flow) and per-account Remove, and shows no private content or counts before that account's session is restored or authentication completes.

## Auth capabilities

### Connection & auth options
First use selects a service representation and, when the service requires one, a server address; the auth provider reports available auth option(s) and metadata. With saved accounts and no active session the app shows the saved-accounts view and offers Add another account / Connect. The chosen option runs (or **None** proceeds directly); success reaches the requested screen or Feed. Already connected and signed in opens the requested screen directly. For connecting or interactive sign-in, cancelled/denied/invalid credentials/unavailable/network errors return a plain-language explanation and next step, never a raw error; invalid credentials preserve entered values (password stays masked) and never echo password. Saved-account offline/validation behavior follows [Saved accounts and account actions](#saved-accounts-and-account-actions). No account creation, password reset, or password change for network backends; point to the backend or administrator. The local backend's username step signs in to an existing local user or creates a local user on the device (provisional, no password).

### Session lifecycle
- Establish a per-user session and expose signed-in identity/profile information the app needs.
- Restore a stored session on launch: saved accounts with stored access restore locally and activate, while credential-less accounts open their sign-in flow. Online validation/renewal may run; offline launch or launch validation that cannot connect, times out, or is inconclusive follows the offline behavior in [Switch account](#switch-account) (restored session stays active, cached content + offline indicator, previous data hidden/isolated, no deletion, no sign-in). Protected-storage availability, session-only mode, and corrupt/unreadable stored material follow [Protected storage and stored access](#protected-storage-and-stored-access); the local backend restores its non-secret on-device session records offline. If online validation later genuinely rejects/expires the session, the normal expiry flow applies; only missing saved access, genuine backend rejection/expiry, or interactive sign-in/redirect/MFA opens the sign-in flow.
- Detect genuine expiry during use: if the provider holds saved credentials, attempt silent re-authentication first and continue/retry without prompting where successful; network-related, timeout, or inconclusive validation/silent-renewal failures are treated as offline, keeping cached content available with the offline indicator and no sign-in prompt. Otherwise prompt in place; re-authentication uses the backend's auth option(s) and preserves current page, article, scroll, and unsaved form input where possible. Failed/cancelled re-auth keeps cached content visible read-only for synced actions and prompts again when needed.
- Sign out, removal, and saved-account isolation follow [Account actions](#account-actions). Saved-account switching is available in Version 0 for network backends and for local users selected by username. Local user provisioning is the username step for now; password protection, encryption at rest, and richer local user administration or first-user setup remain open under OQ-34.

### Errors & cancellation
Plain-language structured error categories map to UI next steps: unreachable/retry/change server, invalid credentials, cancelled/denied, account not set up/disabled, unauthorised, MFA timeout, network failure. Never expose raw backend errors or private content before that account's session is restored or authentication completes; preserve the destination and input where possible. For a saved account with stored access, unreachable/network/timeout/inconclusive validation maps to offline cached use, not a sign-in error or session expiry.

### Privacy & security
Credentials and redirect exchanges are used only to establish and maintain the session; saved credentials follow the same protected-storage and non-exposure rules and are never shown outside the auth flow. Auth state stays scoped per user and connection. Authentication never adds unread counts, notifications, automatic refresh, or feed changes; it responds only to reader actions and session validity.

## GReader (Version 0)
- **Version 0 service representation:** the GReader backend is exposed through one service representation, FreshRSS over GReader (`freshrss-greader`), displayed as `FreshRSS (GReader)`. App/core maps the service representation to the GReader backend and FreshRSS behavior profile and selects that provider; the provider receives the resolved profile/target, not the reader-facing service id. The selected representation is stored with saved-account metadata and displayed on saved-account cards and Account; further GReader-compatible representations are added only after their profile behavior is implemented and tested.
- **Version 0 reader access uses GReader API-password credentials.** The generic GReader backend authenticates through the GReader API (`ClientLogin`/API password), exposed as provider-defined credential fields with labels and plain-language help. The selected service representation may tailor field help for its product (FreshRSS points to enabling API access and using the API password in FreshRSS); future GReader-compatible representations add their own help without changing the backend. Server web access-control modes (Form, HTTP/SSO/OIDC, No Authentication) govern the server's web interface, do not authenticate GReader API requests, and are not app auth options: Version 0 exposes no redirect or `none` option for the GReader backend.
- **Session expiry and sign-out:** genuinely rejected GReader sessions map to `session_expired`; the provider may silently re-authenticate using saved API credentials where accepted and otherwise prompts. Stored access, offline/inconclusive validation, saved-account switching, sign-out, and removal follow the canonical [Saved accounts and account actions](#saved-accounts-and-account-actions) rules. GReader API authentication has no remote sign-out endpoint, so sign-out clears local credentials/session material, leaves a credential-less saved account and local data hidden on device, and reports `not_supported`. Multiple GReader accounts (same or different servers) use the saved-account switching behavior.
- No GReader/FreshRSS-specific auth labels, modes, identifiers, or concepts leak into UI or other backends beyond provider/representation-supplied labels/help.

## FreshRSS extension (Version 0)
FreshRSS-specific authentication is extension-only. Version 0 exposes service representation `freshrss-extension`, displayed `FreshRSS (extension)`, backed by the `freshrss` backend kind and the generic FreshRSS ClientAuth extension; the selected representation is saved-account metadata. Connection requires the reader's FreshRSS address and the optional ClientAuth extension installed and enabled on that server; plain FreshRSS continues to work through the GReader backend without it. The extension exposes FreshRSS authentication through an OAuth 2.0-style authorization-code bridge with registered clients, allowed redirect URIs, PKCE, opaque bearer tokens, userinfo, and revocation; Otium registers client `otium` with redirect callback `otium://auth/callback`. A separate Otium storage extension is planned for reader data and preferences and is not part of Version 0. Migration between GReader and the extension backend is deferred.

- **Form authentication → Credentials:** provider-supplied username and FreshRSS password fields (not the GReader API password), verified by FreshRSS's native user/password rules through the extension token grant. Existing FreshRSS enabled accounts only; no separate registration, password reset, or user administration in app.
- **HTTP authentication → Redirect:** browser handoff through the FreshRSS web authentication flow so the server, reverse proxy, or identity provider completes access control; the extension's authorize endpoint returns a one-time authorization code to the app, exchanged for an access token. Covers HTTP authentication modes including reverse-proxy header authentication.
- **OpenID Connect / SSO → Redirect:** when FreshRSS is configured for OIDC with HTTP authentication, the provider redirects directly to the configured identity provider using Authorization Code + PKCE and the app's registered redirect callback; the FreshRSS extension performs server-side code exchange and ID-token validation through its OIDC token grant, enforces FreshRSS access rules, and maps the configured identity claim to an enabled FreshRSS user (auto-registering only when FreshRSS is configured to allow it). The identity-provider client must allow the app's redirect callback. If OIDC configuration is unavailable, the provider falls back to the FreshRSS web-authentication redirect.
- **No authentication → None:** completes with FreshRSS's configured default user without input through the extension none grant.
- **Sessions and isolation:** the provider stores provider-issued access tokens in protected storage where available and follows [Protected storage and stored access](#protected-storage-and-stored-access) and [Account actions](#account-actions). Restore works locally; online validation calls the extension userinfo endpoint to check the token and that the FreshRSS user remains enabled; genuine rejection or revocation clears stored access and requires sign-in, while network or inconclusive failures are offline. Sign-out and removal clear local material and attempt token revocation where reachable. Multiple FreshRSS users and connections remain isolated by `(connectionId, userId)`.
- **Access enforcement and leakage:** the ClientAuth extension must enforce FreshRSS access rules, registered clients, and allowed redirect URIs for every endpoint itself rather than assuming transport authentication; FreshRSS-specific auth details stay inside the extension/provider. The reader sees only the service label, all-server data-location help, provider-supplied fields/help, and identity.

## Fully local backend (Version 0)
All auth/session stays on device; no network required. Version 0 exposes it as service representation `local`, displayed `On this device`, with all-local data-location help and no server address. App/core maps it to the `local` backend kind and local behavior profile.

- **Multiple local users from the start:** each local user has a distinct opaque `userId` and isolated data, preferences, queues, and sessions. The provider exposes one **Credentials** option with a single non-secret `username` field (provisional: no password). Entering an existing username signs in to that local user; entering a new username creates a local user on this device. Blank or control-only usernames are rejected with plain validation copy. There is no separate registration, password reset, or user-administration screen; password protection, encryption at rest, and richer provisioning remain open under OQ-34.
- **Offline sessions:** local sessions are non-secret provider-owned material persisted on device. `restoreSession` and `validateSession` always work offline with no expiry. Saved local accounts restore/switch offline like other stored-access accounts.
- **Sign-out and removal:** sign-out returns `not_supported` and clears local session material while keeping the saved account and its per-user data hidden until the same username signs in again. Account removal clears the local session and app-owned local data; local has no remote session.
- **No backend-specific leakage:** the reader sees only the service label, data-location help, provider-supplied username label/help, and local identity; no filesystem paths, database details, or local backend concepts cross the boundary.

## Future backend notes

### Fully self-hosted backend
Own accounts and sessions from the start. May offer multiple auth options for one deployment through the same Auth behavior, including **Redirect** for SSO/OIDC/passkey/browser handoff, **Credentials** for passwords, tokens, or app passwords (with optional MFA/OTP), and **None** where deliberately configured; server selection and connection follow the same app flow; no FreshRSS API or auth assumptions.

## Implications for the current UX docs
- Backend connection, sign-in, session expiry, and sign-out are governed by this doc; the [Backend](backend.md) doc handles per-user reader data once a session exists.
- Existing S-01/S-02/S-09, F-01/F-02/F-13, AUTH-01–13, and copy rules stay backend-agnostic. Saved accounts add the saved-accounts view and remove-account confirmation to S-01 and Switch account to S-09; saved-account and offline/session behaviors follow the canonical sections above. Multiple auth options for one deployment require a choice UI design update when such a backend enters scope.
- Account creation, password reset/change, and user administration remain with the backend/administrator for network backends; the FreshRSS ClientAuth bridge maps sign-in to existing/auto-registered FreshRSS users according to FreshRSS access rules, and the local backend creates or selects a local user through its username step (provisional, no password).
- No other technical direction beyond [Backend](backend.md) and Auth is approved; new technical direction is added only when accepted.

## Open questions for auth
Open questions tracked in [decisions](../../../decisions.md):
- **OQ-34:** local user provisioning and username sign-in are provisionally in Version 0 scope for the local backend (new usernames create local users; multiple local users isolated). Password protection, encryption at rest, richer provisioning/first-user setup, and future self-hosted user-selection UX remain open.
