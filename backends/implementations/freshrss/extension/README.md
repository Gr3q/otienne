# FreshRSS extensions

Two FreshRSS extensions belong to the FreshRSS backend:

- [`xExtension-ClientAuth`](xExtension-ClientAuth/README.md) — generic OAuth 2.0-style client authentication bridge. It exposes FreshRSS's configured Form, HTTP/SSO, OIDC, and no-auth modes to trusted clients with registered redirect URIs, PKCE, opaque access tokens, userinfo, and revocation. Otium authenticates with the `otium` client ID and `otium://auth/callback` redirect URI.
- [`xExtension-Otium`](xExtension-Otium/README.md) — Otium storage extension placeholder for future FreshRSS reader data and preferences. Not implemented yet.

The extensions in this directory are MIT-licensed; see [LICENSE](LICENSE). The ClientAuth extension bundles `firebase/php-jwt` v6.11.1 under BSD-3-Clause (licence retained in `vendor/`).

Plain FreshRSS in Version 0 also works without either extension through the standard GReader API in the [GReader backend](../../greader/README.md).

## ClientAuth install

1. Copy or mount `xExtension-ClientAuth` into FreshRSS's `extensions/xExtension-ClientAuth` directory.
2. Enable FreshRSS API access and enable **ClientAuth** in FreshRSS's system extensions.
3. Configure `CLIENT_AUTH_CLIENTS` with the clients and redirect URIs allowed to authenticate through the bridge:

```json
{
  "otium": {
    "redirectUris": ["otium://auth/callback"]
  }
}
```

When FreshRSS uses OIDC through `mod_auth_openidc`, also add the client redirect URI (`otium://auth/callback` for Otium) as an allowed redirect URI on the existing FreshRSS OIDC client in the identity provider. The extension reuses FreshRSS's `OIDC_*` settings and exchanges codes server-side; the client secret never reaches the client.
