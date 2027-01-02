# Auth model

Semantic model for the [Auth contract](README.md). Terms are language-neutral; no transport, wire format, or storage schema is implied. Normative keywords are **MUST**, **MUST NOT**, **SHOULD**, and **MAY**.

## 1. Terms and records

### Connection target

- **`ConnectionDraft`** — what the reader selected: `serviceId` (a backend representation, for example a specific reader product/edition) plus `serverAddress` when the backend is networked. Several service representations MAY map to one backend kind and implementation core with explicit behavior profiles. App/core resolves the service representation to its backend kind and profile and selects that backend's provider; the provider receives the resolved backend target and profile, not the reader-facing service id. A local backend has no server address. The app owns this selection.
- **`Connection`** — the validated target returned to app/core: `connectionId` (stable, opaque, non-secret identifier bound to backend kind and normalized address/target), `serviceId`, `backendKind`, display label/address, and a non-empty `authOptions` list in display order. The selected provider validates and normalizes the backend target using its resolved profile; app/core attaches the resolved service representation and backend kind. The profile carries backend behavior that cannot safely be inferred, such as base paths, auth/token policy, ID/timestamp conventions, endpoint coverage, and limits.
- Changing the target creates a new connection identity. A provider MUST NOT reuse a `connectionId` for a different target. Service representations that share the same actual backend and target MAY share a `connectionId`; the selected `serviceId` is retained as non-secret account metadata.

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
- `help` — optional plain-language help; the selected service representation may tailor presentation help without changing the provider.
- `secret` — boolean. Secret fields are masked in UI and never returned, logged, or included in errors. The app may preserve entered values, including masked secret fields, across a failed attempt so a typo can be corrected; providers clear temporary secret state on failure/cancel.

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

The provider owns session material and its protected persistence. The app/core owns the active connection/session lifecycle, saved-account metadata and selection, per-user data partitions keyed by `(connectionId, userId)`, and sign-out/removal policy. A `none` backend still has an implicit per-connection user identity so versioned data cannot mix.

### Saved accounts

- **`AccountRef`** — `(connectionId, userId)` identifying one saved account/user scope. It is the key for per-user data isolation and provider-held protected credentials/session material.
- **`SavedAccount`** — app/core-owned non-secret record for one `AccountRef`: selected service representation, actual backend kind, display connection metadata, cached identity/profile fields when known, and local bookkeeping. It MUST NOT contain credentials, tokens, cookies, or other secret material.
- **Stored access** — provider-held credentials/session material for an `AccountRef` that can restore that account's session locally without network I/O. A saved account with stored access activates locally (including when offline or validation cannot complete) with cached content; a credential-less saved account has no stored access and requires its sign-in flow.
- A device MAY have multiple saved accounts using the same or different backend kinds/connections; only one account/session is active in app UI at a time. Non-secret account metadata may live in app storage; credentials and session material live only with the provider in protected platform storage where available (OS secure store; session-only fallback for the current run when no secure-store implementation is available, so restart leaves credential-backed saved accounts credential-less). A provider whose backend has no credentials (the local backend) may persist non-secret session material on device so restore/validate work offline without the OS secure store. Secrets never cross to app/UI/logs/analytics or the Backend adapter.
- After successful sign-in, a provider MAY retain protected credentials/session material for that `AccountRef` to support switching and silent re-authentication. A credential-less saved account retains only app metadata and hidden local user data.
- Switching to another saved account restores that account's session locally when stored access exists, and activates the target account without re-entering credentials; online validation/renewal MAY run and silently renew it when available. Offline, or when validation cannot connect, times out, or is otherwise inconclusive, the restored session stays active: the target account activates with its cached content and the offline indicator, and no sign-in flow opens. If stored access is missing, genuinely rejected/expired by the backend, or interactive sign-in/redirect/MFA is required, the app opens target sign-in prefilled with saved connection/identity metadata and keeps target private content hidden until sign-in completes. A successful selection reports whether validation completed or was deferred for offline/inconclusive validation so callers can preserve the offline indicator and retry validation later. Switching hides previous account data and keeps it isolated, including offline; it does not delete any account's credentials/data or affect other accounts.
- Signing out an account clears its provider credentials/session and active connection but leaves a credential-less `SavedAccount` and hidden local data. Removing an account clears provider-held credentials/session (even when inactive) and deletes that account's app metadata, local data, and connection; other saved accounts are unaffected. When a supported protected platform store cannot be opened/probed or a configured store is temporarily unreachable, local sign-out/removal still completes; a non-secret pending cleanup record retries clearing provider/OS-store secrets on later launches, app resume/window focus or auth-state refresh, and when storage becomes available, and is removed once persistent cleanup succeeds. In session-only mode (the platform has no secure-store implementation), sign-out/removal clear current-session secrets and complete without queuing OS-store cleanup, and existing pending cleanup entries resolve. Signing in through a working persistent store replaces stale stored secrets and resolves the pending cleanup; signing in through fallback keeps it queued until persistent cleanup succeeds. A supported store that becomes available during the run is retried on saved-access reads and new sign-in writes, switching the fallback to persistent operation without clearing current-session secrets. Removal also scrubs or removes local migration snapshots containing the removed account's metadata.
- Device unlock/biometric gating is not part of Version 0; if added later it is a local app gate over provider-held credentials and never a backend auth option.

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
| `missing_service_extension` | The service-specific server extension required by this service representation is not installed or enabled. |
| `missing_auth_extension` | The authentication extension required for sign-in is not installed or enabled on the server. |
| `session_expired` | An established session is invalid, revoked, or expired; this triggers re-authentication, not a sign-in error screen. |
| `internal` | An unexpected provider failure; no raw detail is exposed. |

