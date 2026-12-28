# Backend implementations

The endgame backend variants, each split into its own independently tooled folder:

| Path | Role |
| --- | --- |
| [`local/`](local/README.md) | On-device backend |
| [`freshrss/`](freshrss/README.md) | FreshRSS adapter and optional FreshRSS extension |
| [`self-hosted/`](self-hosted/README.md) | Standalone Otienne self-hosted backend |

All implement the same approved seams: [Auth](../../docs/foundations/technical/seams/auth.md) and [Backend](../../docs/foundations/technical/seams/backend.md). Placeholders only; no implementation exists yet.
