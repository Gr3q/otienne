# Backends

Backend implementations and the shared app-side adapter, separate from the [contracts](../contracts/README.md) and the [frontend app](../apps/reader/README.md). The Version 0 GReader backend crates (auth provider, private session runtime, and Backend adapter placeholder), FreshRSS auth provider, and local auth provider are Rust crates in the root Cargo workspace; the FreshRSS extensions are PHP in [`implementations/freshrss/extension/`](implementations/freshrss/extension/README.md); other backend implementations carry their own language/tooling once chosen. Nothing here assumes one language or package manager.

| Path | Role |
| --- | --- |
| [`http/`](http/README.md) | Shared HTTP wire client over the OpenAPI contract (`calmcolumn-http`; semantic adapter pending) |
| [`implementations/`](implementations/README.md) | The backend variants: GReader, FreshRSS extension-only, local, self-hosted |

The GReader, FreshRSS, and local auth providers, the FreshRSS extensions (including the read-only v1 CalmColumn API), and the generated HTTP wire client exist; Backend adapters and remaining variants remain placeholders/unbuilt.
