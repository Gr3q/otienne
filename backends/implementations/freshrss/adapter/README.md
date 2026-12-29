# FreshRSS adapter

Version 0 FreshRSS adapter: implements the [Auth](../../../../docs/foundations/technical/design/auth.md) and [Backend](../../../../docs/foundations/technical/design/backend.md) docs against FreshRSS, covering every FreshRSS access-control mode and API password without requiring the extension.

Provisional stack: Rust crate `otienne-freshrss-adapter` (edition 2024) in the repository Cargo workspace, without Tauri types. It inherits workspace lints: compiler warnings denied, Clippy `all` and `pedantic` denied. Placeholder: the crate exists with no implementation yet; checks run from the repository root with `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
