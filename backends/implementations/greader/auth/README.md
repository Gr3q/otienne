# GReader auth provider

Generic Google Reader API implementation of the approved [Auth seam](../../../../docs/foundations/technical/seams/auth.md) and its [contract](../../../../contracts/auth/seam/README.md), separate from the [Backend adapter](../adapter/README.md). It owns GReader API authentication, credentials, and session material; the Backend adapter only consumes the established session reference.

Provisional Rust crate `otienne-greader-auth` (edition 2024) in the repository Cargo workspace, without Tauri types. It inherits workspace lints: compiler warnings denied, Clippy `all` and `pedantic` denied.

## Prototype status

- `describe_connection` normalizes a reader base URL or explicit GReader API endpoint URL, checks that the GReader API endpoint is reachable/enabled, and exposes one API-password credentials option. For plain FreshRSS, a base URL resolves to `/api/greader.php`.
- Credentials sign in with username + API password through the Google Reader `ClientLogin` endpoint, validate via `user-info`, support local restore, re-validation, session expiry mapping, and local sign-out clearing. GReader API-password authentication has no remote logout endpoint, so sign-out reports `not_supported`.
- FreshRSS extension-only auth (including SSO/redirect) is Post-Version 0 and unimplemented; it remains a first-class option for the future fully self-hosted backend. This Version 0 provider does not expose redirect or `none`.
- Session storage is in-memory for the prototype; secure persisted storage is not yet implemented. Thin Tauri commands bridge the provider; user-facing screens are not built.

Checks: `cargo test -p otienne-greader-auth`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo fmt --all -- --check` from the repository root.
