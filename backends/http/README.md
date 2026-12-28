# HTTP seam adapter

Shared app-side seam adapter over the [Otienne HTTP wire contract](../../contracts/backend/openapi/README.md), used by any backend that exposes it (the [self-hosted server](../implementations/self-hosted/server/README.md) and optionally the [FreshRSS extension](../implementations/freshrss/extension/README.md)). Authentication and session state come from the [Auth seam](../../docs/foundations/technical/seams/auth.md).

Placeholder: no adapter is implemented yet. It is planned as a Rust core crate without Tauri types; other backend implementations choose their own tooling.
