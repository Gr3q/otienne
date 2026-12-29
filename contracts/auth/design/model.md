# Auth model

Semantic model for the [Auth contract](README.md). Terms are language-neutral; no transport, wire format, or storage schema is implied. Normative keywords are **MUST**, **MUST NOT**, **SHOULD**, and **MAY**.

## 1. Terms and records

### Connection target

- **`ConnectionDraft`** — what the reader selected: `backendKind` plus `serverAddress` when the backend is networked. A local backend has no server address. The app owns this selection.
- **`Connection`** — the validated target returned by the provider: `connectionId` (stable, opaque, non-secret identifier bound to backend kind and normalized address/target), display label/address, and a non-empty `authOptions` list in display order. The provider validates and normalizes the target.
- Changing the target creates a new connection identity. A provider MUST NOT reuse a `connectionId` for a different target.

### Auth options

Each `AuthOption` has:

- `optionId` — opaque within the current `Connection`; valid only for the option list returned by that probe.
- `kind` — `redirect`, `credentials`, or `none`.
- `label` — plain-language, provider-supplied option label.
- `help` — optional plain-language help.
- `credentialFields` — required, non-empty, ordered list for `credentials`; absent for `redirect` and `none`.

Each `CredentialField` has:

- `fieldId` — opaque within the option.
- `label` — plain-language provider-supplied label.
- `help` — optional plain-language help.
- `secret` — boolean. Secret fields are masked in UI, cleared on failure/cancel, and never returned, logged, or included in errors. Non-secret fields may be preserved across failed attempts per UI rules.

The provider supplies all options the deployment supports. It MUST NOT collapse multiple options into a guessed default or fabricate fields to match a fixed username/password shape. The app auto-starts when there is one option and shows a choice when there are several (choice UI is designed when such a backend is in scope). For `credentials`, the app shows the provider's fields; for `redirect`, it performs the handoff; for `none`, it establishes the implicit session without input.

### Auth attempts

A `begin` operation creates a short-lived **attempt**, identified by `attemptId`, scoped to one connection and one auth option. The provider keeps all attempt context (including redirect state, CSRF/PKCE state, cookies, and temporary secrets). An attempt produces one of these steps:

- `credentials_required { attemptId, fields }` — submit values for the provider's fields.
- `challenge_required { attemptId, fields, help? }` — submit values for a further step (for example MFA/OTP or an additional verification step).
- `redirect_required { attemptId, handoff }` — the platform layer performs `handoff` and returns its outcome/callback to the provider.
- `completed { session }` — terminal success.
- `failed { error }` — terminal failure.
- `cancelled` — terminal cancellation.

`handoff` is an opaque provider request to the platform layer. The platform only executes it and delivers the result/callback; it validates no backend state and reads no credentials/session material. The provider validates redirect correlation and rejects callbacks for unknown, cancelled, foreign, or expired attempts.

### Session and identity

A **`Session`** is an opaque reference plus the signed-in identity:

- `sessionRef` — opaque, non-secret handle used by the app/core and Backend to refer to provider-held session material (cookies, session ID, API key, tokens, or equivalent). The actual material never crosses the contract boundary to the app UI or Backend adapter.
- `connectionId` — the connection the session belongs to.
- `identity` — `{ userId, displayName?, username?, avatar? }`. `userId` is opaque and stable within the connection; it is the key for per-user isolation. Optional profile fields are supplied only when the backend provides them.

The provider owns session material and its protected persistence. The app/core owns the active connection/session lifecycle, per-user data partitions keyed by `(connectionId, userId)`, and sign-out policy. A `none` backend still has an implicit per-connection user identity so versioned data cannot mix.

### Errors and outcomes

An auth failure carries exactly one closed **`ErrorCategory`**; it MUST NOT carry raw backend text, HTTP bodies, HTML, private content, credentials, or session material.

| Category | Meaning |
| --- | --- |
| `unreachable` | Target address is invalid, the server cannot be reached, or the backend is unavailable. |
| `network_failure` | A transfer failed or was interrupted after the target was known. |
| `invalid_credentials` | Credentials or a challenge answer were rejected. |
| `cancelled` | The reader or external flow cancelled sign-in. |
| `denied` | The identity provider or backend denied authorization. |
| `account_unavailable` | The account is not set up, disabled, or access is not enabled. |
| `unauthorized` | An authenticated identity lacks permission for the requested access (including a disabled API or insufficient credential scope). |
| `mfa_timeout` | An MFA/challenge or redirect-exchange window expired before completion. |
| `auth_options_changed` | Available auth options or a selected option changed or were disabled after probing. |
| `unsupported` | The backend version, auth option, or handoff is not supported by this provider/platform. |
| `session_expired` | An established session is invalid, revoked, or expired; this triggers re-authentication, not a sign-in error screen. |
| `internal` | An unexpected provider failure; no raw detail is exposed. |

`SignOutOutcome` reports the remote result while guaranteeing local session material is cleared:

- `ended` — the remote session is no longer active (confirmed ended, or already ended).
- `not_supported` — the backend has no remote session to end (stateless credentials, API key, no-auth, local).
- `failed { error }` — remote sign-out could not be completed; local session material is still cleared.

