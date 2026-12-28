# FreshRSS adapter

Version 0 FreshRSS Backend adapter: implements the [Backend seam](../../../../docs/foundations/technical/seams/backend.md) against FreshRSS without requiring the extension. It works with any FreshRSS web access-control mode through the per-user API password. Authentication and session lifecycle belong to the separate [FreshRSS auth provider](../auth/README.md); this adapter consumes the established session and owns no credentials or sign-in flow.

Provisional stack: Rust crate `otienne-freshrss-adapter` (edition 2024) in the repository Cargo workspace, without Tauri types. It inherits workspace lints: compiler warnings denied, Clippy `all` and `pedantic` denied. Placeholder: the crate exists with no implementation yet; checks run from the repository root with `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
