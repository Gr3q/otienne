# FreshRSS extensions

Two FreshRSS extensions belong to the FreshRSS backend:

- [`xExtension-ClientAuth`](xExtension-ClientAuth/README.md) — generic OAuth 2.0-style client authentication bridge. It exposes FreshRSS's configured Form, HTTP/SSO, OIDC, and no-auth modes to trusted clients with registered redirect URIs, PKCE, short-lived opaque access tokens with rotating refresh tokens, userinfo, and revocation. Form and HTTP authentication use FreshRSS's browser login flow; OIDC runs directly against the configured identity provider. Otium authenticates with the `otium` client ID and `dev.otium.reader://auth/callback` redirect URI.
- [`xExtension-Otium`](xExtension-Otium/README.md) — installable Otium FreshRSS extension placeholder that will implement the full Otium HTTP backend contract for FreshRSS: feeds and articles, reader data/state, server-side preferences, and sync. It relies on ClientAuth for authentication; the reader API is not implemented yet, but its metadata endpoint lets the app check that the extension is installed and enabled.

Both extensions are MIT-licensed and each carries its own `LICENSE` file so copied or mounted extension directories include it. The ClientAuth extension bundles `firebase/php-jwt` v6.11.1 under BSD-3-Clause (licence retained in `vendor/`).

Plain FreshRSS in Version 0 also works without either extension through the standard GReader API in the [GReader backend](../../greader/README.md).

## Which extensions to install

The `FreshRSS (extension)` service requires **both** FreshRSS extensions:

- [`xExtension-ClientAuth`](xExtension-ClientAuth/README.md) — implemented; provides FreshRSS Form/HTTP/OIDC/no-auth authentication, session validation, refresh, and revocation.
- [`xExtension-Otium`](xExtension-Otium/README.md) — installable placeholder, reader API not implemented yet; will implement the full Otium HTTP backend contract (reader data, server-side state, and preferences) and relies on ClientAuth for authentication/access rules. Its current metadata endpoint lets the app detect a missing extension early.

**Storage note:** until the `xExtension-Otium` reader API ships, FreshRSS (extension) keeps per-user preferences on the device even though the Connect screen shows the all-server data-location help for the completed backend. The help copy stays as the target behavior.

## Install

1. Copy or mount both `xExtension-ClientAuth` and `xExtension-Otium` into FreshRSS's `extensions/` directory.
2. Enable FreshRSS API access and enable both **ClientAuth** and **Otium** in FreshRSS's system extensions.
3. Configure `CLIENT_AUTH_CLIENTS` with the clients and redirect URIs allowed to authenticate through the bridge:

```json
{
  "otium": {
    "name": "Otium",
    "redirectUris": ["dev.otium.reader://auth/callback"]
  }
}
```

When FreshRSS uses OIDC through `mod_auth_openidc`, also add the client redirect URI (`dev.otium.reader://auth/callback` for Otium) as an allowed redirect URI on the existing FreshRSS OIDC client in the identity provider. The extension reuses FreshRSS's `OIDC_*` settings and exchanges codes server-side; the client secret never reaches the client. OIDC provider metadata and endpoint URLs must use HTTPS; plain HTTP is accepted only for loopback hosts (`localhost`, `127.0.0.0/8`, `::1`) for local testing.

## Implementation notes and known limits

External standards and reference implementations are recorded in the [native OAuth/OIDC bridge research](../../../../docs/foundations/technical/research/native-oauth-oidc-bridge.md). This section compares the current extension to them and records future work.

