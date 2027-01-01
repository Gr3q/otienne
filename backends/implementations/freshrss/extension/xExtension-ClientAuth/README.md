# FreshRSS ClientAuth extension

MIT-licensed; see [LICENSE](LICENSE).

The `FreshRSS (extension)` service requires both this extension and the separate `xExtension-Otium` extension, which implements the pre-release v1 Otium HTTP backend read contract (paginated subscriptions, view-filtered sparse article summaries, delta sync, conditional reads, and explicit refresh) and validates its bearer tokens through this extension's shared token helper. Otium's article content, state writes, and server-side preferences remain deferred; until they ship, preferences stay device-local while the Connect help keeps the all-server target copy.

Generic OAuth 2.0-style authorization bridge that exposes FreshRSS's configured authentication to trusted native or web clients.

## Install

1. Copy or mount `xExtension-ClientAuth` into FreshRSS's `extensions/xExtension-ClientAuth` directory.
2. Enable FreshRSS API access and enable **ClientAuth** in FreshRSS's system extensions.
3. Register each trusted client and its allowed redirect URIs in `CLIENT_AUTH_CLIENTS` (or `CLIENT_AUTH_CLIENTS_FILE`):

```json
{
  "example-app": {
    "name": "Example App",
    "redirectUris": ["example://auth/callback"]
  }
}
```

The extension requires FreshRSS API access because its token, userinfo, and revocation endpoints use FreshRSS's `ApiMisc` extension API. It bundles `firebase/php-jwt` v6.11.1 (BSD-3-Clause) for OIDC ID-token verification.

## Endpoints

- `GET /api/misc.php?ext=ClientAuth&action=metadata` returns the extension protocol version, FreshRSS auth mode, supported grants, and public OIDC authorization settings when OIDC is configured.
- `GET /i/?c=ClientAuth&a=authorize` is the browser authorization endpoint for FreshRSS web authentication. It requires `response_type=code`, a registered `client_id`, an allowed `redirect_uri`, `state`, and PKCE `code_challenge` with `code_challenge_method=S256`. It shows an approval page naming the client and FreshRSS account before issuing a code; approval is submitted with FreshRSS's CSRF token, and denial redirects with `error=access_denied`.
- `POST /api/misc.php?ext=ClientAuth&action=token` accepts form-encoded OAuth-style token requests. Supported grants:
  - `authorization_code` with `client_id`, `code`, `redirect_uri`, `code_verifier`.
  - `refresh_token` with `client_id`, `refresh_token`; rotates the refresh token and revokes the previous access token.
  - `urn:freshrss:client-auth:oidc` with `client_id`, `code`, `redirect_uri`, `code_verifier`, `nonce` for direct OIDC sign-in when FreshRSS uses HTTP authentication with OIDC configured.
  - `urn:freshrss:client-auth:none` with `client_id` when FreshRSS uses No Authentication, signing in as FreshRSS's configured default user.
- `GET /api/misc.php?ext=ClientAuth&action=userinfo` returns OIDC-style `sub`, `preferred_username`, and `name` for a valid bearer token.
- `POST /api/misc.php?ext=ClientAuth&action=revoke` revokes a bearer token supplied in the `Authorization` header or form-encoded `token` parameter.

Token responses are `access_token`, `token_type` (`Bearer`), `expires_in` (1 hour), and `refresh_token` (30 days). Codes, access tokens, and refresh tokens are stored hashed under `data/extensions-data/ClientAuth`; refresh rotates the pair, tokens are validated against enabled FreshRSS users, and revocation removes the linked access and refresh tokens.

## FreshRSS authentication modes

- **Form authentication:** the authorize endpoint drives FreshRSS's own `/i/` Form login page, preserving the authorize request across login; FreshRSS verifies the reader's credentials and returns a one-time authorization code through the registered redirect URI. No password grant or app-side password collection is exposed.
- **HTTP authentication:** the authorize endpoint drives FreshRSS's `/i/` authentication flow, letting the web server, reverse proxy, or SSO provider complete access control, then shows an approval page naming the client and account before returning a one-time authorization code through the registered redirect URI.
- **OpenID Connect:** when FreshRSS's OIDC environment configuration is present with HTTP authentication, the metadata endpoint exposes the IdP authorization endpoint, client ID, and scopes. The client redirects directly to the IdP with Authorization Code + PKCE and exchanges the code through the OIDC grant. Add the client's redirect URI to the FreshRSS OIDC client in the IdP. The extension reads FreshRSS's `OIDC_ENABLED`, `OIDC_PROVIDER_METADATA_URL`, `OIDC_CLIENT_ID`, `OIDC_CLIENT_SECRET` (or `_FILE`), `OIDC_REMOTE_USER_CLAIM` (default `preferred_username`), and `OIDC_SCOPES` (default `openid`). It exchanges the code server-side using the client secret, verifies the ID token signature, issuer, audience, nonce, and expiry against the provider's JWKS, and maps the claim to an enabled FreshRSS user (auto-registering only when FreshRSS's `http_auth_auto_register` is enabled).
- **No authentication:** the none grant uses the configured FreshRSS default user without input.
