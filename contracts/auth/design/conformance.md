# Auth conformance

Conformance cases for the [Auth contract](README.md) and [model](model.md). Cases are language- and stack-neutral. A provider implements the model for one backend; the app/core scenario exercises orchestration across the provider. Details of how tests run belong to implementation docs and do not change these expected outcomes.

## Common cases

| ID | Scenario | Required outcome |
| --- | --- | --- |
| AC-01 | One auth option is available. | App starts it directly: `none` establishes a session immediately; `credentials` shows provider fields; `redirect` starts the handoff. No extra option-choice step is added. |
| AC-02 | One deployment exposes multiple options. | Provider returns all options in display order with labels/help; none are silently dropped or merged. The app can present each option; choosing one begins only that option. |
| AC-03 | Target is invalid, unreachable, or not a supported backend. | `describeConnection` returns `unreachable`/`unsupported`; no session, credentials, private content, or raw server error is produced. |
| AC-04 | An option changes, is disabled, or a backend configuration changes after probing. | Starting/submitting returns `auth_options_changed` (or a clear unsupported/unavailable category); no partial session exists; app can re-probe and retry. |
| AC-05 | Provider supplies backend-specific credential labels/help. | App renders fields generically from the provider's ordered fields; secrets are masked; no fixed username/password assumption exists in the app or other backends. |
| AC-06 | Credentials with multiple fields (for example username + password/API password/app password). | `beginAuth` returns the provider's fields; submitting valid values completes with a `Session` and identity; secret values are not returned. |
| AC-07 | Token-only credential (one secret field, no username). | Same flow succeeds; app does not require or fabricate a missing username field; secret is not returned or echoed. |
| AC-08 | Invalid credentials are submitted. | Result is `invalid_credentials`; no session; no raw backend message or secret echo. App preserves non-secret values, clears secret values, and allows retry; a subsequent valid attempt succeeds. |
| AC-09 | Credential input is incomplete/unknown, or the attempt is cancelled. | Provider rejects/ignores invalid input safely, clears temporary secrets and attempt state, and creates no session. `cancelAuth` is idempotent. |
| AC-10 | Provider returns a continuation `challenge_required` (for example MFA/OTP). | App submits the requested fields; success completes; expiry/timeout yields `mfa_timeout` and no session; retry/start behaves predictably. |
| AC-11 | `none` option is selected. | Session establishes without credentials or handoff; the implicit `userId` is stable for that specific user scope and connection (`none` never implies the backend is single-user); restore and validation work without network; sign-out is `not_supported` and clears local material for that scope. |
| AC-12 | Redirect handoff completes. | Provider returns `redirect_required`; platform performs the generic handoff and returns the callback; provider validates state/exchange and completes with a session. Session material stays provider-held. |
| AC-13 | Reader cancels redirect or identity provider denies it. | Result is `cancelled` or `denied`; no session; no private content leaked; retry is possible. |
| AC-14 | Redirect/challenge times out, or a late/duplicate/foreign callback arrives. | Provider times out with `mfa_timeout` and rejects late/foreign callbacks without creating or changing a session; cancelled attempts stay cancelled. |
| AC-15 | Offline launch with a previously stored session. | `restoreSession` returns the session with cached identity without network I/O; app can show cached content with the offline indicator. No feed fetch occurs. |
| AC-16 | Online validation succeeds (including silent renewal). | `validateSession` returns active with a valid session reference, optionally refreshed; app continues without prompting. No content fetch or unread/notification change occurs. |
| AC-17 | Online validation reports an invalid/revoked/expired session. | Result maps to `session_expired`/expired; app preserves current context and starts in-place re-authentication; cached content stays available read-only for synced actions. No raw error. |
| AC-18 | Validation cannot complete because the network/server is unreachable. | Result is `unreachable`/`network_failure`, not expiry; cached/offline use continues and retry is possible. |
| AC-19 | Expiry occurs during a Backend adapter operation. | Backend adapter surfaces `session_expired`; it does not run interactive login or store auth details; app preserves context, re-authenticates through the provider, and retries/reports the action clearly. |
| AC-20 | Re-authentication completes as a different user. | Provider returns the new identity; app treats it as a new `(connectionId, userId)` scope and never shows the previous user's cached data/settings/queue. |
| AC-21 | Re-authentication is cancelled or fails. | Cached content stays visible read-only for synced actions; no session is created from the failed attempt; the reader can retry or choose Not now; context is preserved. |
| AC-22 | Sign-out with a backend that supports ending sessions. | Provider attempts remote end, clears local credentials/session material, and returns `ended`; session reference is invalid afterward. App removes saved credentials/session and active connection, keeps per-user local data isolated/hidden for re-authentication, and does not discard queued changes. |
| AC-23 | Sign-out for no-auth, local, or stateless-credential backend. | Provider returns `not_supported` and clears local session material; app clears saved credentials/session and active connection while keeping per-user local data hidden for re-authentication; no false remote-end claim. |
| AC-24 | Sign-out while offline or remote sign-out fails. | Provider still clears local credentials/session material and returns a failure category; session reference is invalid; app still clears saved credentials/session and active connection, keeps per-user local data hidden, and explains. |
| AC-25 | Sign-out is repeated or the stored session is already absent. | Operation is idempotent/safe; no error exposes internals; no other connection/user scope is affected. |
| AC-26 | Multiple users on one server and one user across servers exist over time. | Sessions, credentials, identity, and app data partitions are isolated by connection and user; cross-scope handles are rejected; the next user cannot see prior content/state. |
| AC-27 | Secrets are handled across UI, errors, logs, and storage boundaries. | No password, token, cookie, API key, redirect exchange secret, or session material appears in errors, labels/help, app-visible session data, logs, analytics, or other backends; secrets are cleared on failure/cancel. |
| AC-28 | Auth flow runs during launch, validation, re-auth, and sign-out. | No feeds/articles are fetched, no reader state changes, no notifications/unread counts appear, no automatic refresh or engagement tracking occurs; only the selected backend/required identity provider is contacted. |
| AC-29 | Backend returns raw error text/HTML/private content during auth. | Provider maps it to a closed `ErrorCategory`; raw text/content never reaches the app UI or logs as an error message. |
| AC-30 | Reader needs account creation, password reset, or password change. | No operation exists in the contract; provider labels/help point to the backend/administrator and the app offers no such flow. |

