# FreshRSS extension

Optional FreshRSS plugin and the future FreshRSS-specific backend implementation (Post-Version 0, unimplemented). Approved direction: server-side per-user preference sync and a path for FreshRSS SSO/redirect sign-in. It is not required for plain FreshRSS in Version 0, which works through the [GReader backend](../../greader/README.md).

If it later exposes an Otienne HTTP backend, that backend follows the [Otienne wire contract](../../../../contracts/backend/openapi/README.md) and FreshRSS authentication stays in the FreshRSS auth provider behind the approved [Auth](../../../../docs/foundations/technical/design/auth.md) doc; the extension enforces FreshRSS access rules for its endpoints. Migration from the GReader backend is deferred.

Placeholder: not implemented; FreshRSS extension tooling applies when work starts.
