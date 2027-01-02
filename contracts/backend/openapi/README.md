# CalmColumn HTTP backend wire contract

CalmColumn's own HTTP backend wire contract, authored in OpenAPI-compatible form.

It is the wire contract for backends that expose CalmColumn's HTTP backend, such as the [self-hosted server](../../../backends/implementations/self-hosted/server/README.md) and the [FreshRSS extension](../../../backends/implementations/freshrss/extension/README.md). The app's semantic behavior remains defined by the [Auth](../../../docs/foundations/technical/design/auth.md) and [Backend](../../../docs/foundations/technical/design/backend.md) docs; OpenAPI security schemes describe only the HTTP wire, not the app's auth flow.

- [openapi.yaml](openapi.yaml) — pre-release v1 contract revision 2: service and capability discovery, paginated subscriptions, view-filtered and sparse article summaries, bounded delta sync with explicit subscription and article-removal tombstones, content/state/preferences endpoints, explicit refresh (synchronous `200` outcome or asynchronous `202` job with status polling and failure paging), RFC 9457 problems, conditional ETags, and `Retry-After` signaling. Optional capability-gated slices cover counts, metrics, shared items, recommendations, rankings, event streaming/long-polling/SSE, webhook subscriptions, WebSub source metadata, and notification preferences.
- [conformance.md](conformance.md) — wire conformance cases for clients and servers.

OpenAPI `tags` and `x-tagGroups` order the core API before the optional capability-gated slices and webhooks. Keep detailed scope, conventions, errors, and implementation notes in this README and [conformance.md](conformance.md), not in the schema.

## Authoring rules

The OpenAPI document is standalone API documentation. Keep repository-specific language out of `openapi.yaml`.

- **Let the schema describe itself.** Express fields, types, required members, enums, defaults, limits, security, and status codes through OpenAPI structure. Do not restate them in prose; a description must add information the schema cannot express.
- **Describe consumption and behavior.** Write descriptions for clients and servers on the other side of the HTTP API: ordering and filtering guarantees, capability gating, side effects, idempotency and concurrency, retry and error semantics, cursor binding, and deletion/removal behavior. Do not write descriptions that only label an obvious field.
- **Keep `info.description` short.** Limit it to pre-release versioning and standalone API scope. Put the full reading guide, boundaries, capability registry, and HTTP behavior in this README.
- **Use HTTP API language only.** Do not mention repository constructs or documents in the schema: no slices, design docs, Auth/Backend contracts, Version 0, README/conformance references, or specific app-client behavior. Wire identifiers defined by the API (for example `CalmColumn-Signature` or `calmcolumn-backend`) remain as defined.
- **Organize for navigation.** Tag every operation and order `tags`/`x-tagGroups` from most important to least important: core reading resources first (articles, subscriptions, reader state, refresh, delta sync, preferences), then service discovery/capabilities, then optional capability groups, then webhook delivery detail last. Keep optional groups separated and do not rename `operationId`s or paths for documentation-only edits.
- **Document optional resources as optional capabilities.** Keep capability-gated groups clearly marked optional and do not describe them as required for core reading. Use realistic, schema-valid request/response examples where they clarify usage.
- **Regenerate and validate.** After editing run `contracts/backend/openapi/generate-rust-client.sh` and `python3 contracts/backend/openapi/validate.py`; never hand-edit files under `backends/http/src/generated/`.

## Versioning

The major version lives in the URL path (`/v1/...`). Version `1` is pre-release: breaking changes are allowed inside `/v1` until the first formal v1 release, matching the pre-release storage-migration rule. Once v1 is formally released, evolution within `/v1` is additive-only; the path major is the breaking-change boundary and capability flags handle optional features. Unknown response members, unknown capability ids, and unknown vendor error codes must be ignored by clients.

## Boundaries

- Authentication stays separate in the [Auth contract](../../auth/design/README.md). Data endpoints use the established bearer session and never expose credentials or login flows; the authenticated session defines the per-user scope.
- Responses carry opaque IDs and cursors, relative pagination links, and independent reader-state facets. They never carry unread, hidden, omitted, or total counts.
- Every error response is `application/problem+json` with a stable `type` and `code`. Core codes are closed; vendors may add dot-namespaced codes (`vendor.code`), and unknown codes map to `internal` in clients. Refresh failures use the same registry per source.
- Core read responses (`/subscriptions`, `/articles`, `/changes`, `/refresh`) never expose unread, hidden, omitted, or total counts. Optional capability-gated resources may expose counts, metrics, shared items, recommendations, rankings, events, webhooks, WebSub metadata, or notification preferences for other clients; the CalmColumn reader never consumes or displays them and they are never required for core reading.
- The FreshRSS extension read path covers service/capabilities, paginated subscriptions, view-filtered sparse article summaries, delta sync, conditional reads, and explicit synchronous refresh with idempotency. Article content, state writes, preferences, batch state, add/edit sources, OPML import/export, tags, explicit export, and migration remain deferred or Post-Version 0; the extension advertises those capabilities unavailable, and optional count/social/recommendation/event/notification slices are contract-defined but unavailable.