Validation that cannot complete because of network failure, timeout, or an inconclusive result maps to `unreachable`/`network_failure` (or equivalent non-expiry failure) and is treated as offline cached use. `session_expired` is reserved for genuine backend rejection/expiry.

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
  - Returns `completed`, `challenge_required`, `failed`, or `redirect_required` for the same attempt when a late, duplicate, or foreign callback is rejected without consuming the active attempt; the app keeps waiting for the valid callback, and timeout/cancellation ends the attempt.
  - Late, duplicate, foreign, or post-cancel callbacks MUST be rejected without creating or changing a session or consuming a still-active attempt.

- **`cancelAuth(attemptId) -> cancelled`**
  - Idempotent. Clears temporary secrets, redirect state, and any pending listeners/exchanges. No session is created.

### Session lifecycle

- **`restoreSession(accountRef) -> Session | none | AuthError`**
  - Reads provider-held stored access/session material for a saved account locally; MUST NOT perform network I/O or fetch content.
  - Returns a restored session with cached identity so offline launch and saved-account switching can activate the account and show cached content; `none` if no stored access exists or stored material is missing/corrupt/credential-less.
  - A failure to open/probe a supported platform store or a temporary failure of a configured platform store is an error, not `none`: app/core preserves the account's stored access, provider-held secrets, and pending cleanup instead of clearing them or marking sign-in required, so a later launch or selection with the store available can restore it; the temporary fallback reports unavailable rather than `none` when no current-session secret exists while still serving current-session secrets, and retries opening/probing the supported store on saved-access reads and new sign-in writes so it switches to persistent storage once available during the same run without clearing current-session secrets. In session-only mode (the platform has no secure-store implementation), missing session material returns `none` rather than an unavailable error, so restart yields a credential-less saved account requiring sign-in for credential-backed providers; providers with their own on-device non-secret session material restore normally. Missing or corrupt/unreadable stored material returns `none` or a corrupt-access error; damaged saved credentials are treated as missing credential-less access; app/core clears stored access/provider secrets and requires sign-in.
  - A restored session is not proof of online validity; validation is separate. Offline or non-expiry validation failure never turns a restored session into a sign-in/expiry prompt. A credential-less saved account returns `none` and the app runs its sign-in flow with saved connection metadata prefilled.

