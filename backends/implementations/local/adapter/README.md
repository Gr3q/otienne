# Local adapter

Feed-read path of the on-device Backend adapter for the approved [Backend](../../../../docs/foundations/technical/design/backend.md) contract.

- Sources and article summaries live in the per-account local snapshot (`feed_snapshot` in the account SQLite database); list queries use the shared core `list_feed_page` rules.
- Explicit refresh and the first initial snapshot fetch source feed URLs through the shared [self-hosted feed core](../../self-hosted/core/README.md) in-process; no HTTP server is involved. Loading or restoring saved content never contacts the network.
- Cached HTTP validators and final URLs live per account in `source_fetch_state`; a `304 Not Modified` keeps existing articles. Failed sources keep cached articles, successful sources still update, and a refresh fails only when no source succeeds.
- Debug builds seed empty local accounts with the six source records from `fixtures/feed.json`; the first Feed load with no snapshot fetches live articles, and later refreshes are explicit. Release builds do not seed and an empty local account shows the calm no-sources state.
- Article state mutations, reader content, and Add source remain out of this slice.

Stack: Rust crate `calmcolumn-local-adapter` (edition 2024) in the repository Cargo workspace, without Tauri types. Checks run from the repository root with `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace`.
