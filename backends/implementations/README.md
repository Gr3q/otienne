# Backend implementations

The endgame backend variants, each split into its own independently tooled folder:

| Path | Role |
| --- | --- |
| [`greader/`](greader/README.md) | Generic GReader API backend (Version 0; works with plain FreshRSS standard API) |
| [`freshrss/`](freshrss/README.md) | FreshRSS extension-only backend (ClientAuth bridge, CalmColumn metadata stub, and Rust auth provider implemented; Backend adapter pending) |
| [`local/`](local/README.md) | On-device backend (Version 0; username auth implemented, read adapter next) |
| [`self-hosted/`](self-hosted/README.md) | Standalone CalmColumn self-hosted backend (future) |

All implement the same approved [Auth](../../docs/foundations/technical/design/auth.md) and [Backend](../../docs/foundations/technical/design/backend.md) docs. GReader, FreshRSS, and local auth providers and the FreshRSS extensions exist; Backend adapters and other variants remain placeholders.
