# Otium HTTP backend wire contract

Otium's own HTTP backend wire contract, authored in OpenAPI-compatible form.

It is the wire contract for backends that expose Otium's HTTP backend, such as the [self-hosted server](../../../backends/implementations/self-hosted/server/README.md) and the [FreshRSS extension](../../../backends/implementations/freshrss/extension/README.md). The app's semantic behavior remains defined by the [Auth](../../../docs/foundations/technical/design/auth.md) and [Backend](../../../docs/foundations/technical/design/backend.md) docs; OpenAPI security schemes describe only the HTTP wire, not the app's auth flow.

- [openapi.yaml](openapi.yaml) — pre-release v1 read contract: service and capability discovery, subscriptions, cursor-paged article summaries, and explicit refresh or first-load initial snapshot (synchronous `200` outcome or asynchronous `202` job with status polling), with RFC 9457 problem responses.

## Versioning

The major version lives in the URL path (`/v1/...`). Version `1` is pre-release: breaking changes are allowed inside `/v1` until the first formal v1 release, matching the pre-release storage-migration rule. Once v1 is formally released, evolution within `/v1` is additive-only; the path major is the breaking-change boundary and capability flags handle optional features.

## Boundaries

- Authentication stays separate in the [Auth contract](../../auth/design/README.md). Data endpoints use the established bearer session and never expose credentials or login flows; the authenticated session defines the per-user scope.
- Responses carry opaque IDs and cursors, relative pagination links, and independent reader-state facets. They never carry unread, hidden, omitted, or total counts.
- Every error response is `application/problem+json` with a stable `type` and a closed `code` mapped to the Backend error categories; refresh failures use the same closed code registry per source.
- The current v1 subset is read-only for feed content plus explicit refresh (synchronous `200` outcome or asynchronous `202` job for first-load initial snapshot or explicit refresh). Refresh outcomes carry per-source failures; asynchronous jobs advertise their status address and polling delay through `Location` and `Retry-After`. Article content, state mutations, preferences, and delta resources remain additive future work.
