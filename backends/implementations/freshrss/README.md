# FreshRSS backend (extension-only)

FreshRSS-specific behavior is provided through two FreshRSS extensions: the generic `xExtension-ClientAuth` authentication bridge and `xExtension-CalmColumn`, which implements the pre-release v1 read-only CalmColumn HTTP backend subset (service/capabilities, paginated subscriptions, view-filtered sparse article summaries, delta sync, conditional reads, explicit refresh) and relies on ClientAuth for bearer authentication and user scoping. Full reader state/preferences writes, article content, export, and migration remain deferred, so preferences stay device-local while the Connect help keeps the all-server target copy. Plain FreshRSS in Version 0 also works through the standard GReader API in the [GReader backend](../greader/README.md).

- [`auth/`](auth/README.md) — Rust auth provider for the approved [Auth](../../../docs/foundations/technical/design/auth.md) doc, using the ClientAuth bridge.
- Backend adapter — planned Rust adapter consuming the `xExtension-CalmColumn` pre-release v1 read API (not implemented yet).
- [`extension/`](extension/README.md) — FreshRSS extensions: `xExtension-ClientAuth` (OAuth 2.0-style client auth bridge with native Form/HTTP/OIDC/no-auth support and shared bearer validation) and `xExtension-CalmColumn` (pre-release v1 read-only CalmColumn HTTP backend contract revision 2).
- The v1 wire shapes follow the [CalmColumn HTTP wire contract](../../../contracts/backend/openapi/README.md).

Migration between the GReader backend and the FreshRSS extension backend, including local state/preferences, is deferred and not yet designed.
