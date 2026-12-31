# Backend implementations

The endgame backend variants, each split into its own independently tooled folder:

| Path | Role |
| --- | --- |
| [`greader/`](greader/README.md) | Generic GReader API backend (Version 0; works with plain FreshRSS standard API) |
| [`freshrss/`](freshrss/README.md) | FreshRSS extension-only backend (native FreshRSS auth, direct OIDC, and pre-release v1 read-only feed/refresh API implemented) |
| [`local/`](local/README.md) | On-device backend (Version 0; username auth and feed read adapter implemented) |
| [`self-hosted/`](self-hosted/README.md) | Standalone Otium self-hosted backend (future; shared feed core implemented and used by local) |

All implement the same approved [Auth](../../docs/foundations/technical/design/auth.md) and [Backend](../../docs/foundations/technical/design/backend.md) docs. GReader, FreshRSS, and local auth providers and feed-read adapters exist; the shared self-hosted feed core is implemented and used by local; full Backend contract coverage and the self-hosted server wrapper remain to be built.