- **`validateSession(sessionRef) -> Session | AuthError`**
  - Checks validity when online; MAY silently refresh/renew provider-held session material, including using saved credentials the provider holds for that `AccountRef` where allowed, without reader interaction and return the updated `sessionRef`/identity.
  - If saved credentials can silently re-establish a genuinely rejected/expired session, it returns an active session instead of prompting. If silent recovery lacks saved access, is genuinely rejected/expired, or requires interactive sign-in/redirect/MFA, it returns `session_expired`/the appropriate auth error so the app starts the in-place re-authentication flow and preserves context.
  - `unreachable`/`network_failure`, timeout, or an inconclusive result means validation could not complete; it is not expiry and not a sign-in trigger. The app treats it as offline: the restored/active session remains active locally, cached content stays visible with the offline indicator, and no sign-in flow opens; validation may retry later. If online validation later genuinely reports rejection/expiry, the normal expiry flow applies.
  - MUST NOT fetch feeds/articles, change reader state, trigger notifications, or perform autonomous refresh.
  - If re-authentication succeeds as a different `userId`, the app MUST treat it as a new `(connectionId, userId)` scope/account and MUST NOT show the previous user's cached data.

- **Session expiry during use**
  - Any provider or Backend adapter operation that receives a genuinely invalid/expired session MUST map it to `session_expired`.
  - The Backend adapter reports it to the app and does not attempt interactive sign-in itself.
  - The app asks the provider to validate/silently renew with saved credentials where available before prompting; a reader-interactive re-authentication always goes back through this contract and preserves context. Network-related, timeout, or inconclusive validation/silent-renewal failures are treated as offline, keeping cached content available with the offline indicator and no prompt.

- **`signOut(sessionRef) -> SignOutOutcome`**
  - Attempts to end the backend session where the provider supports it.
  - Always clears provider-held credentials/session material for that account before returning, even if the remote call fails or the device is offline. If a supported protected platform store cannot be opened/probed or a configured store is temporarily unreachable, local sign-out still completes and pending cleanup retries clearing provider/OS-store secrets on later launches, app resume/window focus or auth-state refresh, and when storage becomes available; in session-only mode there is no platform store to clear, so sign-out completes without pending cleanup.
  - Idempotent; after it returns, the `sessionRef` is invalid and cannot be restored. Other saved accounts are unaffected.
  - Does not delete reader content/caches/preferences/queued state; the app collects an active session's `AccountRef`, removes credentials/session and active connection, keeps the credential-less `SavedAccount` and per-user local data isolated and hidden until the same user signs in again, and clears local data only on explicit account removal. Pending unsynced changes stay queued for the same user and are not discarded.
  - Remote failures still return a category so the app can explain the local sign-out succeeded.
  - A `none`/local/stateless backend returns `not_supported`, clears local credential/session material, and leaves the credential-less saved account and per-user data hidden until re-authentication.

- **`forgetAccount(accountRef) -> SignOutOutcome`**
  - Removes provider-held credentials/session material for a saved account even when it is inactive or credential-less. If a supported protected platform store cannot be opened/probed or a configured store is temporarily unreachable, removal still deletes the app account/local data and records a non-secret pending cleanup entry retried on later launches, app resume/window focus or auth-state refresh, and when storage becomes available; the entry is removed once persistent cleanup succeeds. In session-only mode removal completes without queuing impossible OS-store cleanup and resolves existing pending cleanup entries. Removal also scrubs or removes local migration snapshots containing the account's metadata.
  - Attempts to end any remote session where supported; always clears local provider material regardless of remote result. Idempotent.
  - Does not delete app-owned account metadata/local reader data itself; the app deletes the `SavedAccount`, local data, queues, preferences, and connection for that `AccountRef` after/with this call. Other accounts/scopes are unaffected.

## 3. Lifecycle and invariants

