# Backend implementations

The endgame backend variants, each split into its own independently tooled folder:

| Path | Role |
| --- | --- |
| [`greader/`](greader/README.md) | Generic GReader API backend (Version 0; works with plain FreshRSS standard API) |
| [`freshrss/`](freshrss/README.md) | FreshRSS extension-only backend (Post-Version 0, unimplemented) |
| [`local/`](local/README.md) | On-device backend (future) |
| [`self-hosted/`](self-hosted/README.md) | Standalone Otienne self-hosted backend (future) |

All implement the same approved seams: [Auth](../../docs/foundations/technical/seams/auth.md) and [Backend](../../docs/foundations/technical/seams/backend.md). The GReader auth provider prototype exists; Backend adapters and other variants are placeholders.
