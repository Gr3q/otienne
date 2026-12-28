# Backends

Backend implementations and the shared app-side adapter, separate from the [contracts](../contracts/README.md) and the [frontend app](../apps/reader/README.md). Each implementation carries its own language/tooling once chosen; nothing here assumes one language or package manager.

| Path | Role |
| --- | --- |
| [`http/`](http/README.md) | Shared seam adapter over the OpenAPI wire contract |
| [`implementations/`](implementations/README.md) | The backend variants: local, FreshRSS, self-hosted |

No backend code exists yet; implementation begins with the auth boundary.
