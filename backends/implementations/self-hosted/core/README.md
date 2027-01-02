# Self-hosted core

Shared Tauri-free Rust feed core for the [self-hosted backend](../README.md) and the on-device [local adapter](../../local/adapter/README.md). Local embeds this crate in-process; the future self-hosted server wraps the same code behind the HTTP contract and its own auth/session layer.

- Fetches source feeds with `reqwest` (rustls, gzip, charset, HTTP/2), bounded redirects, connect/request timeouts, a descriptive user agent, and conditional GET via stored `ETag`/`Last-Modified`/final URL.
- Parses Atom, RSS 2.0/1.0/0.x, and JSON Feed with `feed-rs` 3.1.1 (MIT, edition 2024; verified on crates.io). A maintained parser is used instead of custom XML/JSON parsing.
- Normalizes entries into `Source`/`ArticleSummary` values, resolves relative URLs, builds clean plain-text excerpts through the shared `calmcolumn-reader-core` text helper, and preserves article state across refresh by deterministic opaque IDs.
- Isolates per-source failures and returns updated sources, merged articles, fetch states, and structured failure categories. It owns no accounts, auth, HTTP server, or storage; callers supply the source list, existing articles, and fetch state, then persist the result.

Stack: Rust crate `calmcolumn-self-hosted-core` (edition 2024) in the repository Cargo workspace, without Tauri types. Checks run from the repository root with `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace`.
