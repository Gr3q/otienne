# Backends

Backend implementations and the shared app-side adapter, separate from the [contracts](../contracts/README.md) and the [frontend app](../apps/reader/README.md). The Version 0 GReader backend crates (auth provider, private session runtime, and Backend adapter placeholder) and local auth provider are Rust crates in the root Cargo workspace; other backend implementations carry their own language/tooling once chosen. Nothing here assumes one language or package manager.

| Path | Role |
| --- | --- |
| [`http/`](http/README.md) | Shared app-side adapter over the OpenAPI wire contract |
| [`implementations/`](implementations/README.md) | The backend variants: GReader, FreshRSS extension-only (unimplemented), local, self-hosted |

The GReader and local auth providers exist; Backend adapters and other variants remain placeholders.