## 2. Operations

All operations are asynchronous in spirit; blocking/threading choices are implementation details.

### Connection and options

- **`describeConnection(ConnectionDraft) -> Connection | AuthError`**
  - Validates the target and reports current auth options and metadata.
  - MUST NOT create a session, store credentials, or require authentication (a provider may make an unauthenticated metadata/handshake request).
  - Returns `unreachable` when the target is invalid/unreachable; `unsupported` when the backend cannot be used by this provider.

- **`beginAuth(connectionId, optionId) -> AuthStep`**
  - Starts the chosen option.
  - `none` completes immediately with an implicit session.
  - `credentials` returns `credentials_required`.
  - `redirect` returns `redirect_required`.
  - If the option no longer exists or changed, returns `auth_options_changed`.
  - An attempt is single-flow; the app cancels before starting another.

- **`submitCredentials(attemptId, values) -> AuthStep`**
  - `values` supplies every field id from the current request exactly once.
  - Secret values are passed only into the provider and cleared from temporary state once consumed.
  - Returns `completed`, `challenge_required`, or `failed`.
  - Unknown/expired/cancelled attempt: fail safely without leaking state or creating a session.

- **`submitRedirectResult(attemptId, result) -> AuthStep`**
  - `result` is a platform-delivered callback or a cancellation/handoff failure.
  - The provider validates state/correlation and exchanges the result using its own mechanism.
  - Returns `completed`, `challenge_required`, or `failed`.
  - Late, duplicate, foreign, or post-cancel callbacks MUST be rejected.

- **`cancelAuth(attemptId) -> cancelled`**
  - Idempotent. Clears temporary secrets, redirect state, and any pending listeners/exchanges. No session is created.

### Session lifecycle

- **`restoreSession(connectionId) -> Session | none | AuthError`**
  - Reads provider-held session material locally; MUST NOT perform network I/O or fetch content.
  - Returns a restored session with cached identity so offline launch can show cached content; `none` if nothing is stored or stored material is unusable.
  - A restored session is not proof of online validity.

- **`validateSession(sessionRef) -> Session | AuthError`**
  - Checks validity when online; MAY silently refresh provider-held session material without reader interaction and return the updated `sessionRef`/identity.
  - `session_expired` means the backend rejected the session; the app starts the in-place re-authentication flow and preserves context.
  - `unreachable`/`network_failure` means validation could not complete; it is not an expiry and offline/cached use continues.
  - MUST NOT fetch feeds/articles, change reader state, trigger notifications, or perform autonomous refresh.
  - If re-authentication succeeds as a different `userId`, the app MUST treat it as a new user scope and MUST NOT show the previous user's cached data.

- **Session expiry during use**
  - Any provider or Backend adapter operation that receives an invalid/expired session MUST map it to `session_expired`.
  - The Backend adapter reports it to the app and does not attempt interactive sign-in itself.
  - Silently renewable sessions are renewed by the provider; reader-interactive re-authentication always goes back through this contract.

- **`signOut(sessionRef) -> SignOutOutcome`**
  - Attempts to end the backend session where the provider supports it.
  - Always clears provider-held credentials/session material for that session before returning, even if the remote call fails or the device is offline.
  - Idempotent; after it returns, the `sessionRef` is invalid and cannot be restored.
  - Does not delete reader content/caches/preferences/queued state; the app removes credentials/session and active connection, keeps per-user local data isolated and hidden until the same user signs in again, and clears it only on explicit account removal. Pending unsynced changes stay queued for the same user and are not discarded.
  - Remote failures still return a category so the app can explain the local sign-out succeeded.
  - A `none`/local/stateless backend returns `not_supported`, clears local credential/session material, and leaves per-user data hidden until re-authentication.

## 3. Lifecycle and invariants

1. **Connection → options → attempt → session.**
   - No session exists before successful authentication (or `none`).
   - Every attempt ends in exactly one terminal outcome; cancelled/failed attempts leave no session.
   - The app never stores or echoes secret field values; provider errors never include them.

2. **Restore ≠ validate.**
   - Launch restores locally and shows cached content; validation is a separate online check.
   - Offline launch with a restored session shows the offline indicator and applies the normal expiry flow only when online validation reports expiry.
   - Validation/renewal is infrastructure; it never fetches reader content or changes feed/attention state.

3. **Expiry is recoverable in place.**
   - Expiry preserves the app's current page/article/scroll/form context.
   - Re-authentication uses the backend's current auth option(s); if cancelled/failed, cached content remains visible and synced actions stay read-only, prompting again when needed.
   - Pending queued changes remain governed by the app's offline/sign-out rules; auth never discards or duplicates them.

4. **Sign-out removes credentials/session first and keeps user data hidden.**
   - Provider clears its secrets regardless of remote result.
   - App clears saved credentials/session and active connection, but keeps per-user local data (caches, queues, preferences, reader state) isolated and inaccessible until the same user signs in again; only explicit account removal deletes that data. Pending changes remain queued for the same user.
   - No-auth/local backends have no remote session; their sign-out still clears session material and hides local data until the same user signs in again.

