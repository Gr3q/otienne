# FreshRSS auth provider

FreshRSS implementation of the approved [Auth seam](../../../../docs/foundations/technical/seams/auth.md) and its [contract](../../../../contracts/auth/seam/README.md), separate from the [Backend adapter](../adapter/README.md). It owns FreshRSS auth mechanics, credentials, and session material; the Backend adapter only consumes the established session reference.

Provisional Rust crate `otienne-freshrss-auth` (edition 2024) in the repository Cargo workspace, without Tauri types. It inherits workspace lints: compiler warnings denied, Clippy `all` and `pedantic` denied.

## Prototype status

- `describe_connection` checks that the FreshRSS API endpoint is reachable/enabled and exposes one API-password credentials option. FreshRSS web access-control modes (Form, HTTP/SSO/OIDC, No Authentication) do not add redirect or none options.
- Credentials sign in with FreshRSS username + API password through the Google Reader `ClientLogin` endpoint, validate via `user-info`, support local restore, re-validation, session expiry mapping, and local sign-out clearing. FreshRSS API-password authentication has no remote logout endpoint, so sign-out reports `not_supported`.
- FreshRSS SSO/redirect sign-in is deferred to the optional FreshRSS extension (Post-Version 0) and remains a first-class option for the future fully self-hosted backend; it is not exposed by this Version 0 provider.
- Session storage is in-memory for the prototype; secure persisted storage is not yet implemented. Thin Tauri commands bridge the provider; user-facing screens are not built.

Checks: `cargo test -p otienne-freshrss-auth`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo fmt --all -- --check` from the repository root.
