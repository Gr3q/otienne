# FreshRSS extensions

Two FreshRSS extensions belong to the FreshRSS backend:

- [`xExtension-ClientAuth`](xExtension-ClientAuth/README.md) — generic OAuth 2.0-style client authentication bridge. It exposes FreshRSS's configured Form, HTTP/SSO, OIDC, and no-auth modes to trusted clients with registered redirect URIs, PKCE, short-lived opaque access tokens with rotating refresh tokens, userinfo, revocation, and shared bearer-token validation. Form and HTTP authentication use FreshRSS's browser login flow; OIDC runs directly against the configured identity provider. Otium authenticates with the `otium` client ID and `dev.otium.reader://auth/callback` redirect URI.
- [`xExtension-Otium`](xExtension-Otium/README.md) — FreshRSS backend extension version 0.3.0 implementing pre-release Otium HTTP backend contract revision 2 under `/api/misc.php/Otium/v1`: service discovery, capabilities, paginated subscriptions, view-filtered sparse article summaries, bounded delta sync, conditional ETag reads, and explicit synchronous refresh with per-source failures and idempotency. It relies on ClientAuth for bearer-token authentication and user scoping. Article content, reader state writes, server-side preferences, add/edit sources, export, and migration remain deferred.

Both extensions are MIT-licensed and each carries its own `LICENSE` file so copied or mounted extension directories include it. The ClientAuth extension bundles `firebase/php-jwt` v6.11.1 under BSD-3-Clause (licence retained in `vendor/`).

Plain FreshRSS in Version 0 also works without either extension through the standard GReader API in the [GReader backend](../../greader/README.md).

## Which extensions to install

The `FreshRSS (extension)` service requires **both** FreshRSS extensions:

- [`xExtension-ClientAuth`](xExtension-ClientAuth/README.md) — implemented; provides FreshRSS Form/HTTP/OIDC/no-auth authentication, session validation, refresh, revocation, and enabled-user bearer validation for the Otium API.
- [`xExtension-Otium`](xExtension-Otium/README.md) — implemented read-only v1 API for paginated subscriptions, view-filtered sparse article summaries, delta sync, and explicit refresh; authenticates through ClientAuth. State mutations, article content, server-side preferences, add/edit sources, export, and migration remain deferred.

**Storage note:** `xExtension-Otium` reports server preferences unavailable until preference and state write APIs ship, so FreshRSS (extension) keeps per-user preferences on the device even though the Connect screen shows the all-server data-location help for the completed backend. The help copy stays as the target behavior.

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

When FreshRSS uses OIDC through `mod_auth_openidc`, also add the client redirect URI (`dev.otium.reader://auth/callback` for Otium) as an allowed redirect URI on the existing FreshRSS OIDC client in the identity provider. The extension reuses FreshRSS's `OIDC_*` settings and exchanges codes server-side; the client secret never reaches the client.

Checks: PHP lint, `tests/ClientAuthTest.php`, and `tests/OtiumTest.php` run in the PHP CI job.