## Capability registry

`GET /capabilities` returns a map of capability ids to typed entries with a required `available` boolean. Unknown ids are ignored. When a capability is `false` or absent, clients hide or explain dependent affordances and equivalent operations return `unsupported`.

| Capability id | Meaning | FreshRSS extension |
| --- | --- | --- |
| `serverPreferences` | Preferences are backend-synced per user; false keeps preferences device-local per the Backend contract. | `false` |
| `deltaSync` | `GET /changes` tokens and bounded delta pages are available. | `true` |
| `readerViews` | `GET /articles` supports every reader view, not only `feed`. | `true` |
| `sparseFields` | `GET /articles` supports the `fields` projection. | `true` |
| `articleContent` | `GET /articles/{articleId}` content is available. | `false` |
| `readerStateWrites` | `GET`/`PATCH /articles/{articleId}/state` writes are available. | `false` |
| `preferences` | `GET`/`PUT`/`PATCH /preferences` and reset are available. | `false` |
| `batchState` | `PATCH /article-state` bulk updates are available. | `false` |
| `unreadCounts` | `GET /counts` unread/source count resources are available; never required for core reading. | `false` |
| `engagementMetrics` | `GET /metrics` backend engagement metrics are available. | `false` |
| `socialSharing` | `GET/POST/DELETE /shared-items` are available. | `false` |
| `recommendations` | `GET /recommendations` is available. | `false` |
| `ranking` | `GET /rankings` ranked article ordering is available. | `false` |
| `eventStream` | `GET /events` pages, long-polling, and SSE push are available. | `false` |
| `webhookSubscriptions` | `/event-subscriptions` CRUD and outbound signed webhooks are available. | `false` |
| `websub` | `Source.push` WebSub mode and source push metadata are meaningful. | `false` |
| `notifications` | `/notification-preferences` and server-side notification delivery channels are available. | `false` |
| `tags` | Tags/labels resources are available; endpoint shapes are reserved for the independent tags/labels slice. | `false` |

## Planned independent slices

These are separate additive capability-gated slices and do not change core list/read semantics:

- **Search:** full-text search, saved searches, and query syntax via an independent search endpoint; RFC 10008 `QUERY` remains an option for complex queries. No core endpoint gains search parameters.
- **Rules and filters:** feed-derived filtering/rules resources and subscription levels via separate capability-gated endpoints; existing `/articles` views stay fixed.
- **Tags and labels:** reserved independent slice under the `/tags` and `/labels` namespaces with the `tags` capability; no wire shape is invented yet because tags are removed from the initial design pending a research-backed direction. Servers that do not implement the slice advertise `tags: false` and return `unsupported` for the reserved namespaces.
- **Source management and OPML:** add/edit/remove/discover sources and OPML import/export via separate endpoints; Version 0 has no Add-source flow.
- **Account administration, export, and migration:** deletion/export/import/migration endpoints owned jointly with the Auth contract; no core data endpoint carries account lifecycle operations. Explicit export remains an independent slice.

Optional push resources are defined now: clients explicitly opt in to event pages/long-poll/SSE (`eventStream`), webhook subscriptions (`webhookSubscriptions`), WebSub source metadata (`websub`), or notification preferences (`notifications`). None implies automatic content refresh or reader-visible notifications for the CalmColumn app by default.

## HTTP behavior

