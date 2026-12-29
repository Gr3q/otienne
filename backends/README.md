# Backends

Backend implementations and the shared app-side adapter, separate from the [contracts](../contracts/README.md) and the [frontend app](../apps/reader/README.md). The Version 0 FreshRSS adapter is a Rust crate in the root Cargo workspace; other backend implementations carry their own language/tooling once chosen. Nothing here assumes one language or package manager.

| Path | Role |
| --- | --- |
| [`http/`](http/README.md) | Shared app-side adapter over the OpenAPI wire contract |
| [`implementations/`](implementations/README.md) | The backend variants: local, FreshRSS, self-hosted |

No backend code exists yet; implementation begins with the auth boundary.
