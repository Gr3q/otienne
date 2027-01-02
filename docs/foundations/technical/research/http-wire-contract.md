> **Status:** Research report (2026-12-29) — cited evidence and proposals, not approved design direction. See [README](README.md) for the research index and the approved [Auth](../design/auth.md) / [Backend](../design/backend.md) docs for canonical behavior; implementation contract notes live in [the OpenAPI contract README](../../../../contracts/backend/openapi/README.md). Where a proposal conflicts with approved docs, the docs win.

# HTTP backend wire contract — research

**Date:** 2026-12-29 · **Deliverable type:** external research and proposals

**Scope.** Research for an CalmColumn **HTTP backend wire contract**, OpenAPI 3.2-compatible, intended for a future **fully self-hosted server**
and optionally the **FreshRSS extension** backend. It treats the approved
Backend (`docs/foundations/technical/design/backend.md`) and
Auth (`docs/foundations/technical/design/auth.md`) docs as design constraints:
the contract describes the HTTP wire only; authentication and session lifecycle remain governed by the
Auth doc, and app-facing semantics remain governed by the Backend doc. Implementation notes live in [the OpenAPI contract README](../../../../contracts/backend/openapi/README.md).

**Labeling convention.**

- **[Fact]** — observed, from a source read on 2026-12-29 (URL cited inline).
- **[Recommendation]** — our judgment, grounded in cited evidence.
- **[Proposal]** — unvalidated design suggestion for CalmColumn; needs review before adoption.

---

## 1. Summary

- **OpenAPI 3.2.x** (released September 2025) is a fully backward-compatible minor revision of 3.1 that
  adds streaming media types (`itemSchema`, SSE), hierarchical/multi-purpose tags, OAuth device flow,
  a root `$self` URI, and the HTTP `QUERY` method — now published as RFC 10008. Tooling support is
  real but uneven: Swagger's suite, Redocly and others ship 3.2; OpenAPI Generator's underlying parser
  was still catching up in early 2026. **Recommendation:** author the contract now, but in a
  3.1-compatible subset (optionally using 3.2-only features later once the toolchain is confirmed).
- **HTTP gives most of the contract for free:** safe/idempotent method properties, conditional requests
  (`ETag`/`If-Match`/`If-None-Match`), caching directives, `Retry-After`, and RFC 9457 Problem Details
  for structured errors. Use Problem Details as the single error envelope with stable problem
  `type` URIs (`urn:calmcolumn:problem:<slug>`) for core failure classes and documented extension
  members (`fields`, `retryAfter`), without a parallel error-code taxonomy.
- **For sync/offline mobile clients, the strongest validated patterns are:** opaque cursor pagination
  (AIP-158, Stripe), per-collection opaque change/state tokens with bounded delta responses and an
  explicit "cannot calculate changes → full resync" rule (JMAP RFC 8620, OData delta, CalDAV RFC 6578,
  Matrix `/sync`), idempotent mutations with optional `Idempotency-Key` headers for offline queue replay
  (Stripe; IETF draft still active, not an RFC), and transaction IDs for client-generated writes
  (Matrix `txnId`).
- **Protocol lessons converge:** independent per-item state marks (Google Reader `edit-tag`),
  cursor/watermark pagination instead of offsets, capability/version discovery endpoints
  (Matrix `/versions`, JMAP session, OData `$metadata`), and — from Fever's MD5 "api key" — avoid
  auth cleverness in the data API entirely (auth lives in the Auth doc).
- **Proposed resource model (proposal, §6):** a small REST surface — service/capabilities metadata,
  subscriptions, articles, per-article reader state with independent fields, an explicit-refresh
  job, plus a `/changes` delta endpoint with opaque tokens and tombstones; server-synced
  preferences are deferred until a backend implements them;
  all scoped per signed-in user, opaque IDs, no user-visible unread counts anywhere (internal storage/use is permitted).

---

## 2. OpenAPI 3.2.x findings

### 2.1 Version status and content [Facts]

