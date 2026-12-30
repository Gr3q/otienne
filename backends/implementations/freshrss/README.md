# FreshRSS backend (extension-only)

FreshRSS-specific backend implementation is planned as extension-only and is currently unimplemented. In Version 0, plain FreshRSS's standard GReader API works through the [GReader backend](../greader/README.md); no FreshRSS-specific code is required for Version 0 reading.

- [`extension/`](extension/README.md) — optional FreshRSS extension path for server-side preferences, FreshRSS SSO/redirect sign-in, and future FreshRSS-specific endpoints (Post-Version 0, unimplemented).

Migration between the GReader backend and the future FreshRSS extension backend, including local state/preferences, is deferred and not yet designed.
