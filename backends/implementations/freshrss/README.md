# FreshRSS backend

FreshRSS implementations of the approved seams:

- [`auth/`](auth/README.md) — FreshRSS auth provider for the Auth seam; independent of the Backend adapter.
- [`adapter/`](adapter/README.md) — Version 0 FreshRSS Backend adapter; works without any extension.
- [`extension/`](extension/README.md) — optional FreshRSS extension.

No FreshRSS auth details leave this backend folder. The auth provider is the Rust `otienne-freshrss-auth` crate; the Backend adapter is `otienne-freshrss-adapter`. The optional extension is PHP when Post-Version 0 work begins.
