# FreshRSS auth provider

Rust implementation of the approved [Auth](../../../../docs/foundations/technical/design/auth.md) doc for the FreshRSS extension backend. It is `otium-freshrss-auth`, without Tauri types, and works with the generic `xExtension-ClientAuth` bridge extension in [`../extension`](../extension/README.md).

## Behavior

- Registers in the bridge as OAuth client `otium` with redirect URI `dev.otium.reader://auth/callback`.
- `describe_connection` probes the ClientAuth bridge metadata endpoint and maps the FreshRSS auth mode to one auth option:
  - Form authentication -> **Credentials** (username and password, exchanged through the bridge `password` grant using FreshRSS's native password rules).
  - HTTP authentication with OIDC configured -> **Redirect** directly to the identity provider (Authorization Code + PKCE, nonce, `dev.otium.reader://auth/callback`; the bridge handles server-side code exchange and ID-token verification through its OIDC grant).
  - HTTP authentication without OIDC -> **Redirect** through FreshRSS's `/i/` authorization flow using the bridge OAuth authorize endpoint and `authorization_code` grant.
  - No authentication -> **None** (default FreshRSS user through the bridge none grant).
- Token responses provide short-lived opaque bearer access tokens plus rotating refresh tokens; the provider fetches OIDC-style userinfo, refreshes silently when an access token expires, and stores sessions (access + refresh token) through the injected `SecretStore`. Restore reads local session material without network access, validation calls the bridge userinfo endpoint and refreshes when needed, genuine expiry/revocation clears stored access, and sign-out/removal calls the bridge revocation endpoint alongside local cleanup. Offline, network, and temporary-store failures preserve restored access for deferred validation.
- The service representation is `freshrss-extension` (`FreshRSS (extension)`) with backend kind `freshrss`; the FreshRSS (extension) service requires both the `xExtension-ClientAuth` bridge and the planned `xExtension-Otium` extension (`xExtension-Otium` is not implemented yet). Pending redirect attempts are persisted in protected provider storage where available and resumed from a cold-start callback deep link.

Checks: `cargo test -p otium-freshrss-auth`, workspace formatting and Clippy.
