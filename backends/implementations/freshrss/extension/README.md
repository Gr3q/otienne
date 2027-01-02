# FreshRSS extensions

Two FreshRSS extensions belong to the FreshRSS backend:

- [`xExtension-ClientAuth`](xExtension-ClientAuth/README.md) — generic OAuth 2.0-style client authentication bridge for FreshRSS's configured Form, HTTP/SSO, direct OIDC, and no-auth modes, with admin-registered public clients, exact redirect allowlists, PKCE S256, a browser approval page, opaque bearer access tokens with rotating refresh tokens, userinfo, and revocation. Its [README](xExtension-ClientAuth/README.md) is the canonical protocol, security, limit, and test document, and its [OpenAPI schema](openapi/README.md) describes the protocol 3 JSON API (maintenance, validation, and CI notes in [openapi/MAINTAINING.md](openapi/MAINTAINING.md)). CalmColumn authenticates with the `calmcolumn` client ID and `dev.calmcolumn.reader://auth/callback` redirect URI.
- [`xExtension-CalmColumn`](xExtension-CalmColumn/README.md) — installable CalmColumn FreshRSS extension placeholder that will implement the full CalmColumn HTTP backend contract for FreshRSS: feeds and articles, reader data/state, server-side preferences, and sync. It relies on ClientAuth for authentication; the reader API is not implemented yet, but its metadata endpoint lets the app check that the extension is installed and enabled.

Both extensions are MIT-licensed and each carries its own `LICENSE` file so copied or mounted extension directories include it. The ClientAuth extension bundles `firebase/php-jwt` v6.11.1 under BSD-3-Clause (licence retained in `vendor/`).

Plain FreshRSS in Version 0 also works without either extension through the standard GReader API in the [GReader backend](../../greader/README.md).

## Which extensions to install

The `FreshRSS (extension)` service requires **both** FreshRSS extensions:

- [`xExtension-ClientAuth`](xExtension-ClientAuth/README.md) — implemented; provides FreshRSS Form/HTTP/OIDC/no-auth authentication, session validation, refresh, and revocation.
- [`xExtension-CalmColumn`](xExtension-CalmColumn/README.md) — installable placeholder, reader API not implemented yet; will implement the full CalmColumn HTTP backend contract (reader data, server-side state, and preferences) and relies on ClientAuth for authentication/access rules. Its current metadata endpoint lets the app detect a missing extension early.

**Storage note:** until the `xExtension-CalmColumn` reader API ships, FreshRSS (extension) keeps per-user preferences on the device even though the Connect screen shows the all-server data-location help for the completed backend. The help copy stays as the target behavior.

## Install

1. Copy or mount both `xExtension-ClientAuth` and `xExtension-CalmColumn` into FreshRSS's `extensions/` directory.
2. Enable FreshRSS API access and enable both **ClientAuth** and **CalmColumn** in FreshRSS's system extensions.
3. Register trusted clients and exact redirect URIs as described in [Client registration](xExtension-ClientAuth/README.md#client-registration) and complete any OIDC or deployment setup in [Installation and requirements](xExtension-ClientAuth/README.md#installation-and-requirements).

## Protocol, security, and limits

The canonical contract lives in the [ClientAuth extension README](xExtension-ClientAuth/README.md):

- [Protocol contract](xExtension-ClientAuth/README.md#protocol-contract) — protocol 3 versioning and metadata, standards baseline versus FreshRSS-specific choices, path-routed endpoints and methods, authorize flow, token grants, userinfo, revocation, and the complete error/status matrix; machine-readable JSON API schema in [openapi/](openapi/README.md) and maintenance guidance in [openapi/MAINTAINING.md](openapi/MAINTAINING.md).
- [Security and trust model](xExtension-ClientAuth/README.md#security-and-trust-model) — admin-registered public clients, PKCE, exact redirect allowlists, custom-scheme/loopback/TLS expectations, approval and CSRF, token hashing/rotation/revocation, FreshRSS user access checks, API requirement, OIDC client reuse, and deployer responsibilities.
- [Limits and future hardening](xExtension-ClientAuth/README.md#limits-and-future-hardening) — no dynamic registration or per-client scopes/grants/secrets, redirect URI policy, remaining extension-specific error/status behavior, rate limiting, OIDC discovery/JWKS caching and dedicated OIDC settings, revocation retries, and standard-library direction.
- [Tests and verification](xExtension-ClientAuth/README.md#tests-and-verification) — PHP unit/mock-IdP tests, real FreshRSS 1.31.0 Docker integration coverage, and manual live OIDC/HTTP-auth checks.

External standards and reference implementations are recorded in the [native OAuth/OIDC bridge research](../../../../docs/foundations/technical/research/native-oauth-oidc-bridge.md).
