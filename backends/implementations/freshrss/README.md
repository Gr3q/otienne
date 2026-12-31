# FreshRSS backend (extension-only)

FreshRSS-specific behavior is provided through two FreshRSS extensions: the generic `xExtension-ClientAuth` authentication bridge and the planned `xExtension-Otium` storage extension. Plain FreshRSS in Version 0 also works through the standard GReader API in the [GReader backend](../greader/README.md).

- [`auth/`](auth/README.md) — Rust auth provider for the approved [Auth](../../../docs/foundations/technical/design/auth.md) doc, using the ClientAuth bridge.
- [`extension/`](extension/README.md) — FreshRSS extensions: `xExtension-ClientAuth` (OAuth 2.0-style client auth bridge with native Form/HTTP/OIDC/no-auth support) and `xExtension-Otium` (Otium storage extension placeholder).
- Backend adapter remains a placeholder; if it exposes an Otium HTTP backend, it follows the [Otium wire contract](../../../contracts/backend/openapi/README.md).

Migration between the GReader backend and the FreshRSS extension backend, including local state/preferences, is deferred and not yet designed.
