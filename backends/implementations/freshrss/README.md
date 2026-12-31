# FreshRSS backend (extension-only)

FreshRSS-specific behavior is provided through the optional FreshRSS extension. Plain FreshRSS in Version 0 also works through the standard GReader API in the [GReader backend](../greader/README.md).

- [`auth/`](auth/README.md) — Rust auth provider for the approved [Auth](../../../docs/foundations/technical/design/auth.md) doc.
- [`extension/`](extension/README.md) — FreshRSS `xExtension-Otium` extension, including native FreshRSS auth and direct OIDC bridging.
- Backend adapter remains a placeholder; if it exposes an Otium HTTP backend, it follows the [Otium wire contract](../../../contracts/backend/openapi/README.md).

Migration between the GReader backend and the FreshRSS extension backend, including local state/preferences, is deferred and not yet designed.
