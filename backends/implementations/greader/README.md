# GReader backend

Generic Google Reader API backend variant for Version 0. Works with plain FreshRSS's standard GReader API and other GReader-compatible servers where supported; no server-specific assumptions in the app.

- [`auth/`](auth/README.md) — GReader auth provider for the Auth seam; independent of the Backend adapter.
- [`adapter/`](adapter/README.md) — GReader Backend adapter placeholder for the Backend seam.

The auth provider is the Rust `otienne-greader-auth` crate; the Backend adapter is `otienne-greader-adapter`. FreshRSS-specific behavior, including SSO/redirect sign-in and server-side preferences, belongs to the extension-only FreshRSS backend; migration from GReader to FreshRSS extension is deferred.