1. **Connection → options → attempt → session.**
   - No session exists before successful authentication (or `none`).
   - Every attempt ends in exactly one terminal outcome; cancelled/failed attempts leave no session.
   - The app never stores or echoes secret field values; provider errors never include them.

2. **Restore ≠ validate.**
   - Launch and saved-account switching restore a saved account's session locally where stored access exists and activate it with cached content; credential-less accounts go to their sign-in flow; validation is a separate online check. A supported platform store that fails to open/probe and temporary failures of a configured local platform store preserve stored access/secrets and pending cleanup and do not mark sign-in required; missing or corrupt/unreadable stored secret material requires sign-in and clears provider access. With no secure-store implementation available (session-only mode), restart has no persistent secrets for credential-backed providers and their saved accounts become credential-less sign-in-needed without data loss; providers with their own on-device non-secret session material (local backend) restore normally. Pending cleanup records for sign-out/removal are retried on later launches, app resume/window focus or auth-state refresh, and when a configured store becomes available, and resolve in session-only mode.
   - Offline launch, offline switching, and launch/switch validation that cannot connect, times out, or is inconclusive all show the offline indicator and cached content without opening sign-in; the normal expiry flow applies only when online validation genuinely reports rejection/expiry.
   - Missing stored access, genuine backend rejection/expiry, or required interactive sign-in/redirect/MFA opens the sign-in flow; validation/renewal is infrastructure and never fetches reader content or changes feed/attention state.

3. **Expiry is recoverable in place; silent re-auth first.**
   - Genuine expiry preserves the app's current page/article/scroll/form context.
   - If the provider holds saved credentials, the provider silently re-establishes/renews where possible; the reader is prompted only when saved access is missing, genuinely rejected/expired, or interactive sign-in/redirect/MFA is required. Network-related, timeout, or inconclusive validation/silent-renewal failures are treated as offline, keeping cached content with the offline indicator and no prompt.
   - Re-authentication uses the backend's current auth option(s); if cancelled/failed, cached content remains visible and synced actions stay read-only, prompting again when needed.
   - Pending queued changes remain governed by the app's offline/sign-out rules; auth never discards or duplicates them.

4. **Sign-out removes credentials/session first and keeps user data hidden.**
   - Provider clears its credentials/session regardless of remote result.
   - App clears saved credentials/session and active connection, but keeps the credential-less `SavedAccount` and per-user local data (caches, queues, preferences, reader state) isolated and inaccessible until the same user signs in again; only explicit account removal deletes that data. Pending changes remain queued for the same user. Other saved accounts are unaffected.
   - No-auth/local backends have no remote session; their sign-out still clears session material and hides local data until the same user signs in again.

5. **Saved accounts and switching.**
   - Multiple saved accounts may share or differ in backend connection; each is identified by `AccountRef = (connectionId, userId)` and isolated; one account/session is active in app UI at a time.
   - Switching hides the previous account's data and does not delete credentials/data; target with stored access restores its session locally and activates (validation/renewal online when available; offline, network failure, timeout, or inconclusive validation keeps the restored session active with cached content and the offline indicator, no sign-in flow); target without stored access, genuinely rejected/expired access, or interactive sign-in required opens sign-in prefilled with saved connection/identity; no private content before target session is restored or sign-in completes; previous account data remains hidden/isolated, including offline switching.
   - Signing in as a different user creates a new `(connectionId, userId)` scope; old account data stays isolated.
   - Account removal clears provider credentials/session for that `AccountRef` (including inactive/credential-less), app metadata/local data/queues/preferences/connection for only that account, with pending-change warning/confirmation; other accounts unaffected.
   - Saved-account metadata is non-secret; provider-held credentials use protected platform storage where available (session-only fallback) and never appear in app DB/UI/logs/wire/analytics/other backends. Device unlock/biometric gating is deferred until after Version 0 and is not a backend auth option.

