# FreshRSS backend (extension-only)

FreshRSS-specific behavior is provided through two FreshRSS extensions: the generic `xExtension-ClientAuth` authentication bridge and `xExtension-CalmColumn`, currently an installable metadata stub that will implement the full CalmColumn HTTP backend contract (reader data, server-side state/preferences) and rely on ClientAuth for authentication. FreshRSS (extension) requires both extensions; the `xExtension-CalmColumn` reader API is not implemented yet, so preferences remain device-local until it ships while the Connect help keeps the all-server target copy. Plain FreshRSS in Version 0 also works through the standard GReader API in the [GReader backend](../greader/README.md).

- [`auth/`](auth/README.md) — Rust auth provider for the approved [Auth](../../../docs/foundations/technical/design/auth.md) doc, using the ClientAuth bridge.
- [`extension/`](extension/README.md) — FreshRSS extensions: `xExtension-ClientAuth` (OAuth 2.0-style client auth bridge with native Form/HTTP/OIDC/no-auth support) and `xExtension-CalmColumn` (planned full CalmColumn HTTP backend placeholder).
- Backend adapter remains a placeholder; if it exposes an CalmColumn HTTP backend, it follows the [CalmColumn wire contract](../../../contracts/backend/openapi/README.md).

Migration between the GReader backend and the FreshRSS extension backend, including local state/preferences, is deferred and not yet designed.