- **OpenAPI v3.2.0 was released September 2025** ([announcement](https://openapis.org/blog/2025/09/23/announcing-openapi-v3-2/);
  [openapi.tools](https://openapi.tools/collections/openapi-v3-2-early-adopters) describes it as
  "the latest version of the OpenAPI Specification, released September 2025"). Latest line: 3.2.x.
- Redocly describes 3.2 as "a fully backward-compatible revision" following 3.1
  ([Redocly blog, 2026-03-11](https://redocly.com/blog/openapi-3-2)). The spec's own versioning text
  says deprecated elements are expected to remain until the next major version
  ([OAS 3.2.0, Versions](https://spec.openapis.org/oas/v3.2.0)).
- Verified additions/relevant objects in [OAS 3.2.0](https://spec.openapis.org/oas/v3.2.0):
  - **QUERY method support**: Path Item gains a `query` field, "as defined in the most recent IETF
    draft … or its RFC successor". QUERY itself was published as **RFC 10008** (May 2025): a safe,
    idempotent method with a request body ([datatracker](https://datatracker.ietf.org/doc/rfc10008/)).
  - **Streaming/sequential media types**: Media Type Object gains `itemSchema` (and `itemEncoding`)
    describing each item of a sequential media type; the spec includes Server-Sent Events
    (`text/event-stream`) guidance.
  - **Tag Object rework**: tags gain `summary`, `parent`, and a machine-readable `kind`
    (`nav`, `badge`, `audience`, …; values tracked in an official registry); parent/child tag cycles
    are prohibited. This suits grouping operations (data / sync / preferences) semantically.
  - **OAuth flows**: a `deviceAuthorization` flow object for OAuth Device Authorization Grant.
  - **Root `$self`**: self-assigned URI of the document, also serving as its base URI (RFC 3986 §5.1.1).
  - **Media Type Registry**: OAS media types tracked by the OpenAPI Initiative.
- Features from 3.1 that remain relevant and verified present: `info.summary`
  (short, human-readable API summary), `components.pathItems` (reusable Path Items for
  callbacks/webhooks), `openapi` as the REQUIRED version string, and the rule that at least one of
  `components`, `paths`, or `webhooks` must be present. The **Security Scheme** set (apiKey, http,
  oauth2, openIdConnect, mutualTLS) is unchanged; specification extensions (`x-*`) are permitted on
  objects ("MAY be extended with Specification Extensions").

### 2.2 Authoring best practices (grounded in the above)

- **[Recommendation]** Keep the document self-describing and machine-checkable: set `openapi: 3.2.0`
  (or 3.1.x if we choose the subset), `info.title`/`info.version`/`info.summary`, and pinned
  `servers` entries. Use `$self` once the document has a canonical home URL.
- **[Recommendation]** Require unique, stable `operationId`s (tooling generates client code from them);
  use the reworked Tag hierarchy (`kind: nav` for navigation grouping) to organize operations;
  prefer `examples` with realistic feed-reader payloads (article, state patch, problem response) —
  examples are the cheapest conformance documentation we can ship.
- **[Recommendation]** Model polymorphism (e.g., change-event variants) with `oneOf` +
  `discriminator` rather than loose unions; register reusable schemas under `components` and reuse
  Path Items via `components.pathItems` when callbacks are ever needed.
- **[Recommendation]** Keep contract-local metadata out of payloads; capability ids and RFC 9457
  `type` URIs are the machine-readable registries, and semantic names stay additive.
- **[Fact]** `webhooks` (3.1-style root map) remains available. CalmColumn has **no notifications
  of any kind** (design corpus); the pre-release contract does not define webhook, event-stream,
  WebSub, or notification resources. Those optional surfaces are deferred and would be added later
  only as specified additive capability-gated slices.

### 2.3 Tooling/version support caveats [Facts]

- **Swagger**: "OpenAPI 3.2.0 support added across Swagger UI, Swagger Client, Swagger Editor, and
  ApiDOM"; SmartBear commercial tools also support 3.2
  ([Swagger blog](https://swagger.io/blog/swagger-launches-support-for-openapi-3-2-0/)).
- **Redocly** shipped 3.2 support (blog dated 2026-03-11, above).
- **openapi.tools** maintains an "OpenAPI v3.2 Early Adopters" collection of tools with support.
- **OpenAPI Generator**: as of a 2026-01-18 issue comment, it parses documents through
  `swagger-parser`, which "does not yet support openapi 3.2.0"
  ([openapi-generator #22728](https://github.com/OpenAPITools/openapi-generator/issues/22728));
  parser-side tracking with partial work existed since 2025-11-13
  ([swagger-parser #2248](https://github.com/swagger-api/swagger-parser/issues/2248)). Treat Rust/TS
  code generation from 3.2 documents as **not yet dependable**.
- **[Recommendation]** Given the Rust backend + TypeScript client, pin the OAS version in CI
  (lint the document), and author in the 3.1-compatible subset; adopt 3.2-only features (tag
  hierarchy/kind, QUERY operation) only after the generator/parser we actually use confirm support.

---

## 3. HTTP semantics findings

All verified in **RFC 9110** (HTTP Semantics), **RFC 9111** (Caching), **RFC 9457**, **RFC 6585**,
**RFC 8288**, **RFC 5789**, **RFC 4918**, **RFC 10008**.

- **Method properties** [Facts]
  - *Safe* = "essentially read-only" (GET, HEAD, OPTIONS, TRACE) — RFC 9110
    [§9.2.1](https://www.rfc-editor.org/rfc/rfc9110#section-9.2.1).
  - *Idempotent* = "PUT, DELETE, and safe request methods"; POST is not; PATCH is not listed —
    RFC 9110 [§9.2.2](https://www.rfc-editor.org/rfc/rfc9110#section-9.2.2).
  - **[Recommendation]** Design so every state mutation is *semantically* idempotent (full-intent
    writes, stable identifiers, append-only change IDs) — then network retries are safe without
    extra machinery. This is also exactly what the Backend doc requires ("Server-side writes safe
    for repeated updates/offline replay").
- **Conditional requests / optimistic concurrency** [Facts]
  - `ETag` + `If-Match` makes a request conditional on the current representation matching an entity
    tag; intended to prevent mid-air collisions — RFC 9110
    [§13.1.1](https://www.rfc-editor.org/rfc/rfc9110#section-13.1.1), [§13](https://www.rfc-editor.org/rfc/rfc9110#section-13).
  - `If-None-Match` powers conditional GETs (304 Not Modified); evaluation order §13.2.
  - **412 Precondition Failed** ([§15.5.13](https://www.rfc-editor.org/rfc/rfc9110#section-15.5.13))
    reports failed preconditions; **409 Conflict** ([§15.5.10](https://www.rfc-editor.org/rfc/rfc9110#section-15.5.10))
    reports a request that conflicts with resource state; **428 Precondition Required** (RFC 6585
    [§3](https://www.rfc-editor.org/rfc/rfc6585#section-3)) lets a server *demand* preconditions.
  - **[Recommendation]** Use strong `ETag`s on mutable state resources. Make `If-Match` optional:
    default write semantics are per-field last-intent-wins (offline-friendly), with `If-Match`
    available where a stale-write would destroy data; a precondition mismatch returns `412
    Precondition Failed`, not `409 Conflict`.
- **PATCH** [Fact] RFC 5789 defines partial modification through a "patch document" media type
  ([§2](https://www.rfc-editor.org/rfc/rfc5789#section-2)). **[Recommendation]** JSON Merge Patch
  (RFC 7386) semantics for partial state updates (send only changed fields; absent = unchanged) —
  simple, diff-friendly, and replay-safe when writes carry full field intents.
  *(RFC 7386 cited by title; content not re-read this session.)*
- **Status codes & retry** [Facts]
  - **429 Too Many Requests** (RFC 6585 [§4](https://www.rfc-editor.org/rfc/rfc6585#section-4)):
    SHOULD explain the condition and MAY include `Retry-After`.
  - **Retry-After** (RFC 9110 [§10.2.3](https://www.rfc-editor.org/rfc/rfc9110#section-10.2.3)).
  - 201+`Location` for created resources; 204 for quiet successes; 304 for cached reads.
  - **[Recommendation]** Client retry policy: retry idempotent writes on connection/5xx with
    exponential backoff + jitter, honoring `Retry-After` on 429/503.
- **Rate limit headers** [Fact] `RateLimit` + `RateLimit-Policy` are defined in an **active IETF
  draft** ([draft-ietf-httpapi-ratelimit-headers-12](https://www.ietf.org/archive/id/draft-ietf-httpapi-ratelimit-headers-12.txt),
  2026-11-20, expires 2027-05-24) — **not an RFC**. **[Recommendation]** Return 429 + `Retry-After`
  (standardized), expose quota detail in Problem Details `extensions` instead of the draft headers.
- **Content negotiation** [Fact] RFC 9110 §12 (proactive via `Accept`; `Vary` §12.5.5).
  **[Recommendation]** Keep the contract single-representation JSON; do not build negotiation
  branches. Exceptions where negotiation is natural: article content (`text/html` original vs
  processed), and OPML export (`application/xml`… or a distinct endpoint).
- **Caching** [Fact] RFC 9111 `Cache-Control` ([§5.2](https://www.rfc-editor.org/rfc/rfc9111#section-5.2)):
  `max-age`, `no-cache`, `no-store`, `must-revalidate`, etc.
  **[Recommendation]** Article content and enclosures: `ETag` + explicit freshness, safe to cache;
  user state/preferences: `no-store` (or `no-cache`) — sync correctness beats bandwidth.
- **Link header** [Fact] RFC 8288 §3.4–3.5 defines `Link: <…>; rel="next"` etc.
  **[Recommendation]** Put pagination cursors in the response body (`links.next`), as Stripe and
  JSON:API do; optionally mirror `Link` headers. Body links survive proxies and are easier to type.
- **QUERY** [Fact] RFC 10008 defines a safe, idempotent method with a request body — attractive for
  future complex search/filter requests. Caveat: young method; intermediaries/most frameworks treat
  unknown methods poorly. **[Recommendation]** Use `GET` with query parameters now; note QUERY as a
  forward-compatible option for future saved-search/filter work.
- **Error format: RFC 9457 Problem Details** [Facts]
  - Media type `application/problem+json`; `type` (URI, default `about:blank`) §3.1.1; `status`
    (advisory) §3.1.2; `title` (stable, localizable) §3.1.3; `detail`, `instance`; **§3.2 Extension
    Members** allow additional fields ([RFC 9457](https://www.rfc-editor.org/rfc/rfc9457)).
  - JSON:API independently defines an `errors` array with per-error `status`/`source`/`detail`
    ([JSON:API 1.1](https://jsonapi.org/format/1.1/)) — an alternative envelope.
  - **[Recommendation]** Adopt RFC 9457 natively ("OpenAPI errors" = RFC 9457 documented per
    operation + shared components), with stable `type` URIs from one namespace
    (`urn:calmcolumn:problem:<slug>`), required `title`/`status`, and documented extension members
    `retryAfter` and `fields` (no parallel `code` taxonomy). Unknown problem types fall back by HTTP
    status class. This maps 1:1 to the corpus requirement of *plain-language, structured error
    categories* (Auth doc error categories; Backend doc "structured errors for plain-language UI").
    JSON:API would add envelope overhead without benefit since we don't need its
    relationship-linkage machinery.

---

## 4. Sync & mutation patterns (mobile/offline clients)

### 4.1 Pagination [Facts]

- **Opaque page tokens**: AIP-158 requires page tokens to be "opaque (but URL-safe) strings" that
  clients cannot parse, so pagination internals stay changeable
  ([AIP-158](https://google.aip.dev/158)).
- **Stripe** uses object-ID cursor pairs (`starting_after`) plus `has_more`
  ([Stripe API pagination](https://docs.stripe.com/api/pagination)).
- **GitHub** REST uses page numbers with `per_page` + `Link` response headers
  ([GitHub pagination](https://docs.github.com/en/rest/using-the-rest-api/using-pagination-in-the-rest-api)).
- **Miniflux** exposes entry-list filters `status`, `offset`, `limit`, `order`, `direction`,
  and `before`/`after` cursor-ish parameters
  ([Miniflux REST API](https://docs.miniflux.app/en/latest/api.html); verified in the rendered
  docs and its documentation repo).
- **[Recommendation]** Keyset/cursor pagination only (no bare offsets): `?limit=&cursor=` where the
  cursor encodes `(sortKey, uniqueId)` — e.g. `(publishedAt, articleId)` — so insertions never
  shift pages. Never expose sort internals; newest-first with a stable tiebreaker.

### 4.2 Delta/change feeds and state tokens [Facts]

- **JMAP (RFC 8620)** — purpose-built for mobile sync ([RFC 8620](https://www.rfc-editor.org/rfc/rfc8620)):
  - A per-datatype **state string** represents "the state of all objects of this type in the
    account"; `/changes` returns `created/updated/destroyed` since a state, bounded by
    `maxChanges` (server MAY return fewer).
  - `/set` accepts **`ifInState`**: if supplied and it doesn't match the current state, the whole
    update aborts with `stateMismatch`.
  - If the server cannot compute an intermediate delta it **MUST** return `cannotCalculateChanges`,
    and "the client MUST invalidate its … state" (full resync).
  - Capability discovery via the **session resource** (§2, incl. autodiscovery §2.2 and vendor
    extensions §1.8); batched method invocations in one request (§3); push exists (§7) but is
    optional.
- **OData 4.01**: `$batch` requests ([§11.7](https://docs.oasis-open.org/odata/odata/v4.01/odata-v4.01-part1-protocol.html))
  group requests into atomic *changesets* with `Content-ID` request identifiers, plus asynchronous
  batch (§11.7.7.6); delta payloads (§10.17) driven by `$deltatoken` continuation URLs; data
  modification conflicts handled with ETags (§11.4.1.1); `Prefer: return=minimal` for quiet updates
  (§8.2.8.7 ff.).
- **CalDAV/WebDAV sync**: RFC 6578 defines the `DAV:sync-collection` REPORT with an opaque
  `DAV:sync-token` property for efficient collection synchronization
  ([RFC 6578](https://www.rfc-editor.org/rfc/rfc6578)); RFC 4918 §11.1 defines **207 Multi-Status**
  for per-resource results ([RFC 4918](https://www.rfc-editor.org/rfc/rfc4918#section-11.1)).
- **Matrix** client-server API: `GET /_matrix/client/versions` advertises supported spec versions
  (and unstable features exist as negotiation); `/sync` is cursor-based with `since` → `next_batch`
  (initial vs incremental); client-generated events use a client-supplied **`txnId`** in the PUT
  path so retries are deduplicated; rate limiting returns `M_LIMIT_EXCEEDED` with
  `retry_after_ms` (marked deprecated in favor of the standard header)
  ([Matrix C-S API](https://spec.matrix.org/latest/client-server-api/)).
- **[Recommendation]** Adopt a JMAP/RFC 6578-shaped model: opaque **sync tokens**, bounded delta
  responses, and an explicit resync rule when the token is unrecognized. Keep content deltas and
  state deltas clearly separated so "sync" can reconcile state **without fetching new articles**
  (corpus rule: sync never fetches/inserts articles; refresh is explicit).

### 4.3 Idempotency keys, batch, partial success [Facts]

- **Stripe Idempotency-Key**: retries with the same key return the *saved* response (including 500s);
  results are not saved when validation fails or a concurrent request with the same key is still
  executing ([Stripe idempotent requests](https://docs.stripe.com/api/idempotent_requests)).
- **IETF Idempotency-Key**: `draft-ietf-httpapi-idempotency-key-header-09` (2026-11-21, expires
  2027-05-25; Standards Track) defines making POST/PATCH "fault-tolerant"
  ([draft text](https://www.ietf.org/archive/id/draft-ietf-httpapi-idempotency-key-header-09.txt)).
  **Status: active draft, not an RFC** (it has progressed through WG to IESG evaluation per its
  datatracker writeups).
- **Partial success** options: OData changesets are atomic-within-changeset; WebDAV's 207
  Multi-Status is WebDAV-scoped; JSON:API 1.1 defines **no batch operations** in its core — its
  extensions/profiles mechanism is the designated growth path
  ([JSON:API extensions](https://jsonapi.org/extensions/)).
- **[Recommendation]** For bulk article-state updates (offline queue replay of N toggles), prefer a
  `PATCH` on a state-collection resource carrying an array of per-item intents, returning **200**
  with per-item `{id, status | problem}` results (JSON, typed, easy in OpenAPI) rather than 207
  Multi-Status (WebDAV-flavored) or multipart batches (OData-style; awkward for JSON tooling).
- **[Recommendation]** Accept an optional `Idempotency-Key` header on all non-idempotent-shaped
  operations (bulk state PATCH, feed add/import) with Stripe-like semantics: first-wins saved
  response, short retention documented in the contract. Even with semantically idempotent writes,
  the key makes "same intent replayed" unambiguous.

### 4.4 Versioning & negotiation [Facts → Recommendations in §7]

- **GitHub**: date-based `X-GitHub-Api-Version` header per request; requests without it get the
  default ([GitHub API versions](https://docs.github.com/en/rest/about-the-rest-api/api-versions)).
- **Stripe**: account-pinned versions via `Stripe-Version`; monthly releases are safely upgradeable;
  major releases can require code changes ([Stripe versioning](https://docs.stripe.com/api/versioning)).
- **Google AIP-180**: clients "must be able to work against newer servers (with the same major
  version number)" ([AIP-180](https://google.aip.dev/180)).
- **Capability discovery precedents** [Facts]: Matrix `/_matrix/client/versions`; JMAP session
  resource capabilities; OData `$metadata` CSDL; FreshRSS GReader exposes version-ish info in its
  `user-info` (per FreshRSS docs page).
- **[Recommendation]** Major version in the path (`/v1/…`) for cacheability and debuggability +
  additive-only evolution within a major + explicit `capabilities` metadata object (typed flags
  from the Backend doc: server preference sync, feed options, filtering, etc.). Header-only version
  pinning (GitHub/Stripe) optimizes for huge multi-tenant APIs; CalmColumn servers are small,
  self-hosted, and benefit from URL-visible majors.

---

## 5. Protocol lessons for a feed-reader sync contract

| Protocol / API | What it does | Lessons for CalmColumn |
| --- | --- | --- |
| **Google Reader API** (unofficial spec; implemented by FreshRSS) | Feed/item reads, tag-state edits, stream pagination | Per-item independent state marks map directly to CalmColumn's independent read/star/dismiss/later states; write requests use a short-lived POST `token`; endpoints like `subscription/list`, `tag/list`, `unread-count` exist, auth via `Authorization: GoogleLogin auth=<user>/<token>` ([FreshRSS GReader docs](https://freshrss.github.io/FreshRSS/en/developers/06_GoogleReader_API.html)). Its "mark all read until timestamp" semantics are a known sync hazard — avoid timestamp-bulk semantics in our contract. Exposes unread counts; internal use is allowed, but our user-facing contract must **not** expose or display them. |
| **Fever API** | Simple JSON feed API | Verified in FreshRSS's Fever docs: `api_key` is the **MD5 of `username:password`**; state via `mark=item&as=read\|unread\|saved\|unsaved`; bulk read via `mark=feed|group&as=read&before=<unix timestamp of client's last items request>`; lists unread/saved item IDs as CSVs ([FreshRSS Fever docs](https://freshrss.github.io/FreshRSS/en/developers/06_Fever_API.html)). Lessons: keep auth out of the data API (Auth doc owns it); CSV/ID-dump responses don't scale; "before timestamp" bulk marks create clock/ordering ambiguity. |
| **Miniflux REST API** | Plain REST, JSON, token auth | Per-application API keys preferred (`X-Auth-Token`), `/v1/me` profile, entry lists filtered by `status/order/direction/before/after` ([Miniflux API docs](https://miniflux.app/docs/api.html), [docs repo](https://github.com/miniflux/documentation)). Lesson: small, boring, typed REST is enough for a full reader. (Batch status-update endpoint specifics could not be re-verified this session.) |
| **FreshRSS extension API** (ClientAuth bridge and future CalmColumn FreshRSS extension) | Generic bridge endpoints plus future full CalmColumn HTTP backend endpoints added by PHP extensions | Any extension endpoint must enforce FreshRSS access rules itself and keep FreshRSS auth inside the FreshRSS auth provider. Lesson for the contract: endpoints must be **namespaced and self-contained**, reusable by both the self-hosted server and the extension without assuming the host's auth. |
| **JSON:API 1.1** | Resource/relationship conventions | Verified: document structure, compound documents, sparse fieldsets, pagination links, errors array, `meta`, profiles/extensions ([spec](https://jsonapi.org/format/1.1/)). Lessons: take the document discipline (single top-level shape, `meta` for non-standard info, links for pagination) but skip relationship `included` machinery — our data is list-shaped, not graph-shaped. Errors: prefer RFC 9457. |
| **OData 4.01** | Metadata-driven REST + delta + batch | Verified: `$metadata` discovery, `$batch`/changesets (§11.7), delta payloads + `$deltatoken` (§10.17), ETag conflict rules (§11.4.1.1), `Prefer: return=minimal` ([spec](https://docs.oasis-open.org/odata/odata/v4.01/odata-v4.01-part1-protocol.html)). Lessons: delta-token continuation and "server may return fewer changes" are proven; metadata-driven clients are powerful but the full OData surface is overkill; adopt *patterns*, not the protocol. |
| **JMAP (RFC 8620)** | Mobile-first sync protocol | Verified: per-type state strings, `/changes` with `maxChanges`, `ifInState` optimistic writes, `cannotCalculateChanges` → resync, session-resource capability discovery, batched invocations ([spec](https://www.rfc-editor.org/rfc/rfc8620)). Lessons: closest match to our sync problem. We keep REST shapes but copy its *sync semantics* (state tokens, bounded deltas, resync rule, optimistic `ifInState`-style guards where needed). |
| **WebDAV / CalDAV** | Collections + sync | Verified: RFC 6578 `sync-collection` + `DAV:sync-token`; RFC 4918 §11.1 207 Multi-Status. Lessons: opaque sync tokens with server-chosen truncation are standard practice; 207 is a DAV idiom, not a general-REST idiom. |
| **GitHub REST** | Practical REST at scale | Verified: conditional-request guidance ("Use conditional requests"), pagination via `Link` + `per_page`, date-based version header ([best practices](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api), [versions](https://docs.github.com/en/rest/about-the-rest-api/api-versions)). Lessons: conditional GETs for cheap cache validation; document rate-limit handling as a first-class section. |
| **Stripe** | Payments REST, offline-tolerant clients | Verified: `Idempotency-Key` saved-response semantics, cursor pagination with `has_more`, expandable/partial resource fetches, pinned API versions ([idempotency](https://docs.stripe.com/api/idempotent_requests), [pagination](https://docs.stripe.com/api/pagination), [versioning](https://docs.stripe.com/api/versioning)). Lessons: idempotency semantics must define *what is saved and for how long*; "forward-compatible additions" philosophy fits our additive-evolution rule. |
| **Matrix C-S API** | Sync + offline device sync | Verified: `/versions` negotiation, `/sync` since/next_batch, PUT-with-`txnId` dedup, rate-limit errcode + `retry_after_ms` ([spec](https://spec.matrix.org/latest/client-server-api/)). Lessons: `txnId`-style client-generated write IDs are the cleanest offline-replay dedup; long-poll `/sync` exists but push-style sync conflicts with CalmColumn's no-automation/no-notification rules — client pull only. |
| **ActivityPub / WebSub** | Federated social / push | Not studied further: federation and push models don't fit the initial design (privacy, no-notifications, pull-only). [Flag: unexamined, deliberately out of scope.] |

---

## 6. Proposed resource & operation model

> **[Proposal]** — sketch of endpoint/resource concepts and sync semantics for discussion.
> Not an OpenAPI document yet; behavior boundaries come from the approved Backend/Auth docs.
> Design constraints enforced by the corpus: per-user scoping; **no user-visible unread counts** (internal storage permitted); state
> independence (dismissed ≠ read ≠ starred ≠ later; progress separate); explicit refresh only;
> opaque handles; offline replay idempotence; capability-driven degradation.

### 6.1 Principles

1. **Two planes, cleanly separated**: *metadata/discovery* (what can this server do) and *data*
   (subscriptions, articles, state). Auth is a third plane and stays in the Auth doc;
   the wire contract only describes its HTTP trace (bearer tokens).
2. **Everything user-scoped**: paths carry no user IDs; the authenticated session establishes the
   per-user scope (Backend doc: "All operations are scoped to the signed-in user").
3. **Opaque IDs**: server-assigned URL-safe opaque strings (AIP-158 opacity rationale applies to
   IDs too). Article identity is stable across refreshes/updates (Backend doc requirement).
4. **Independent state fields**: one reader-state resource per article with independent fields —
   never a derived single status. This encodes "state independence" and makes conflicts per-field.
5. **Reads are cheap and cacheable; writes are full-intent and idempotent.**

### 6.2 Metadata & discovery

- `GET /service` — service identity, contract major/revision, implementation info, limits
  (page sizes, refresh batch size, sync/token and idempotency retention), and deprecation flag.
  Responses are server-wide and identical for all callers. (Precedents: Matrix `/versions`; JMAP session.)
- `GET /capabilities` — unauthenticated (`security: []`), server-wide additive capability map,
  identical for all callers. One flag covers one feature; unknown ids are ignored; gated operations
  return `404` with problem type `urn:calmcolumn:problem:unsupported-capability` when unavailable.
  No capability introduces user-visible counts or backend-specific UI.
- Limits publish sync-token and idempotency retention windows so clients can reason about resyncs
  and replay expiry.

### 6.3 Subscriptions & articles (read-mostly initial scope)

- `GET /v1/subscriptions` — user's source feeds with card/source-view metadata (name, favicon/site
  URL, settings summary). Future add/edit/remove:
  - `POST /v1/subscriptions` (address → candidates/preview flow per Backend doc; duplication
    detection server-side), `PATCH /v1/subscriptions/{id}` (names, include-in-feed, First-X
    override, mute/fetch settings), `DELETE /v1/subscriptions/{id}`.
- `GET /v1/articles` — the single list engine. Composable filters combine with AND: `sourceId`,
  `readingState` (comma-separated list; any listed value matches; absent = any state), and explicit
  booleans `readLater`, `starred`, `dismissed` (absent = unconstrained; true/false filters that
  value). No `view` or `showRead` screen taxonomy on the wire; clients assemble Feed, Later,
  Favourites, Dismissed, and Source views from filters and local controls. Default returns all currently available
  articles; `sort` selects `publishedAt` (default), `readLaterAt`, `lastReadAt`, or `dismissedAt`,
  `order` selects `asc`/`desc` (default `desc`), missing timestamps sort last, and ties resolve by
  ascending `articleId`; pagination uses `limit`, `cursor`, and optional `fields`, with cursors
  binding the full query including filters, sorting, and fields.
  Client-owned view controls (Include in Feed, Show read, and First-X per source) are applied by
  clients over fetched or cached article data; `/articles` exposes generic filters and sorting,
  not view-specific rules or limits. Article state exposes `readLaterAt` and `lastReadAt` so clients
  can reproduce Later ordering locally.
- `GET /v1/articles/{id}` — full content: processed content, outline headings, footnote targets,
  word count/read-time only when derivable from available content (omitted otherwise), original
  link, enclosures.
- Attachments/media: **[Proposal]** enclosures as first-class URLs (absolute, cacheable, `ETag`),
  with an optional server media-proxy capability (`mediaProxy`) for privacy-conscious servers.
- Search/filters: **future**; GET filters first, QUERY (RFC 10008) noted as forward-compatible.

### 6.4 Reader state (the core)

- `GET /v1/articles/{id}/state` → `{ articleId, reading: "unread"|"inProgress"|"read", progress:
  {…}|null, starred: bool, readLater: bool, dismissed: {at}|null, etag, changedAt }` — **[Proposal]**
  all five aspects independent; transitions follow the corpus (unread → in progress → read;
  dismissal clears nothing else).
- `PATCH /v1/articles/{id}/state` — JSON Merge Patch semantics: only changed fields present;
  explicit `null` clears clearable fields while omission preserves them; response returns the full
  resulting state (so a single round-trip reconciles optimistic UI). Optional strong `If-Match` for
  conflict-adverse callers (e.g., progress position), returning `412` on mismatch.
- `PATCH /v1/article-state` (bulk) — array of per-article field intents; **200** with per-item
  results; optional `Idempotency-Key` for offline-queue replay. **[Proposal]** per-field conflict
  policy: last-write-wins per field (matches "latest intent wins for quick toggles"), timestamps
  server-assigned (no client clock trust).
- **[Proposal]** Progress fields: opaque position marker (`position`: e.g. word-offset or content
  anchor) + `progressUpdatedAt` — exact unit is an open question (OQ below); kept quiet-state only,
  never surfaced as pressure per the corpus.

### 6.5 Delta sync

- `GET /v1/changes?since=<token>[&types=...][&limit=n][&cursor=...]` →
  `ChangePage { changes: { subscriptions?, content?, state? }, nextToken?, links? }`
  (pre-release contract shape).
  - One opaque token carries independent positions for `subscriptions`, `content`, and `state`.
    Omit `since` for a baseline (initializes all stream positions at the server's current point,
    even when `types` filters the empty response); `types` returns and advances only requested
    streams and preserves unrequested positions in the final `nextToken`. Multi-page runs use
    `links.next` on intermediate pages and `nextToken` only on the final page; continuation cursors
    continue the same query without advancing the resumable token.
  - Unknown or expired tokens return `410 Gone` with problem type
    `urn:calmcolumn:problem:sync-token-expired`; the client performs a bounded full resync from
    list endpoints and obtains a fresh baseline, never silently.
  - **State/content split**: a state-only delta must not carry new article content — state
    reconciliation does not fetch articles (corpus rule).
  - Tombstones for removed subscriptions and articles preserve idempotent client cleanup.
    **[Recommendation]** Article removal is explicit (deleted, retracted, or removed by backend
    policy); omission from pagination, filter queries, source failure, or a rolling feed window is
    not a removal. Across the entire delta run each article appears at most once in its final state
    relative to the starting snapshot: unavailable at the end only in `removed`; available at the
    end only in `added` if absent from the start, otherwise only in `updated`, even if removed and
    re-added in between. No article appears in both `added`/`updated` and `removed`, so sections
    apply in any order. Clients hide removed articles and drop cached summary/content availability
    (content reads return `404 not-found`), while retaining durable reader state keyed by
    `articleId` for a possible reappearance of the same stable ID; a removal needs no accompanying
    state event. Tombstones remain representable for at least the delta token retention window, and
    an expired token triggers a full list resync whose snapshot is authoritative for current
    availability. This is reflected in the pre-release [OpenAPI contract](../../../../contracts/backend/openapi/README.md).
- **[Proposal]** No push/long-poll in the initial contract (no notifications, pull-only). The
  pre-release contract does not define event streaming or webhook resources; those optional
  surfaces are deferred.

### 6.6 Preferences

- Server-synced preferences are **deferred from the pre-release contract**. Preferences remain
  per-user and device-local until a backend implements a concrete synced-preferences capability;
  any later preferences resource is additive and capability-gated.
- Client-owned view controls — Show read, Include in Feed, and First X per source — are applied
  locally over article responses; they are not server query filters or preference resources.

### 6.7 Refresh (explicit only)

- `POST /v1/refresh` `{ subscriptions?: [ids] }` → either:
  - **200** `RefreshOutcome` (`{ failures: [...] }`) when the server completes synchronously,
    with per-source failures inline and no links (per-source failures are partial outcomes); or
  - **202** `{ jobId }` with `Location` and `Retry-After` when the server accepts asynchronous work,
    followed by `GET /v1/refresh/{jobId}` → `running`/`completed`/`failed`. `completed` means work
    finished and may carry per-source failures inline or a paged failure resource at
    `/refresh/{jobId}/failures`; `failed` is a job-level failure carrying an RFC 9457 `problem`,
    not a per-source failure list. Requests are validated before acceptance; failures during
    execution are represented in the job status, not by changing the already-sent `202`.
    Optional `Idempotency-Key` replays the stored outcome including the same `202` and job handle
    with `Idempotency-Replayed: true`; a different body returns `422` and a concurrent duplicate
    returns `409`.
  Contract states: refresh runs **only** when invoked; no scheduled/auto behavior is expressed or
  implied. (Server-side feed *fetching* scheduling is a server implementation matter outside the
  wire contract; the client never receives unprompted content.) The client adapter accepts both
  completion modes; the FreshRSS extension completes synchronously with `200` because it has no
  background worker, while future asynchronous servers use the `202` job path. RFC 9110 §15.3.3
  makes `202` non-committal and points at a status monitor; Azure's asynchronous request-reply
  pattern and Google AIP-151 call for a durable operation/status resource, `Location`/`Retry-After`
  polling, execution-phase errors in the operation, bounded polling, and expiry/retention.

### 6.8 Imports/exports & account lifecycle (extension points)

- Future: `POST /v1/imports` (OPML upload → async job, partial-success report per feed — matches
  "partial success where meaningful"), `GET /v1/export` (subscriptions export).
- Account deletion/data export: required for privacy promises on self-hosted; coordinate with Auth
  doc (account ownership is backend-side). **[Flag]** not yet designed in the corpus — new design
  work, listed as open question.
- **Not in user-facing contract**: unread-count fields or screens (internal server/adapter storage/use is allowed if useful), tag resources (deferred),
  notification/webhook/event/WebSub surfaces (deferred and not defined in the current contract), GReader-compat aliases (compatibility stays in the GReader
  adapter, outside this contract).

### 6.9 Errors

- Every error response: RFC 9457 `application/problem+json` with required `type` (stable absolute
  URI under `urn:calmcolumn:problem:<slug>`), `title`, and `status` matching the HTTP status,
  optional `detail`/`instance`, and documented extension members `retryAfter` and `fields`; there
  is no parallel `code` taxonomy. Per-item/target/job failures use the same problem-type registry;
  clients fall back by HTTP status class for unknown types. `fields` carries field names only and
  never echoes values.
- 4xx/5xx documented per operation in OpenAPI via shared `components.responses` (Problem schema);
  `If-Match` mismatch is `412` `precondition-failed`, unavailable capability is `404`
  `unsupported-capability`, expired/unknown delta token is `410` `sync-token-expired`,
  in-flight idempotency duplicate is `409` `conflict`, and same key with different payload is
  `422` `idempotency-key-mismatch`.

---

## 7. Versioning & extensibility

- **[Recommendation]** Path-based major version (`/v1`) + **additive-only** evolution within a
  major: add fields/endpoints/query options freely; never remove/rename/re-semantize; unknown JSON
  members ignored by clients (state this rule normatively). Aligned with AIP-180's same-major
  compatibility expectation and Stripe's forward-compatible philosophy.
- **[Recommendation]** Capability flags (§6.2) are the *feature* negotiation surface (per Backend
  doc graceful-degradation requirements); the path major is the *breaking-change* surface. Avoid
  media-type-level versioning (vendor media types add tooling friction for little benefit at our
  scale) — GitHub itself moved to a plain version header rather than leaning on its custom media
  types.
- **[Recommendation]** Sunset/upgrade communication: a `deprecated` extension member + `Sunset`
  -style field in `/service` when a major is due to retire (self-hosted servers need long grace
  windows). **[Flag]** `Sunset` header (RFC 8574) not re-verified this session.
- **[Recommendation]** Extensibility hooks to keep, deliberately minimal: `x-calmcolumn-*` extensions;
  `components.pathItems` reserved for future callback definitions; `meta`-style blocks in list
  responses (JSON:API convention) for non-standard info; capability list as the only negotiated
  surface. Everything else waits for real need (maintenance.md: solve today's problem).

---

## 8. Security, transport & privacy

- **Transport**: TLS assumed required for any networked backend (self-hosted may be LAN/localhost;
  the contract should *recommend* HTTPS and require it for non-local origins). **[Flag]** TLS BCP
  (RFC 9325) cited by title only, not re-read.
- **Authentication on the wire**: bearer-token scheme only, described as OpenAPI `http`/`bearer` —
  an implementation detail of specific auth options; the *behavior* (obtaining, renewing, ending
  sessions) lives in the Auth doc and its auth providers. No cookies for API auth
  (mobile/native client; avoids CSRF surface); extension endpoints still must enforce FreshRSS's
  own access rules (Auth doc) — the contract's security scheme is declarative, not the security
  mechanism itself.
- **CORS**: irrelevant for the Tauri/native client (no browser origin); harmless to omit.
  Add CORS only if a browser-based companion is ever designed. **[Proposal]** skip entirely now.
- **Privacy**: no tracking IDs, no analytics fields, minimal logs requirement belongs to server
  implementations; the contract should avoid fields that invite profiling (no engagement metrics,
  no read-time analytics beyond the quiet progress state the Backend doc owns). Preference/state
  data stays with the chosen backend (corpus privacy promise).
- **Caching & sensitive data**: user state/preferences responses `Cache-Control: no-store`;
  article content cacheable with ETags; enclosures cacheable; auth responses never cached.
- **Attachments/media**: enclosures fetched from publisher URLs can leak IP/referrer to publishers —
  the optional server-side media proxy capability is the privacy-preserving alternative
  (**[Proposal]**, capability-gated).

---

## 9. Risks & open questions

1. **OpenAPI toolchain risk** [Fact→Risk]: 3.2 codegen support was incomplete in early 2026
   (OpenAPI Generator #22728). Mitigation: author in 3.1-compatible subset; CI-pinned spec lint.
   Needs confirmation against the actual Rust/TS toolchain when the contract lands.
2. **Draft-status dependencies** [Fact]: `Idempotency-Key` and `RateLimit` headers are active IETF
   drafts, not RFCs — fine to adopt with documented semantics, but track their publication.
3. **Sync-token retention** [Proposal/OQ]: how long must servers honor `since` tokens? (JMAP lets
   servers answer `cannotCalculateChanges`.) Needs a concrete policy + client resync UX (quiet,
   never alarming).
4. **Progress marker representation** [OQ]: word-offset vs character/anchor vs ratio; interacts
   with typography changes on other devices. Needs design work with reading-settings team.
5. **List-rule ownership** [OQ]: First-X/Include-in-Feed/show-read filtering computed server-side
   (self-hosted/extension) vs client-side over the GReader adapter — the contract proposes query
   semantics, but where rules *execute* per backend needs an implementation-phase decision.
6. **Account deletion/export** [OQ]: privacy promise implies endpoints the corpus hasn't designed
   yet; raise as a candidate OQ in `docs/decisions.md` before contract authoring.
7. **Bulk write shape** [OQ]: array-PATCH with per-item results vs N single PATCHes with
   pipelining. Proposed array-PATCH; validate against replay patterns in the Rust core.
8. **QUERY / streaming** [Flag]: intentionally unused now; re-evaluate when search lands and when
   HTTP QUERY gains intermediary support.
9. **FreshRSS extension constraints** [Risk]: PHP extension endpoint surface must stay small,
   namespaced, and auth-self-contained (it cannot assume FreshRSS internals for auth); its
   performance envelope (shared hosting) argues for modest delta endpoints (bounded `maxChanges`).
10. **Timestamp semantics** [Risk]: all ordering/tokens server-time (RFC 3339 UTC in JSON;
    HTTP-date only in headers) to avoid Fever-style client-clock ambiguity.

---

## 10. Sources

All accessed 2026-12-29; refresh follow-up sources accessed 2026-12-31. RFC links point to the stated sections; claims above cite inline.

**Specs & RFCs**

1. OpenAPI Specification v3.2.0 — https://spec.openapis.org/oas/v3.2.0
2. Announcing OpenAPI v3.2 — https://openapis.org/blog/2025/09/23/announcing-openapi-v3-2/
3. RFC 9110 (HTTP Semantics) — https://www.rfc-editor.org/rfc/rfc9110 (§9.2, §10.2.3, §12, §13, §15.5)
4. RFC 9111 (HTTP Caching) — https://www.rfc-editor.org/rfc/rfc9111 (§5.2)
5. RFC 9457 (Problem Details) — https://www.rfc-editor.org/rfc/rfc9457 (§3, §3.1, §3.2)
6. RFC 6585 (428/429/431/511) — https://www.rfc-editor.org/rfc/rfc6585 (§3, §4)
7. RFC 5789 (PATCH) — https://www.rfc-editor.org/rfc/rfc5789 (§2) · RFC 7386 (Merge Patch, by title)
8. RFC 8288 (Web Linking) — https://www.rfc-editor.org/rfc/rfc8288 (§3.4–3.5)
9. RFC 8620 (JMAP Core) — https://www.rfc-editor.org/rfc/rfc8620 (§1.8, §2, §3, §5.2, §5.3, §7)
10. RFC 6578 (WebDAV Collection Synchronization) — https://www.rfc-editor.org/rfc/rfc6578
11. RFC 4918 (WebDAV) — https://www.rfc-editor.org/rfc/rfc4918 (§11.1)
12. RFC 10008 (HTTP QUERY) — https://datatracker.ietf.org/doc/rfc10008/
13. draft-ietf-httpapi-idempotency-key-header-09 — https://www.ietf.org/archive/id/draft-ietf-httpapi-idempotency-key-header-09.txt
14. draft-ietf-httpapi-ratelimit-headers-12 — https://www.ietf.org/archive/id/draft-ietf-httpapi-ratelimit-headers-12.txt

**API design guidance**

15. Google AIP-158 (Pagination) — https://google.aip.dev/158 · AIP-180 (Backwards compatibility) — https://google.aip.dev/180
16. JSON:API 1.1 — https://jsonapi.org/format/1.1/ · Extensions — https://jsonapi.org/extensions/
17. OData v4.01 Part 1: Protocol — https://docs.oasis-open.org/odata/odata/v4.01/odata-v4.01-part1-protocol.html (§8.2.8, §10.17, §11.4.1.1, §11.7)

**Products & protocols**

18. Stripe — Idempotent requests — https://docs.stripe.com/api/idempotent_requests · Pagination — https://docs.stripe.com/api/pagination · Versioning — https://docs.stripe.com/api/versioning
19. GitHub REST — API versions — https://docs.github.com/en/rest/about-the-rest-api/api-versions · Pagination — https://docs.github.com/en/rest/using-the-rest-api/using-pagination-in-the-rest-api · Best practices — https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api
20. Matrix Client-Server API (latest) — https://spec.matrix.org/latest/client-server-api/
21. Miniflux REST API — https://miniflux.app/docs/api.html · https://docs.miniflux.app/en/latest/api.html
22. FreshRSS — Google Reader compatible API — https://freshrss.github.io/FreshRSS/en/developers/06_GoogleReader_API.html · Fever API — https://freshrss.github.io/FreshRSS/en/developers/06_Fever_API.html (raw: FreshRSS/FreshRSS docs)
23. Unofficial Google Reader API specs (linked from FreshRSS docs) — https://github.com/mihaip/google-reader-api · https://github.com/theoldreader/api

**Tooling status**

24. Swagger 3.2 support — https://swagger.io/blog/swagger-launches-support-for-openapi-3-2-0/
25. Redocly 3.2 support (2026-03-11) — https://redocly.com/blog/openapi-3-2
26. OpenAPI Generator issue #22728 — https://github.com/OpenAPITools/openapi-generator/issues/22728 · swagger-parser issue #2248 — https://github.com/swagger-api/swagger-parser/issues/2248
27. Google AIP-151 (Long-running operations) — https://google.aip.dev/151
28. Microsoft Azure Architecture Center — Asynchronous Request-Reply pattern — https://learn.microsoft.com/en-us/azure/architecture/patterns/asynchronous-request-reply
29. PHP `max_execution_time` — https://www.php.net/manual/en/info.configuration.php#ini.max-execution-time · nginx `proxy_read_timeout` — https://nginx.org/en/docs/http/ngx_http_proxy_module.html#proxy_read_timeout
30. FreshRSS `feedController.php` — https://github.com/FreshRSS/FreshRSS/blob/1.31.0/app/Controllers/feedController.php · `actualize_script.php` — https://github.com/FreshRSS/FreshRSS/blob/1.31.0/app/actualize_script.php
27. openapi.tools v3.2 early adopters — https://openapi.tools/collections/openapi-v3-2-early-adopters