6. **Isolation and privacy.**
   - Every session/credential/account is scoped by `(connectionId, userId)`; reader data is likewise scoped.
   - Multiple users, accounts, or servers over time stay isolated; no cross-connection/session/account resolution without explicit authentication.
   - Credentials, tokens, cookies, redirect exchanges, and private content are never logged, tracked, sent to third-party analytics, or shown outside the auth flow.
   - Auth accepts only explicit reader actions and session-validity checks; it never adds unread counts, notifications, automatic refresh of a saved feed, or feed changes. Feed's separate initial snapshot pull when no local snapshot exists is not an auth action.
   - No account creation, password reset, or password change operation exists in this contract; provider metadata may direct the reader to the backend/administrator.

7. **Auth is not the Backend adapter.**
   - The Backend adapter receives the established `sessionRef` or an opaque data-only session capability; it MUST NOT perform sign-in, read credentials, store cookies, invoke auth operations, or know backend auth modes.
   - Where a client library bundles auth and data, a private runtime may own that library instance and expose auth control only to the provider and a data-only capability to the Backend adapter; secrets stay inside the runtime and cannot be read through the capability.
   - Provider-specific identifiers and auth concepts never reach UI or other backends; only provider-supplied generic labels/help and opaque ids cross the contract boundary.

## 4. Variant mappings

### GReader (Version 0)

