# Backends

Backend implementations and the shared app-side adapter, separate from the [contracts](../contracts/README.md) and the [frontend app](../apps/reader/README.md). The GReader backend crates (auth provider, private session runtime, and feed-read adapter), FreshRSS auth provider/adapter with its PHP extensions, and local auth/feed adapter are in the repository; other backend implementations carry their own language/tooling once chosen. Nothing here assumes one language or package manager.

| Path | Role |
| --- | --- |
| [`http/`](http/README.md) | Shared app-side adapter over the OpenAPI wire contract (placeholder) |
| [`implementations/`](implementations/README.md) | The backend variants: GReader, FreshRSS extension-only, local, self-hosted |

GReader, FreshRSS, and local auth providers and feed-read adapters exist; remaining Backend contract operations and variants are not built yet.
