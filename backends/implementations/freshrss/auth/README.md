# FreshRSS auth provider

Rust implementation of the approved [Auth](../../../../docs/foundations/technical/design/auth.md) doc for the FreshRSS extension backend. It is `otium-freshrss-auth`, without Tauri types, and works with the `xExtension-Otium` extension in [`../extension`](../extension/README.md).

## Behavior

- `describe_connection` probes the extension metadata endpoint and maps the FreshRSS auth mode to one auth option:
  - Form authentication -> **Credentials** (username and password, verified by the extension using FreshRSS's native password rules).
  - HTTP authentication with OIDC configured -> **Redirect** directly to the identity provider (Authorization Code + PKCE, nonce, `otium://auth/callback`; extension handles server-side code exchange and ID-token verification).
  - HTTP authentication without OIDC -> **Redirect** through FreshRSS's `/i/` authorization flow, with the extension returning a one-time code.
  - No authentication -> **None** (default FreshRSS user).
- Sessions use extension-issued bearer tokens stored through the injected `SecretStore`; restore reads local session material without network access, validation calls the extension session endpoint, expiry clears stored access, and sign-out/removal revokes the extension session alongside local cleanup. Offline, network, and temporary-store failures preserve restored access for deferred validation.
- The service representation is `freshrss-extension` (`FreshRSS (extension)`) with backend kind `freshrss`.

Checks: `cargo test -p otium-freshrss-auth`, workspace formatting and Clippy.