- **Version 0 service representation:** app/core maps one service representation, FreshRSS over GReader (`freshrss-greader`), to the GReader backend (`greader`) with the FreshRSS behavior profile and presents it as `FreshRSS (GReader)`. The provider receives the resolved profile and backend target, not the reader-facing service id; app/core rejects unknown service ids before invoking it. Additional GReader-compatible representations are added only after their profile behavior is implemented and tested; each keeps a shared GReader transport core where behavior matches and the same account/connection scope identity.
- **Version 0 credentials:** the GReader provider exposes one credentials option with generic GReader labels/help for username + GReader API password (`ClientLogin`). GReader API authentication is independent of any server web access-control mode (Form, HTTP/SSO/OIDC, No Authentication), so those modes do not add redirect or none options in Version 0. The selected service representation may tailor field help for its product (for example FreshRSS profile API-access instructions) without changing backend profile logic.
- **Expiry/saved accounts/sign-out:** provider maps genuinely rejected sessions to `session_expired`; where it holds saved API credentials it may silently re-authenticate and otherwise asks the reader. Saved accounts store provider-protected credentials/session material (session-only where no secure store exists) for switching/restoration; stored access restores a saved GReader account locally offline for launch and switching with cached content and the offline indicator, while validation that cannot connect, times out, or is inconclusive is treated as offline rather than expiry or sign-in. GReader API-password authentication has no remote sign-out endpoint, so sign-out clears local credentials/session material, leaves a credential-less saved account with local data hidden, and reports `not_supported`; `forgetAccount` clears vault material for active or inactive saved accounts.
- **FreshRSS extension (Version 0 auth):** app/core maps service representation `freshrss-extension` (`FreshRSS (extension)`) to backend kind `freshrss` with the FreshRSS extension provider. The service requires both the generic FreshRSS ClientAuth bridge extension and the CalmColumn FreshRSS extension, currently implementing a pre-release v1 read-only HTTP API (paginated sources, view-filtered sparse summaries, bounded delta sync, conditional reads, and refresh; full server-side state/preferences deferred). The provider requires a server address and both extensions installed/enabled, reports missing required extensions early (`missing_service_extension` for the CalmColumn extension and `missing_auth_extension` for the ClientAuth sign-in extension), registers client `calmcolumn` with redirect URI `dev.calmcolumn.reader://auth/callback`, and reports the server's configured auth option: Form authentication and HTTP authentication as **Redirect** through FreshRSS's web authentication flow via the bridge authorize endpoint and authorization-code grant (Form uses FreshRSS's own Form login page and the authorize endpoint shows an approval page naming the client and account; no password grant), HTTP authentication with OIDC configured as **Redirect** directly to the identity provider using Authorization Code + PKCE with redirect URI `dev.calmcolumn.reader://auth/callback` (the bridge exchanges the code server-side through its OIDC grant and validates the ID token and nonce), and no authentication as **None** (default FreshRSS user through the bridge none grant). The bridge enforces FreshRSS access rules, registered clients and allowed redirect URIs, maps identities to enabled FreshRSS users (auto-registration only when configured), and issues short-lived opaque bearer access tokens with rotating refresh tokens validated through userinfo, silently refreshed on expiry, and revoked on sign-out/removal; pending redirect handoffs resume from the callback deep link after an app restart when protected storage preserved the temporary attempt; restore/validation/sign-out follow the common rules. FreshRSS-specific auth details stay inside the provider/bridge; full server-side state/preferences, article content, and migration from GReader/plain FreshRSS remain deferred.
- **No implementation prescription:** discovery/probing and session transport remain provider details; the contract does not prescribe transport.

### Fully local backend (Version 0)

- A local deployment supports **multiple local users from the start**; it is not a single-user mode. Every local user has a distinct opaque `userId` and isolated data, preferences, queues, sessions, and credentials.
- Connection has no network address (`local` service representation, displayed `On this device`); all auth/session material stays on device. The provider exposes one **Credentials** option with a single non-secret `username` field (provisional, no password): an existing username signs in to that local user; a new username creates a local user on the device; blank/control-only usernames are rejected.
- If another local auth option or `none` is offered later, it follows this contract and resolves `none` to one specific implicit/default local user scope, not a deployment-wide single user; local user selection/provisioning and password/encryption remain extensible under [OQ-34](../../../docs/decisions.md).
- `restoreSession` and `validateSession` work offline using non-secret provider-owned on-device session records (returning an active session), with no expiry; sign-out returns `not_supported`, clears local session material for the active account, and keeps the credential-less saved account and per-user data hidden until the same username signs in again. Removing a local account/scope clears its provider session material and app-owned local data. Saved-account switching and multiple local users are supported offline; per-user isolation is mandatory.

### Fully self-hosted backend (future)

- Owns accounts and sessions from the start; provider may expose one or more options (credential fields, token-only credentials, redirect/OIDC/passkey handoff, or deliberately configured `none`) and multiple options per deployment.
- Supports saved accounts with provider-protected credentials and silent renewal/re-authentication using saved material where the server permits, remote sign-out where supported, and the common error taxonomy. Server wire format/OpenAPI and server-side preference capabilities belong to later Backend/HTTP contracts, not this auth contract.
- No FreshRSS API or auth assumptions appear in the provider, app, or other backends.

### Research compatibility check (informative, no adapters planned)

The surveyed self-hosted servers map onto the contract without adding new behaviors:

| Server | Patterns observed | Contract support |
| --- | --- | --- |
| Miniflux | Local password/Basic, per-app API keys, OAuth2/OIDC, passkeys, proxy header auth, local auth disableable | Credential fields (including token-only), multiple options, redirect handoff, `auth_options_changed`, `unauthorized`, opaque sessions |
| Tiny Tiny RSS | Stateful `session_id` API (`login`/`logout`/`isLoggedIn`), per-user API enable, auth plugins/remote auth, configurable session lifetime | Opaque session, explicit remote sign-out, expiry, unavailable/unauthorized mapping |
| CommaFeed | Local accounts with encrypted cookie sessions, OIDC with provider logout, API keys with endpoint limits | Opaque cookie session, redirect handoff, token-only credentials, `unauthorized` vs `session_expired`, remote sign-out |
| Nextcloud News | HTTP Basic username/app password on every call; auth owned by Nextcloud | Reusable credential session, `not_supported` remote sign-out, `account_unavailable`/`unauthorized` mapping |
| Yarr | Single-user with Basic auth for remote access | `none`/credentials with implicit user scope; confirms single-user servers do not fit CalmColumn's multi-user variant without a wrapper |
