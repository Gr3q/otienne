# FreshRSS auth provider

FreshRSS implementation of the approved [Auth seam](../../../../docs/foundations/technical/seams/auth.md) and its [contract](../../../../contracts/auth/seam/README.md), separate from the [Backend adapter](../adapter/README.md). It owns FreshRSS auth discovery, credentials, and session material; the Backend adapter only consumes the established session reference.

Provisional Rust crate `otienne-freshrss-auth` (edition 2024) in the repository Cargo workspace, without Tauri types. It inherits workspace lints: compiler warnings denied, Clippy `all` and `pedantic` denied.

## Prototype status

- `describe_connection` probes the FreshRSS API endpoint and web sign-in page; reachable deployments expose either API-password credentials or `none` for a no-auth web page.
- Credentials sign in with FreshRSS username + API password through the Google Reader `ClientLogin` endpoint, validates via `user-info`, supports local restore, silent re-validation, session expiry mapping, and local sign-out clearing. FreshRSS Google Reader API sessions have no remote logout endpoint, so sign-out reports `not_supported`.
- `none` establishes an implicit local user scope and validates by confirming the web page still requires no login.
- Session storage is in-memory for the prototype; secure persisted storage is not yet implemented. Thin Tauri commands bridge the provider; user-facing screens are not built.
- FreshRSS HTTP/OIDC redirect and web-session cookie access are not implemented because the Google Reader API rejects web session cookies; see [OQ-44](../../../../docs/decisions.md) and [Research](../../../../docs/research.md#backend-authentication-and-freshrss-access-modes).

Checks: `cargo test -p otienne-freshrss-auth`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo fmt --all -- --check` from the repository root.