5. **Isolation and privacy.**
   - Every session/credential is scoped by connection; reader data is additionally scoped by `(connectionId, userId)`.
   - Multiple users or servers over time stay isolated; no cross-connection/session resolution.
   - Credentials, tokens, cookies, redirect exchanges, and private content are never logged, tracked, sent to third-party analytics, or shown outside the auth flow.
   - Auth accepts only explicit reader actions and session-validity checks; it never adds unread counts, notifications, automatic refresh, or feed changes.
   - No account creation, password reset, or password change operation exists in this contract; provider metadata may direct the reader to the backend/administrator.

6. **Auth is not the Backend adapter.**
   - The Backend adapter receives the established `sessionRef` or an opaque data-only session capability; it MUST NOT perform sign-in, read credentials, store cookies, invoke auth operations, or know backend auth modes.
   - Where a client library bundles auth and data, a private runtime may own that library instance and expose auth control only to the provider and a data-only capability to the Backend adapter; secrets stay inside the runtime and cannot be read through the capability.
   - Provider-specific identifiers and auth concepts never reach UI or other backends; only provider-supplied generic labels/help and opaque ids cross the contract boundary.

## 4. Variant mappings

### GReader (Version 0)

- **Version 0 credentials:** provider exposes one credentials option with backend-supplied labels/help for username + GReader API password (`ClientLogin`, e.g. plain FreshRSS API access with API password from Profile). GReader API authentication is independent of any server web access-control mode (Form, HTTP/SSO/OIDC, No Authentication), so those modes do not add redirect or none options in Version 0. A GReader-compatible server may supply its own credential labels/help.
- **Expiry/sign-out:** provider maps rejected sessions to `session_expired`; GReader API-password authentication has no remote sign-out endpoint, so sign-out clears local session material and reports `not_supported`.
- **FreshRSS extension (Post-Version 0, unimplemented):** FreshRSS-specific behavior is extension-only. If the extension later adds an endpoint/session path for FreshRSS SSO/redirect, FreshRSS authentication stays inside the FreshRSS provider behind this contract and the extension enforces FreshRSS access rules itself. Migration from GReader/plain FreshRSS is deferred.
- **No implementation prescription:** discovery/probing and session transport remain provider details; the contract does not prescribe transport.

### Fully local backend (future)

- A local deployment supports **multiple local users from the start**; it is not a single-user mode. Every local user has a distinct opaque `userId` and isolated data, preferences, queues, sessions, and credentials.
- Connection has no network address; all auth/session material stays on device.
- The provider exposes the auth option(s) needed to reach each local user under this contract — local user-selection/credential option(s) as that backend's UX is designed under [OQ-34](../../../docs/decisions.md). If `none` is offered, it resolves to one specific implicit/default local user scope, not to a deployment-wide single user.
- `restoreSession` and `validateSession` work offline (returning an active session), with no expiry; sign-out returns `not_supported`, clears local credential/session material for the active user scope, and keeps per-user data hidden for re-authentication. Per-user isolation is mandatory.
- Local user provisioning, first-user setup, and user-switching UX remain open under OQ-34; the contract does not introduce account creation UI.

### Fully self-hosted backend (future)

- Owns accounts and sessions from the start; provider may expose one or more options (credential fields, token-only credentials, redirect/OIDC/passkey handoff, or deliberately configured `none`) and multiple options per deployment.
- Supports silent renewal when the server issues renewable sessions, remote sign-out where supported, and the common error taxonomy. Server wire format/OpenAPI and server-side preference capabilities belong to later Backend/HTTP contracts, not this auth contract.
- No FreshRSS API or auth assumptions appear in the provider, app, or other backends.

### Research compatibility check (informative, no adapters planned)

The surveyed self-hosted servers map onto the contract without adding new behaviors:

| Server | Patterns observed | Contract support |
| --- | --- | --- |
| Miniflux | Local password/Basic, per-app API keys, OAuth2/OIDC, passkeys, proxy header auth, local auth disableable | Credential fields (including token-only), multiple options, redirect handoff, `auth_options_changed`, `unauthorized`, opaque sessions |
| Tiny Tiny RSS | Stateful `session_id` API (`login`/`logout`/`isLoggedIn`), per-user API enable, auth plugins/remote auth, configurable session lifetime | Opaque session, explicit remote sign-out, expiry, unavailable/unauthorized mapping |
| CommaFeed | Local accounts with encrypted cookie sessions, OIDC with provider logout, API keys with endpoint limits | Opaque cookie session, redirect handoff, token-only credentials, `unauthorized` vs `session_expired`, remote sign-out |
| Nextcloud News | HTTP Basic username/app password on every call; auth owned by Nextcloud | Reusable credential session, `not_supported` remote sign-out, `account_unavailable`/`unauthorized` mapping |
| Yarr | Single-user with Basic auth for remote access | `none`/credentials with implicit user scope; confirms single-user servers do not fit Otienne's multi-user variant without a wrapper |
