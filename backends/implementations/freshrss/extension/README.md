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

When FreshRSS uses OIDC through `mod_auth_openidc`, also add the client redirect URI (`dev.otium.reader://auth/callback` for Otium) as an allowed redirect URI on the existing FreshRSS OIDC client in the identity provider. The extension reuses FreshRSS's `OIDC_*` settings and exchanges codes server-side; the client secret never reaches the client.

Checks: PHP lint and `tests/ClientAuthTest.php` run in the PHP CI job.
