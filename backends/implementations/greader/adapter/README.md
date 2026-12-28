# GReader adapter

Version 0 GReader Backend adapter placeholder. It will implement the [Backend seam](../../../../docs/foundations/technical/seams/backend.md) against GReader-compatible servers and consume the session established by the separate [GReader auth provider](../auth/README.md). It owns no credentials or sign-in flow.

Provisional stack: Rust crate `otienne-greader-adapter` (edition 2024) in the repository Cargo workspace, without Tauri types. It inherits workspace lints: compiler warnings denied, Clippy `all` and `pedantic` denied. Placeholder: the crate exists with no implementation yet; checks run from the repository root with `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
