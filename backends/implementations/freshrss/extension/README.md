# FreshRSS extension

FreshRSS extension `xExtension-Otium` provides the authentication bridge for the FreshRSS backend. It is not required for plain FreshRSS in Version 0 through the [GReader backend](../../greader/README.md), which uses the standard GReader API with an API password.

## Install

1. Copy or mount `xExtension-Otium` into FreshRSS's `extensions/xExtension-Otium` directory.
2. Enable API access and the **Otium** system extension in FreshRSS.
3. Connect to the server in Otium using `FreshRSS (extension)`.

The extension requires FreshRSS API access to be enabled because Otium's token exchange and session endpoints use FreshRSS's `ApiMisc` extension API. The extension source lives in [`xExtension-Otium`](xExtension-Otium/README.md); it bundles `firebase/php-jwt` v6.11.1 (BSD-3-Clause) for OIDC ID-token verification.

## Authentication modes

- **Form authentication:** Otium exposes username and password credentials and the extension verifies them with FreshRSS's user configuration and password rules.
- **HTTP authentication:** Otium redirects to FreshRSS's `/i/` authorization endpoint, letting the web server, reverse proxy, or SSO provider complete access control. The extension returns a one-time code through `otium://auth/callback`.
- **OpenID Connect:** When FreshRSS's OIDC environment configuration is present with HTTP authentication, Otium redirects directly to the identity provider using Authorization Code + PKCE. Add `otium://auth/callback` as an allowed redirect URI on the FreshRSS OIDC client. The extension reads FreshRSS's `OIDC_ENABLED`, `OIDC_PROVIDER_METADATA_URL`, `OIDC_CLIENT_ID`, `OIDC_CLIENT_SECRET` (or `_FILE`), `OIDC_REMOTE_USER_CLAIM` (default `preferred_username`), and `OIDC_SCOPES` (default `openid`). It exchanges the code server-side using the client secret, verifies the ID token signature, issuer, audience, nonce, and expiry against the provider's JWKS, and maps the claim to an enabled FreshRSS user (auto-registering only when FreshRSS's `http_auth_auto_register` is enabled).
- **No authentication:** Otium uses the configured FreshRSS default user without input.

Issued Otium session tokens are stored hashed under `data/extensions-data/Otium`, validated against enabled FreshRSS users, and revoked on sign-out or account removal.
