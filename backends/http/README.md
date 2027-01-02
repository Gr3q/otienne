# HTTP adapter

Shared app-side adapter over the [CalmColumn HTTP wire contract](../../contracts/backend/openapi/README.md), used by any backend that exposes it (the [self-hosted server](../implementations/self-hosted/server/README.md) and optionally the [FreshRSS extension](../implementations/freshrss/extension/README.md)). Authentication and session state follow the [Auth](../../docs/foundations/technical/design/auth.md) doc.

Placeholder: no adapter is implemented yet. It is planned as a Rust core crate without Tauri types; other backend implementations choose their own tooling.
