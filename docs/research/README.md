# Implementation research notes

Detailed cited research reports prepared on 2026-12-29 for implementation architecture decisions: backend contract, RSS API landscape, local storage, HTTP wire contract, credentials/device unlock, and domain modeling.

These are **evidence and proposals, not approved design direction**. Canonical behavior lives in the approved [Auth](../foundations/technical/design/auth.md) and [Backend](../foundations/technical/design/backend.md) docs and the design corpus; the summarized research record is [docs/research.md](../research.md). Where a report proposal conflicts with approved docs or the review decisions below, the docs/decisions win. Each report lists its primary sources and flags unverified items.

## Reports

| Report | Covers |
| --- | --- |
| [Auth storage and device unlock](auth-storage-and-device-unlock.md) | OS secure stores, Rust/Tauri options, credential vaults, saved accounts, biometric device gate, fallback when no OS store exists |
| [GReader and FreshRSS](greader-and-freshrss.md) | FreshRSS GReader API behavior, identity limits, state support, `greader_api` audit, conformance quirks |
| [Reader API survey](reader-api-survey.md) | Miniflux, TT-RSS, Nextcloud News, CommaFeed, Feedbin, Feedly, Inoreader, NewsBlur, The Old Reader, Fever, GReader lineage |
| [Feed standards and identity](feed-standards-and-identity.md) | RSS/Atom/JSON Feed/OPML, stable item identity, content model, conditional fetching |
| [Local storage architecture](local-storage-architecture.md) | SQLite/Rust findings, schema patterns, outbox/offline sync, migrations, storage ownership models |
| [HTTP wire contract](http-wire-contract.md) | OpenAPI 3.2/3.1 subset, HTTP semantics, sync/delta patterns, resource model, versioning, errors |
| [Backend contract architecture](backend-contract-architecture.md) | Domain modeling, capability/contract surface, authority matrix, conformance and evolution strategy |

## Review decisions

Choices made while reviewing the research (to be reflected in canonical docs and contracts as work proceeds):

- **Unread counts:** internal storage and use are allowed when useful; counts must never be displayed to the reader in any screen, state, copy, label, title, badge, or other user-facing surface. Counts are not a required UX or contract foundation.
- **Storage layout:** one SQLite database file per saved account plus a small app-global metadata database; credentials live outside SQLite in the Auth vault; reader data is unencrypted by default, with credentials protected by OS secure storage.
- **Credentials and device unlock:** store per-saved-account credentials in the OS secure store where available (Linux defaults to session-only; optional passphrase vault later); store API password/token material as needed. Biometric/device unlock is an optional local gate separate from backend auth. Sign-out does not retain saved credentials. Lock/Switch account, Sign out, and Remove account remain distinct actions.
- **Backend contract scope:** research covers all surveyed RSS APIs, not only GReader/FreshRSS; stable article IDs are required. Full backend variants (FreshRSS extension/self-hosted) own all durable reader state server-side from the start. GReader is the split-store variant.
- **Stable article identity:** use a local UUIDv7 `ArticleId` as the stable surrogate row/state/export key, plus transactional unique `article_ref` bindings (canonical native ref, publisher stable ID when available, normalized permalink fallback within source scope). State lives under `ArticleId`; content updates never reset it; missing items are retained; ambiguous matches create a new article rather than fuzzy-merging. Cross-feed copies stay separate unless dedupe is explicitly designed later.
- **Backend errors:** closed 13-category semantic taxonomy (`unreachable`, `network_failure`, `unavailable`, `rate_limited`, `session_expired`, `unauthorized`, `unsupported`, `not_found`, `validation`, `storage_unavailable`, `cancelled`, `conflict`, `internal`). Errors carry no raw backend text; `validation` carries field ids only; `rate_limited` carries optional relative retry-after metadata; batch operations return per-target `OperationOutcome` rather than a `partial_failure` category.
- **GReader implementation:** keep the shared GReader adapter for Version 0 and keep `greader_api` isolated behind the runtime for now. Do not replace it just to add FreshRSS-specific fields; add a dedicated FreshRSS/extension adapter only if FreshRSS-specific behavior later requires it.
- **List filtering:** the Backend contract fixes list/filter/ordering semantics; Version 0 executes list views in the app-local SQLite store so GReader, local, offline, and future backends behave identically. Server-side query pushdown is an optional future performance capability with the same semantics.

Still open for discussion: the per-report open questions (list filtering and GReader strategy now recorded above; the backend contract draft is in `contracts/backend/design/`).
