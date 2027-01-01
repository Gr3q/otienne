# FreshRSS extension adapter

Feed-read path of the FreshRSS extension Backend adapter for the approved [Backend](../../../../docs/foundations/technical/design/backend.md) contract and the pre-release v1 [Otium HTTP wire contract](../../../../contracts/backend/openapi/README.md).

- Uses the session-bound bearer connection exposed by `otium-freshrss-auth` (reusing ClientAuth token refresh) and never sees login secrets or interactive auth flow.
- Mounts against `{base}/api/misc.php/Otium/v1/...`.
- `refresh` posts an explicit refresh and accepts either a synchronous `200` outcome or an asynchronous `202` job (following the status address from `Location` and pacing polls with `Retry-After`, rejecting cross-origin status URLs), then fetches every page of paginated subscriptions and all pages of Feed article summaries (`view=feed&showRead=true`) using each page's `links.next`, and saves one per-account snapshot. Per-source failures from the outcome or job status map to the shared refresh outcome. The current FreshRSS extension uses the synchronous `200` path; the wire contract keeps `running`/`completed`/`failed` job statuses for asynchronous implementations.
- `list_sources` and `list_feed` read only the snapshot; list filtering/sorting/cursor pagination runs in the shared core.
- Maps RFC 9457 problem `code` values to the closed Backend error categories, including `sessionExpired`, `syncTokenExpired` to `conflict`, and status fallback for vendor-namespaced codes.

Stack: Rust crate `otium-freshrss-adapter` (edition 2024) in the repository Cargo workspace, without Tauri types. Checks run from the repository root with `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace`.
