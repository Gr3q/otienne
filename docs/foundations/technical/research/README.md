# Implementation research notes

External findings, sources, and clearly marked explorations for backend, storage, wire-contract, concurrency, and platform decisions. Product and UX research lives in [product and UX research](../../../ethos/research.md), visual research in [visual research](../../visual/research.md), and experience/reading research in [experience research](../../../experience/research/README.md).

These are **external evidence and proposals, not approved design direction**. Canonical behavior lives in the approved [Auth](../design/auth.md) and [Backend](../design/backend.md) docs and the design corpus. Implementation comparisons, known limits, and implementation-specific future work live in implementation READMEs such as [apps/reader/README.md](../../../../apps/reader/README.md) and the backend READMEs. Each report lists its primary sources and flags unverified items.

## Reports

| Report | Covers |
| --- | --- |
| [Auth storage and device unlock](auth-storage-and-device-unlock.md) | OS secure stores, Rust/Tauri options, credential vaults, biometric device gates, fallback when no OS store exists |
| [GReader and FreshRSS](greader-and-freshrss.md) | FreshRSS GReader API behavior, identity limits, state support, `greader_api` audit, conformance quirks |
| [GReader-compatible services](greader-compatible-services.md) | Cross-server GReader API survey, backend-boundary proposal, profile-specific behavior vs generic normalization |
| [Reader API survey](reader-api-survey.md) | Miniflux, TT-RSS, Nextcloud News, CommaFeed, Feedbin, Feedly, Inoreader, NewsBlur, The Old Reader, Fever, GReader lineage |
| [Feed standards and identity](feed-standards-and-identity.md) | RSS/Atom/JSON Feed/OPML, stable item identity, content model, conditional fetching |
| [Reading state and external content](../../../experience/research/reading-state-and-external-content.md) | Browser/WebView lifecycle and geometry signals, reading speed/dwell evidence, content classes and candidate links, fit/short/long completion heuristics, external/media flows, Read in CalmColumn extraction feasibility |
| [Local storage architecture](local-storage-architecture.md) | SQLite/Rust findings, schema patterns, outbox/offline sync, migrations, storage ownership models |
| [HTTP wire contract](http-wire-contract.md) | OpenAPI 3.2/3.1 subset, HTTP semantics, sync/delta patterns, resource model, versioning, errors |
| [API design philosophy and HTTP API best practices](api-design-philosophy.md) | Extensibility vs flexibility, open/closed schemas and unknown fields, HTTP semantics, idempotency, conditional requests, sync tokens/tombstones, webhooks, API evolution/governance |
| [Backend contract architecture](backend-contract-architecture.md) | Domain modeling, capability/contract surface, authority matrix, conformance and evolution strategy |
| [Rust deadlock prevention and Surelock](concurrency-deadlock-prevention.md) | Coffman conditions, Surelock 0.3.1 mechanisms/async/caveats, applicability and trigger conditions |
| [Native OAuth/OIDC bridge](native-oauth-oidc-bridge.md) | RFC 8252/7636/6749/9700 native app rules, Immich/OpenCloud/Nextcloud/Home Assistant/Jellyfin reference patterns, FreshRSS OIDC/auth-mode and extension API facts, possible reusable OAuth boundary for a future OAuth-compatible backend |

## Topic summaries

| Summary | Covers |
| --- | --- |
| [Backend, auth, and protocol research](backend-and-auth.md) | FreshRSS access modes, other self-hosted backends, `greader_api` adoption, GReader-compatible service landscape, Auth/HTTP wire-contract boundary |
| [Concurrency and deadlock prevention](concurrency-and-surelock.md) | Surelock applicability and when to re-evaluate |
| [Engineering and platform](engineering-and-platform.md) | Technical ethos sources, implementation stack/tooling evidence, Android build/signing, runtime validation, localization, history/back navigation, client gesture utilities |
