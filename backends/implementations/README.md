# Backend implementations

The endgame backend variants, each split into its own independently tooled folder:

| Path | Role |
| --- | --- |
| [`greader/`](greader/README.md) | Generic GReader API backend (Version 0; works with plain FreshRSS standard API) |
| [`freshrss/`](freshrss/README.md) | FreshRSS extension-only backend (Post-Version 0, unimplemented) |
| [`local/`](local/README.md) | On-device backend (future) |
| [`self-hosted/`](self-hosted/README.md) | Standalone Otienne self-hosted backend (future) |

All implement the same approved [Auth](../../docs/foundations/technical/design/auth.md) and [Backend](../../docs/foundations/technical/design/backend.md) docs. The GReader auth provider prototype exists; Backend adapters and other variants are placeholders.