- **Conditional reads:** GET collection and stable-resource responses carry a strong `ETag`; matching `If-None-Match` returns `304` with no body. Per-user responses remain `Cache-Control: no-store` and are not shared-cacheable.
- **Pagination:** subscriptions, articles, refresh-failure pages, and delta continuations use opaque cursors/tokens and relative `links.next`. Clients resolve links against the URL of the response that carried them, including a refresh job status link resolving to its failure page, and must not parse cursors or tokens. Cursors are bound to their query (view, source, showRead, fields); mixing a cursor with another query fails validation.
- **Delta sync:** omit `since` for a baseline token. Request streams with `types` (`subscriptions`, `content`, `state`) and page with `cursor` only; a final page returns `nextToken` instead of `links.next`. Repeating a continuation cursor returns the same page and next cursor/token without advancing server state. State changes never require fetching content. Expired or unknown tokens return `409` with `syncTokenExpired`, after which clients perform a full resync from list endpoints and obtain a fresh baseline. Service limits publish token and continuation retention.
- **Article removals:** `ContentChanges.removed` carries explicit article-removal tombstones (deletion, retraction, or removal by backend policy), never inferred from list pagination, view filtering, source failure, or a rolling feed window. Clients drop cached summary/content availability and hide removed articles from lists; durable local reader state may remain keyed by `articleId` and restore if the same stable ID later reappears. Removed articles are no longer served by `GET /articles/{articleId}` (`404 notFound`), and removal may arrive with no state event. Tombstones remain representable for at least the delta token retention window; an expired token falls back to a full resync whose list snapshot is authoritative for current availability. Backends without deletion knowledge must not fabricate removals from omission alone.
- **Refresh:** `sourceIds` batches are bounded by `maxRefreshSourceIds`. An optional `Idempotency-Key` stores the first outcome; matching retries replay it with `Idempotency-Replayed: true`, while a mismatched body returns `409 conflict`. Asynchronous servers return `202` with relative `Location` and `Retry-After`; clients reject cross-origin status links, honor `Retry-After` on `202` and running jobs, bound polling, and resolve completed job `links.next` against the job status URL to `/refresh/{jobId}/failures`.
- **Retry signaling:** `429` and `503` problems carry `Retry-After` and the matching `retryAfter` body member; adapters normalize the relative delay into error metadata. The CalmColumn app retries only an explicit user-initiated refresh while the total wait stays under a sub-5-second cutoff with bounded attempts, reusing the pending `Idempotency-Key`; it never shows a user-visible countdown.
- **Extensibility:** response schemas allow additive unknown members; capability and link maps accept unknown entries; request bodies allow `x-*` extension members where documented and reject unknown core members; vendor errors use dot-namespaced codes. Responses remain free of user-visible unread, hidden, omitted, or total counts.

## Rust client generation

The shared Rust wire client lives in [`backends/http`](../../../backends/http/README.md) (`calmcolumn-http`, `src/generated/`) and is generated from [openapi.yaml](openapi.yaml) with `oas3-gen 0.29.1`. Run from the repository root:

```sh
contracts/backend/openapi/generate-rust-client.sh
contracts/backend/openapi/generate-rust-client.sh --check
```

`--check` fails when the tracked generated files are stale and CI runs it. The generator is pinned with `cargo install oas3-gen --version 0.29.1 --locked`. Its post-processor works around `oas3-gen 0.29.1` serializing enum-array query parameters through its string-only comma-list alias instead of the typed separated list and routes problem parsing through the shared RFC 9457 fallback in `calmcolumn-http`. Adapters will depend on `calmcolumn-http` rather than generating or copying their own client; do not edit the generated files by hand.

## Schema validation

[validate.py](validate.py) validates the OpenAPI 3.1 document with `openapi-spec-validator` 0.9.0, loads it with `ruamel.yaml` strict duplicate-key rejection, validates every inline request/response example in `openapi.yaml` and the shared fixture in [fixtures/change-removed-subscription.json](fixtures/change-removed-subscription.json), and validates a JSONL response trace recorded by the extension integration test when `CALMCOLUMN_SCHEMA_TRACE` is set. Example and fixture validation use JSON Schema Draft 2020-12 through the standard Python `jsonschema`/`referencing` packages against the OpenAPI document's schemas, enforce the contract's `date-time`, `uri`, and `uri-reference` formats, and pin all validator dependencies in [requirements.txt](requirements.txt). Run it from the repository root:

```sh
python3 contracts/backend/openapi/validate.py
CALMCOLUMN_SCHEMA_TRACE=/tmp/calmcolumn-schema-trace.jsonl php backends/implementations/freshrss/extension/tests/integration/CalmColumnExtensionIntegrationTest.php
python3 contracts/backend/openapi/validate.py --trace /tmp/calmcolumn-schema-trace.jsonl
```

CI runs schema validation of the inline examples and shared fixture in the PHP extension job; the traced extension test runs alongside the FreshRSS extension implementation.
