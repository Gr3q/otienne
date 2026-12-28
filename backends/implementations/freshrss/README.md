# FreshRSS backend

FreshRSS implementations of the approved seams:

- [`adapter/`](adapter/README.md) — Version 0 FreshRSS adapter; works without any extension.
- [`extension/`](extension/README.md) — optional FreshRSS extension.

Both use the FreshRSS auth provider; no FreshRSS auth details leave this backend folder. The adapter is the Rust `otienne-freshrss-adapter` crate in the root Cargo workspace; the optional extension is PHP when Post-Version 0 work begins.
