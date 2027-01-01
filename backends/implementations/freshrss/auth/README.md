# FreshRSS auth provider

Rust implementation of the approved [Auth](../../../../docs/foundations/technical/design/auth.md) doc for the FreshRSS extension backend. It is `otium-freshrss-auth`, without Tauri types, and works with the generic `xExtension-ClientAuth` bridge extension in [`../extension`](../extension/README.md).

## Behavior

- Registers in the bridge as OAuth client `otium` with redirect URI `dev.otium.reader://auth/callback`.
- `describe_connection` probes the ClientAuth bridge metadata endpoint and maps the FreshRSS auth mode to one auth option:
  - Form authentication -> **Redirect** through FreshRSS's `/i/` authorize endpoint and Form login page using the bridge authorization-code grant.
  - HTTP authentication with OIDC configured -> **Redirect** directly to the identity provider (Authorization Code + PKCE, nonce, `dev.otium.reader://auth/callback`; the bridge handles server-side code exchange and ID-token verification through its OIDC grant).
  - HTTP authentication without OIDC -> **Redirect** through FreshRSS's `/i/` authorization flow using the bridge OAuth authorize endpoint (including its approval page) and `authorization_code` grant.
  - No authentication -> **None** (default FreshRSS user through the bridge none grant).
- Token responses provide short-lived opaque bearer access tokens plus rotating refresh tokens; the provider fetches OIDC-style userinfo, refreshes silently when an access token expires, and stores sessions (access + refresh token) through the injected `SecretStore`. Restore reads local session material without network access, validation calls the bridge userinfo endpoint and refreshes when needed, genuine expiry/revocation clears stored access, and sign-out/removal calls the bridge revocation endpoint alongside local cleanup. Offline, network, and temporary-store failures preserve restored access for deferred validation; a failed local save after refresh keeps the rotated pair active in memory and retries persistence on later validation. Repeated sign-in revokes the previous token pair, and sign-out/removal revokes every token pair matched to the account. The provider publishes each active session's base URL and access token through `FreshRssSessionAccess` and clears that access on expiry, sign-out, and removal.
- The service representation is `freshrss-extension` (`FreshRSS (extension)`) with backend kind `freshrss`; the FreshRSS (extension) service requires both the `xExtension-ClientAuth` bridge and the installable `xExtension-Otium` metadata stub (its reader API is not implemented yet); missing extensions map to `missing_service_extension` or `missing_auth_extension` early. Pending redirect attempts are persisted in protected provider storage where available and restored through `restore_redirect_attempt` after an app restart; callbacks whose state does not match the pending attempt leave it intact so the app keeps waiting for the next callback, and pending-redirect secret cleanup is queued in deferred provider cleanup when secure deletion is temporarily unavailable.

## Implementation notes and known limits

External standards and reference implementations are recorded in the [native OAuth/OIDC bridge research](../../../../docs/foundations/technical/research/native-oauth-oidc-bridge.md). This section records provider-specific implementation decisions, known limits, and future work.

- `describe_connection` checks the Otium extension metadata before ClientAuth metadata so missing extensions map to distinct early error categories (`missing_service_extension`, `missing_auth_extension`); disabled FreshRSS API requests map to `unauthorized`.
- Redirect handoffs use PKCE `S256`, high-entropy `state` (and `nonce` for OIDC), exact callback validation, and a 10-minute pending-attempt TTL. Pending attempts are stored through the injected `SecretStore` under a provider-owned pending account; session-only secure storage cannot preserve them across a restart.
- Only the latest pending redirect attempt is persisted; starting a new sign-in replaces the previous attempt rather than locking sign-in or applying a cooldown. A pending attempt expires after 10 minutes. Mismatched callbacks leave the latest attempt intact for the next callback; cancellation, matching errors, or completion clears it and queues pending-secret cleanup when secure deletion is temporarily unavailable. The provider exposes `restore_redirect_attempt` for app-layer recovery; deep-link callback capture and non-secret pending metadata stay in the reader app.
- Access tokens are short-lived and refresh tokens rotate. A rotated pair stays active in memory when persistence fails and retries persistence on later validation. Remote revocation is best effort and is not retried.
- OAuth mechanics (PKCE/state/nonce generation, callback parsing, pending-attempt persistence, token refresh/rotation, and revocation) remain provider-private. Future work should extract a shared helper boundary when a second OAuth-compatible backend is implemented.
- Tests use a wiremock fake FreshRSS and ClientAuth server; live FreshRSS extension flows are covered by the extension integration test, and live external IdP verification remains manual.

Checks: `cargo test -p otium-freshrss-auth`, workspace formatting and Clippy.
