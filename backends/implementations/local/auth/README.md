# Local auth provider

`calmcolumn-local-auth` implements the approved [Auth](../../../../docs/foundations/technical/design/auth.md) doc for the `local` backend kind (`local` profile) without Tauri types. It is independent of the Backend adapter.

- `describe_connection` exposes one Credentials option with a single non-secret `username` field and rejects server addresses; no network is used.
- Entering an existing username signs in to that local user; a new username creates a local user on the device (trimmed, case-sensitive; blank/control-only usernames are rejected). Each username maps to a generated UUIDv7 opaque `userId`; local users have isolated accounts/data.
- Username-to-user-ID mappings and sessions are non-secret, persisted in the local backend's SQLite store (`local/auth.db` under app data) using the repository's `refinery` embedded migrations, schema history, divergence refusal, and pre-migration snapshots. `restore_session`/`validate_session` work offline with no expiry; each local user has one active session record, and sign-out clears only that session so the same username returns to the same opaque user ID and hidden data.
- `sign_out` and clearing stale provider access return `not_supported` and clear the user's local session record while keeping the username-to-user-ID mapping so the same username returns to its hidden data. Account removal calls `remove_account`, which returns `not_supported`, deletes the local user mapping and session, and scrubs matching local auth migration snapshots; the app removes the account's local data.
- No password, password reset, or user-administration flow exists in Version 0; password protection/encryption and richer provisioning remain provisional future scope under OQ-34.

Checks run from the repository root with `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace`.
