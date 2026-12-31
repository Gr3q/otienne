# Local adapter

Feed-read path of the on-device Backend adapter for the approved [Backend](../../../../docs/foundations/technical/design/backend.md) contract.

- Sources and article summaries live in the per-account local snapshot (`feed_snapshot` in the account SQLite database); list queries use the shared core `list_feed_page` rules.
- Explicit refresh is local-only and never contacts a network.
- Debug builds seed an empty local account from `fixtures/feed.json` (six feeds seeded from the supplied RSS/Atom sources) so the Feed page can be tested without an Add feed flow; release builds do not seed and an empty local account shows the calm no-sources state.
- Article state mutations, reader content, and Add source remain out of this slice.

Stack: Rust crate `otium-local-adapter` (edition 2024) in the repository Cargo workspace, without Tauri types. Checks run from the repository root with `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace`.
