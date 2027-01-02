# Local backend

On-device backend: all feeds, articles, user state, preferences, and sessions stay on the device with per-user isolation and no server required. Version 0 exposes it as the `On this device` service representation.

- [`auth/`](auth/README.md) — `calmcolumn-local-auth` provider for the approved [Auth](../../../docs/foundations/technical/design/auth.md) doc: username-only local user sign-in (provisional, no password), offline restore/validate, local session persistence, sign-out/account removal.
- [`adapter/`](adapter/README.md) — `calmcolumn-local-adapter` feed read path implementing the approved [Backend](../../../docs/foundations/technical/design/backend.md) contract against the per-account local snapshot, fetching source feeds through the shared [self-hosted feed core](../self-hosted/core/README.md). Debug builds seed empty local accounts with the bundled six source records for manual live-fetch testing.

Local users enter a trimmed, case-sensitive username that maps to a generated opaque user ID; accounts are isolated per user. Version 0 has no Add feed flow; a local account with no sources lands on the empty Feed state. Live feed fetching uses only explicit Refresh or the first Feed load with no saved snapshot; saved content restores offline. Password protection, encryption at rest, and richer provisioning remain open under OQ-34.
