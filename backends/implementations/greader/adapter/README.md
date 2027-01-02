# GReader adapter

Feed-read path of the GReader Backend adapter for the approved [Backend](../../../../docs/foundations/technical/design/backend.md) contract. It uses the `DataClient` capability from the private [GReader runtime](../runtime/README.md) and never handles credentials, login, or auth state.

- `refresh` fetches subscriptions and all available reading-list pages through the runtime, maps GReader feed/item IDs and article state to stable opaque local IDs, decodes FreshRSS fullwidth title punctuation, strips HTML into short plain-text excerpts (preserving link labels and block spacing, omitting formatting and image-alt decorations), and saves one per-account snapshot.
- GReader exposes no server-side feed-refresh endpoint; Refresh refreshes the app snapshot from what FreshRSS currently stores. New posts appear after FreshRSS itself actualizes its feeds (its normal cron/CLI/update flow), whereas `FreshRSS (extension)` can trigger FreshRSS actualization explicitly through its refresh endpoint.
- `list_sources` and `list_feed` read only that snapshot; list filtering/sorting/cursor pagination runs in the shared core (`list_feed_page`), so launching or scrolling never fetches new content.
- Article state initially maps native read/starred flags; app-only read later, dismissed, progress, mutations, and article content remain deferred.

Stack: Rust crate `calmcolumn-greader-adapter` (edition 2024) in the repository Cargo workspace, without Tauri types. It inherits workspace lints: compiler warnings denied, Clippy `all` and `pedantic` denied. Checks run from the repository root with `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace`.
