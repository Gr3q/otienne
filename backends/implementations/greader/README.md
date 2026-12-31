# GReader backend

Google Reader API backend variant for Version 0, exposed through the FreshRSS over GReader service representation (`FreshRSS (GReader)`) and its `freshrss` behavior profile. FreshRSS connects through its standard GReader API; further GReader-compatible representations are added only after implementing and testing their explicit behavior profiles (cross-server GReader APIs differ in base paths, auth/token rules, endpoint subsets, IDs, timestamps, and stream quirks). No server-specific assumptions in the app.

- [`auth/`](auth/README.md) — GReader auth provider for the approved [Auth](../../../docs/foundations/technical/design/auth.md) doc; independent of the Backend adapter.
- [`runtime/`](runtime/README.md) — private session runtime shared by the auth provider and Backend adapter, wrapping `greader_api` without exposing credentials.
- [`adapter/`](adapter/README.md) — GReader Backend adapter implementing the feed read path for the approved [Backend](../../../docs/foundations/technical/design/backend.md) doc.

The auth provider is the Rust `otium-greader-auth` crate, the internal runtime is `otium-greader-runtime`, and the Backend adapter is `otium-greader-adapter`. FreshRSS-specific behavior, including native Form/HTTP auth, direct OIDC/redirect sign-in, and future server-side preferences, belongs to the extension-only FreshRSS backend; migration from GReader to FreshRSS extension is deferred.
