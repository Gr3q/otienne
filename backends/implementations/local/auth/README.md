# Local auth provider

`otium-local-auth` implements the approved [Auth](../../../../docs/foundations/technical/design/auth.md) doc for the `local` backend kind (`local` profile) without Tauri types. It is independent of the Backend adapter.

- `describe_connection` exposes one Credentials option with a single non-secret `username` field and rejects server addresses; no network is used.
- Entering an existing username signs in to that local user; a new username creates a local user on the device (trimmed, case-sensitive; blank/control-only usernames are rejected). Local users have distinct opaque user IDs and isolated accounts/data.
- Sessions are non-secret, persisted per user in the local backend's SQLite store (`local/auth.db` under app data, versioned schema). `restore_session`/`validate_session` work offline with no expiry; each username has one active session record.
- `sign_out` and `forget_account` return `not_supported` and clear the user's local session record; the app keeps per-user data hidden until the same username signs in again, and removes local data on account removal.
- No password, password reset, or user-administration flow exists in Version 0; password protection/encryption and richer provisioning remain provisional future scope under OQ-34.

Checks run from the repository root with `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace`.