## Variant coverage

Every variant must pass the common cases applicable to its capabilities. Variant cases name the backend-specific mapping evidence required from the provider and app/core.

| Variant | Required coverage | Variant-specific expectations |
| --- | --- | --- |
| **GReader** (Version 0) | AC-01–AC-10, AC-15–AC-30 applicable | **GR-01** GReader API-password credentials across server web access-control modes: provider-supplied labels/help, success, invalid credentials, expiry, local-only sign-out; server web mode never adds redirect or none options. Plain FreshRSS works through its standard GReader API. |
| **FreshRSS extension** (Post-Version 0; unimplemented) | AC-01–AC-30 applicable when implemented | FreshRSS accounts; SSO/redirect sign-in through the same Auth behavior; server-side preferences; migration from GReader/plain FreshRSS deferred; enforces FreshRSS access rules for extension endpoints. No Version 0 implementation. |
| **Fully local** (future) | AC-01–AC-11, AC-15–AC-18, AC-20–AC-23, AC-25–AC-30 as applicable | **LOC-01** Multiple local users are supported from the start: each has a distinct opaque `userId`, selectable/credential auth options (with `none` only for a specific implicit/default user if offered), and isolated data, preferences, queues, sessions, and credentials; switching users never exposes the previous user's data. No network address; restore/validate always work offline; no expiry; sign-out is local-only for the active scope. Account/first-user provisioning and switching UX remain open under OQ-34, not hidden auth operations. |
| **Fully self-hosted** (future) | AC-01–AC-30 | Own accounts/sessions from start; multiple options may include token-only credentials, redirect/OIDC/passkey handoff, and deliberately configured `none`; silent renewal and remote sign-out where supported; no FreshRSS concepts; Otienne HTTP wire details remain outside this contract. |

## Research pattern checks

These checks ensure the contract remains flexible enough for future providers without adding adapters now (observed patterns are recorded in [research](../../../docs/research.md#other-self-hosted-rss-backends-and-auth-patterns)):

- **Token-only/API-key credentials** are accepted as a `credentials` option with one secret field. Covered by AC-07; no fixed username field is required.
- **Cookie/session-state providers** keep cookies and session IDs inside the provider; the app and Backend adapter only see `sessionRef`. Covered by AC-12, AC-15–AC-19, AC-22.
- **Explicit logout/stateful sessions** map to remote `ended`, expiry mapping, and per-user API disable to `unauthorized`/`account_unavailable`. Covered by AC-17–AC-19, AC-22, AC-29.
- **Stateless Basic/app-password providers** return `not_supported` on sign-out, still clear local credential/session material, and leave local reader data hidden for re-authentication. Covered by AC-23, AC-24.
- **Providers with multiple or disableable login methods** expose option lists and `auth_options_changed`; no app code assumes OIDC or password-only. Covered by AC-01–AC-04.
- **Single-user/no-auth servers** map to implicit/none or credential options, but do not waive Otienne's per-user isolation requirement; Otienne's own local backend still supports multiple local users. Covered by AC-11, AC-26, LOC-01.
