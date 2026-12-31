# Backend contract

Language- and stack-neutral contract for the approved [Backend](../../../docs/foundations/technical/design/backend.md) doc. It defines the semantic boundary, records, operations, storage authority, errors, and conformance cases for reader data and capabilities. It does not define transport, protocols, wire formats, storage schemas, APIs, or UI copy.

- [Model](model.md) — records, operations, invariants, errors, authority, evolution, and variant mappings
- [Conformance](conformance.md) — cases every backend adapter must satisfy and coverage for the backend variants

## Boundary

The Backend contract is separate from the [Auth contract](../../auth/design/README.md). It consumes the established session from Auth and never handles credentials, sign-in, session renewal, or sign-out.

- **App/core** — renders UI and owns presentation, navigation, gestures, accessibility, copy, optimistic updates and rollback, per-user cache/offline queue, and interpretation of capabilities and error categories. Uses opaque handles only.
- **Backend adapter** — implements this contract for one backend. It consumes the established session or a provider-owned opaque data-only capability, translates reader data and capabilities into this contract, owns backend-specific data/identity/error mapping, and routes between backend-native and device-authoritative domains. It never handles credentials, sign-in, redirects, session cookies, auth operations, or sign-out.
- **Device-local storage** — per-user cache, offline queue, and durable reader/preference data for domains an adapter stores locally because the backend does not represent them. It is reached through this contract, not as a separate app seam; storage mechanics are implementation details.
- **Backend/remote/local service** — owns reader data for backend-authoritative domains. The fully local backend is a variant of the same contract, not a separate boundary.
- **Platform layer** — thin bridge from app/core to the adapter; contains no reader-data semantics.

The approved backend variants are covered by the same contract: GReader (Version 0; serves the FreshRSS over GReader representation through FreshRSS's standard API; further representations added after testing), FreshRSS extension-only backend (Version 0 auth and pre-release v1 read-only feed path through `freshrss-extension`), fully local (Version 0; `On this device`, provisional username-only local users, no Add source flow), and fully self-hosted (future). Other feed-reader APIs were surveyed to verify flexibility; they are not planned adapters. Detailed evidence is in [technical research](../../../docs/foundations/technical/research/README.md).

## Status

This contract elaborates the approved Backend doc for implementation. It stays semantic: no wire schema, protocol choice, storage schema, or stack decision is fixed here. Where a conformance case refers to behavior from the Backend doc, Auth doc, or design corpus, those documents remain authoritative for UX and copy.

Decisions applied from the research review include: stable opaque article identity with local binding and re-identification rules; user-visible counts prohibited while internal count storage/use is allowed; per-account local storage (implementation detail); explicit list/filter semantics with implementation execution location left to adapters/app/core; device-authoritative app-only domains for split-store GReader and backend-authoritative durable state for full backends; and the closed backend error taxonomy.
