# Backends

Backend implementations and the shared app-side adapter, separate from the [contracts](../contracts/README.md) and the [frontend app](../apps/reader/README.md). The GReader backend crates (auth provider, private session runtime, and Backend adapter placeholder), FreshRSS auth provider with its PHP extension, and local auth provider are in the repository; other backend implementations carry their own language/tooling once chosen. Nothing here assumes one language or package manager.

| Path | Role |
| --- | --- |
| [`http/`](http/README.md) | Shared app-side adapter over the OpenAPI wire contract |
| [`implementations/`](implementations/README.md) | The backend variants: GReader, FreshRSS extension-only, local, self-hosted |

GReader, FreshRSS, and local auth providers exist; Backend adapters and remaining variants are placeholders.
