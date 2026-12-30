# GReader auth provider

Generic Google Reader API implementation of the approved [Auth](../../../../docs/foundations/technical/design/auth.md) doc and its [contract](../../../../contracts/auth/design/README.md), separate from the [Backend adapter](../adapter/README.md). It owns GReader API authentication and delegates session state to the private [GReader runtime](../runtime/README.md); the Backend adapter only consumes a data-only capability.

Rust crate `otium-greader-auth` (edition 2024) in the repository Cargo workspace, without Tauri types. It inherits workspace lints: compiler warnings denied, Clippy `all` and `pedantic` denied.

## Prototype status

- Async provider built on the private runtime and `greader_api` 0.8 (GPL-3.0-or-later).
- `describe_connection` handles the resolved GReader backend profile and target: app/core maps `freshrss-greader` to backend kind `greader` + profile `freshrss` and passes only those to the provider, not the reader-facing service id. It validates the supported profile, normalizes a reader base URL or explicit GReader API endpoint URL, checks that the GReader API endpoint is reachable/enabled, and exposes one API-password credentials option with generic GReader labels/help. For FreshRSS URLs, a base URL resolves to `/api/greader.php`. Scheme-less addresses use HTTPS; plain HTTP requires an explicit `http://`.
- Credentials sign in with username + API password through `greader_api` client login, validate via `user_info`, support local restore, re-validation, session expiry mapping, and local sign-out clearing. GReader API-password authentication has no remote logout endpoint, so sign-out reports `not_supported`. Connection and saved-account metadata in app/core retain the selected service representation alongside the actual backend kind.
- The runtime stores a token-only client after login (empty password retained only as a guard), so expiry maps to `SessionExpired` rather than silently re-authenticating. It exports and imports token-only session material locally for restart restoration without network access; the API password is never part of session material.
- Provider-held credentials and session material are stored through an injected `SecretStore` (the app injects platform OS secure storage where available, falling back to a session-only store). `restore_session` reads token-only material locally, silent renewal replaces the persisted session material, and sign-out or account removal deletes all provider-held secrets for the account. Silent renewal uses saved API credentials only when the session expires. The stored session record and runtime material contain no API password and no debug formatting that exposes tokens.
- FreshRSS extension-only auth (including SSO/redirect) is Post-Version 0 and unimplemented; it remains a first-class option for the future fully self-hosted backend. This Version 0 provider does not expose redirect or `none`. Thin Tauri commands bridge the provider; user-facing screens are not built.

Checks: `cargo test -p otium-greader-auth`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo fmt --all -- --check` from the repository root.