### Current implementation
- `xExtension-ClientAuth` is an extension-owned controller (`/i/?c=ClientAuth&a=authorize`) plus `ApiMisc` endpoints (`metadata`, `token`, `userinfo`, `revoke`).
- Clients and exact redirect allowlists are configured statically through `CLIENT_AUTH_CLIENTS` / `CLIENT_AUTH_CLIENTS_FILE`. The authorize endpoint requires `response_type=code`, a registered client, an allowed redirect URI, `state`, and `code_challenge` with `code_challenge_method=S256`.
- Form and HTTP authentication use FreshRSS's browser login/SSO flow and an approval page naming the client and FreshRSS user; the page uses an extension view extending `FreshRSS_View`, approval is submitted with FreshRSS's CSRF token, and denial returns `error=access_denied`. Redirects and plain errors exit without rendering the FreshRSS layout. OIDC runs directly against the configured identity provider and exchanges the code server-side with the FreshRSS client secret kept on the server; the extension validates the ID-token signature against the provider JWKS plus `iss`, `aud`/`azp`, `nonce`, `sub`, and expiry. No authentication issues a token for FreshRSS's configured default user through the `none` grant. No password grant is exposed.
- Authorization codes and opaque access/refresh tokens are random values stored hashed under `data/extensions-data/ClientAuth` with `0600` files and `0700` directory permissions. Codes are single-use and expire after 120 seconds; access tokens last 1 hour and rotating refresh tokens last 30 days. Refresh rotation invalidates the previous pair; revocation removes the linked access and refresh tokens. Token issuance, refresh, and userinfo check that the FreshRSS user exists and is enabled.
- PHP tests cover client/redirect validation, token/code storage and rotation, approval/CSRF/denial/approval flows, and OIDC exchange/ID-token nonce validation. PHP lint and tests run in the PHP CI job.

### Known limits and future work
- **Redirect URI validation:** `validRedirectUri` currently accepts exact registered URIs, including non-loopback `http://` redirects and custom schemes without a dot. Future work should require HTTPS for non-loopback HTTP redirects (allowing loopback for local testing), enforce reverse-DNS/dot schemes or claimed HTTPS links, document the admin trust model, and consider per-client scopes/grants.
- **Public client identity:** the static public client ID plus shared custom scheme relies on OS scheme exclusivity and the approval page. Future work could add claimed HTTPS/App Links, stronger client identity, or per-client policy.
- **OIDC discovery and configuration:** OIDC metadata/endpoints require HTTPS except loopback hosts for local testing; discovery and JWKS are fetched per flow without caching; `code_challenge_methods_supported` is not checked for `S256`; and `publicOidc()` returns `null` when discovery fails, so the server looks as if OIDC is not configured. Future work should cache/refresh discovery and JWKS, distinguish unconfigured from unreachable OIDC, check token-endpoint auth methods, and offer optional dedicated `CLIENT_AUTH_OIDC_*` client settings so admins need not add the app callback to FreshRSS's existing web OIDC client.
- **Token errors and IdP failures:** token endpoint errors use extension-specific statuses (for example `invalid_grant` as 401, custom 400/403/409/502 codes). Identity-provider HTTP 5xx, malformed 200 responses, and other provider failures map to `network_failure` (502); explicit provider client/request errors map to `unsupported` (400); `invalid_grant`/`access_denied` map to `invalid_grant` (401). Future work should align standard OAuth error codes/statuses where applicable.
- **Revocation and user changes:** sign-out/removal revocation is best effort and not retried; disabled users or password changes are rejected on the next token/userinfo use rather than bulk-revoking existing tokens. Future work should retry failed remote revocation and consider bulk invalidation on user changes.
- **PHP endpoint coverage:** PHP tests cover OIDC provider error classification, but do not directly cover the `ApiMisc` metadata/token/userinfo/revoke endpoints or their error/status mapping, and there is no live IdP integration test in the repo. Future work should add those tests while keeping runtime verification for live FreshRSS/IdP checks.
- **OAuth implementation and reuse:** the protocol layer is bespoke and small; evaluate `league/oauth2-server` if grants, scopes, or dynamic registration grow, while keeping `firebase/php-jwt` or an equivalent library for ID-token verification. If another OAuth-compatible backend is added, share common client-side OAuth mechanics (PKCE/state generation, callback parsing, pending-attempt persistence, refresh rotation, revocation) behind a common boundary rather than duplicating them per provider.

Checks: PHP lint and the unit tests under `tests/unit/` run in the PHP CI job (fixtures live in `tests/fixtures/`). `tests/integration/FreshRSSExtensionIntegrationTest.php` runs against a pinned real FreshRSS Docker container in the **FreshRSS Extension Integration** CI job and requires Docker plus network access for the image pull.
