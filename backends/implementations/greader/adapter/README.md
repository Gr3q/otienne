# GReader adapter

Version 0 GReader Backend adapter placeholder. It will implement the [Backend seam](../../../../docs/foundations/technical/seams/backend.md) against GReader-compatible servers using the `DataClient` capability from the private [GReader runtime](../runtime/README.md). Authentication and session lifecycle stay in the separate [GReader auth provider](../auth/README.md); this adapter never handles credentials, login, or auth state.

Provisional stack: Rust crate `otienne-greader-adapter` (edition 2024) in the repository Cargo workspace, without Tauri types. It inherits workspace lints: compiler warnings denied, Clippy `all` and `pedantic` denied. Placeholder: the crate exists with no implementation yet; checks run from the repository root with `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
