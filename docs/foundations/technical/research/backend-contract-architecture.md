> **Status:** Research report (2026-12-29) — cited evidence and proposals, not approved design direction. See [README](README.md) for the research index and the approved [Auth](../design/auth.md) / [Backend](../design/backend.md) docs for canonical behavior; implementation alignment, gaps, and open implementation notes live in [apps/reader/README.md](../../../../apps/reader/README.md#backend-contract-implementation-notes). Where a proposal conflicts with approved docs, the docs win.

# Domain & contract architecture research — Backend contract and storage ownership

**Date:** 2026-12-29
**Deliverable:** external research and clearly marked proposals, not approved design direction; proposals are marked **[Proposal]**.
**Method note:** every external claim below was checked against a fetched source unless explicitly marked otherwise ("recorded in earlier research notes", "not fetched"). Sources are listed with URLs; access date for external fetches is 2026-12-29.

---

## 1. Research scope

This report explores a semantic backend contract, capability surface, storage authority, and evolution patterns for a calm reader spanning server-backed and local backends. Approved behavior lives in the [Auth](../design/auth.md) and [Backend](../design/backend.md) docs and the [contracts](../../../../contracts/backend/design/README.md). It separates observed external patterns (§2) from proposals (§3–6) and open questions (§7).

---

## 2. External patterns (observed, with sources)

### 2.1 Sync and reference architectures

**Transactional outbox + idempotent consumers** — [microservices.io, "Pattern: Transactional outbox"](https://microservices.io/patterns/data/transactional-outbox.html) (fetched): a service stores the message in its own database *as part of the transaction* that updates business data; a relay publishes afterward. Consequence documented there: the relay "might publish a message more than once… a message consumer must be idempotent, perhaps by tracking the IDs of the messages that it has already processed." Directly validates CalmColumn's offline-queue design: local state write + queue append in one local transaction, replay-safe server operations keyed by client intent ids.

**JMAP (RFC 8620 core, RFC 8621 mail)** — verified via jmap.io's [crash course](https://jmap.io/crash-course/) and [client guide](https://jmap.io/client/) (the site's spec index confirms RFC 8620 = "generic JMAP protocol for efficiently querying, fetching, and modifying JSON data, with push notifications and fast resync"). Observed mechanisms worth borrowing conceptually:

- **Capability negotiation + discovery in one object:** the session object carries `capabilities` (per-extension parameters), `accounts`, per-account `accountCapabilities`, and `primaryAccounts`; every method call takes an explicit `accountId`; the request's `using` array declares which capabilities the client will rely on. This is the cleanest verified precedent for CalmColumn's "capability metadata + graceful degradation."
- **Multi-account in one session:** a single login "may have access to multiple accounts"; methods address data through `accountId` — precedent for per-user scope keys crossing the contract.
- **State strings + `/changes`:** every fetch returns a `state` (e.g. `"state": "123"`); `Type/changes` with `sinceState` returns `oldState/newState/created/destroyed/updated/updatedProperties`; queries have their own `queryState` and `Email/queryChanges` with `sinceQueryState/maxChanges/upToId`; exceeding `maxChanges` yields a `tooManyChanges` error whose documented recovery is to drop the affected cache segment and re-query. `canCalculateChanges` tells the client whether delta calculation is even supported.
- **Sparse-cache philosophy:** "JMAP methods tend not to perform multiple jobs" (query returns ids; `/get` fetches objects); ids chained within one request via result references; paging by `position`/`limit`.
- **Mutability discipline:** in the guide's resync logic, "since only the flags and mailboxes it belongs to are mutable, the data you need to fetch can be reduced" — immutable content + small mutable flag facet.
- **Optimistic apply then reconcile:** for moves, the guide says apply "the effects we think the changes will have instantly", and on next resync "undo the preemptive changes made above and apply the real changes" — the exact optimistic-rollback shape CalmColumn's UX already mandates.
- **Stable roles, not names:** "you should always use the role attribute, as names may be localised (or even different between different servers…)" — a verified precedent for exposing stable semantic identifiers and treating display labels as presentation.

**Feedbin API v2** — verified from [feedbin-api README](https://github.com/feedbin/feedbin-api/blob/master/README.md), [unread-entries](https://github.com/feedbin/feedbin-api/blob/master/content/unread-entries.md), [taggings](https://github.com/feedbin/feedbin-api/blob/master/content/taggings.md):

- Read/star state managed as **id-set deltas**: `POST /v2/unread_entries.json` marks ids unread, `DELETE` marks read; limit 1,000 ids/request; the response "will contain all of the entry_ids that were successfully marked", and "if any ids that were sent are not returned… the user no longer has access" — a real, verified **partial-success echo** precedent.
- Ids are plain integers; content fetch is batched (`entries.json?ids=…`, max 100); pagination via `Link` headers (`first/prev/next/last`) + `per_page`; `X-Feedbin-Record-Count` reports totals (an internal-API count CalmColumn-style adapters would have to refuse to surface).
- High-resolution ISO 8601 timestamps with an explicit warning that rounding a `since` cursor "will most likely cause duplicates" — evidence for opaque, server-issued cursors instead of client-round timestamps.
- HTTP caching via `ETag`/`Last-Modified`/`304` for list endpoints.
- Tags exist as a separate `taggings` resource (`feed_id` + `name`) — i.e., even "tags" in the dominant hosted API are per-feed groupings, confirming CalmColumn's decision to keep tags out of the core model until researched.
- The API object list (README) includes `Updated Entries`, `Recently Read Entries`, `Imports`, `Saved Searches`, `Icons` — existence verified from the index; semantics not fetched this session.

**Local-first software** (Ink & Switch, Kleppmann et al.) — **not fetched this session** (inkandswitch.com returned empty responses on three attempts, incl. the PDF). It remains the canonical citation for "you own your data, in spite of the cloud" and CRDT-based sync; flagged in §7 as follow-up reading before any final storage-ownership decision. Nothing in this report relies on its content.

### 2.2 Reader-local storage and identity models

**NetNewsWire** (Ranchero-Software/NetNewsWire, `Technotes/`):

- [`ArticlesAndStatuses.markdown`](https://github.com/Ranchero-Software/NetNewsWire/blob/main/Technotes/ArticlesAndStatuses.markdown) (fetched): "`Article` is an immutable struct; an `ArticleStatus` is a mutable object", stored in separate `articles`/`statuses` tables (`articleID`, `read`, `starred`, `dateArrived`). Two documented reasons: (1) **syncing** — "the app might learn about statuses for articles it hasn't seen yet… store those statuses without having to have their corresponding articles"; (2) **identity across disappearance** — old read articles are deleted but statuses are kept much longer; if a no-pubDate article re-appears, the retained `dateArrived` proves it is old, not new.
  → Verified precedent for exactly the shape CalmColumn needs: immutable content table + long-lived mutable personal-state table that can arrive before/outlive content, with adapter-side identity bookkeeping for "same item re-published".
- [`Accounts.markdown`](https://github.com/Ranchero-Software/NetNewsWire/blob/main/Technotes/Accounts.markdown) (fetched): multiple accounts always exist ("There is always a default local account"); per-account folder contains `Settings.plist`, `DB.sqlite3` (articles + statuses), `FeedMetadata.plist` ("feed attributes that don't belong in a traditional OPML file"), `Subscriptions.opml` ("a traditional OPML file listing the account's feeds and folders"), plus `Sync.sqlite3` for sync info; the `Account` class "may not be subclassed — instead, there's an AccountDelegate protocol"; passwords live in the Keychain; account deletion is confirmed and wipes the folder; inactive accounts keep data on disk.
  → Verified precedent for: per-scope storage partitioning (CalmColumn's `(connectionId, userId)`), a protocol/delegate (capability) boundary instead of type-switching, OPML as the interoperable subscription serialization alongside richer private metadata, secrets outside general storage.

### 2.3 Wire-format evolution and error models

- **RFC 9457, Problem Details for HTTP APIs** (obsoletes 7807; fetched via [datatracker](https://datatracker.ietf.org/doc/rfc9457/)): `application/problem+json` with `type` (URI, "primary identifier" of the problem), advisory `status`, `title`, occurrence `detail`, `instance`; new problem types MUST document type URI + title + status; **"Clients consuming problem details MUST ignore any such extensions that they don't recognize; this allows problem types to evolve"**; "consumers SHOULD NOT parse the 'detail' member for information; extensions are more suitable". This is the standard-shaped version of what Auth's contract already does with its closed category enum, and the right wire encoding for CalmColumn's own HTTP backend errors.
- **RFC 7396, JSON Merge Patch** (fetched): patch-by-example; members absent from target are added, present members replaced, **`null` means removal**; explicit limitation: "not appropriate for all JSON syntaxes" (cannot patch inside arrays partially). Useful for preference/partial updates, with the array caveat noted.
- **Protocol Buffers evolution rules** ([proto2 language guide](https://protobuf.dev/programming-guides/proto2/), fetched): adding fields is safe ("old binaries simply ignore the new field"); removing is safe only if the number/name is **reserved** ("The same field number must not be used again"; reuse "makes decoding wire-format messages ambiguous… data corruption"); **"Proto2 messages preserve unknown fields"**, but serializing to JSON can *lose* unknown fields — a direct warning that any JSON wire/storage layer needs tolerate-unknown deserialization to keep evolution safe; removing enum values is breaking; enums should start at `UNSPECIFIED = 0` so unknown values are tolerated rather than fatal.
- Together these give a verified, standard pattern set for **additive-only schema evolution**: reserve-and-never-reuse identifiers, ignore-unknown readers, typed extension points, versioned capability gates.

### 2.4 Backend-specific API facts verified in earlier research notes (provenance: [backend and auth research](backend-and-auth.md); not re-fetched this session)

- FreshRSS GReader API: `ClientLogin` with username + per-user **API password** only; `Authorization: GoogleLogin auth=…`; web access-control mode never authorizes the API (FreshRSS 1.31.0 Docker prototype check). FreshRSS extensions can expose endpoints via the `ApiMisc` hook (`p/api/misc.php`), unauthenticated by default — the extension must enforce access itself. (Sources listed in earlier research: FreshRSS developer/admin manuals, `p/api/greader.php`, `.htaccess`, Docker conf.)
- `greader_api` 0.8.0 crate (GPL-3.0-or-later, MSRV 1.88, used by NewsFlash): login/auth helpers, subscriptions, stream/items, tags, preferences, OPML; embeds `AuthData::Google` and **auto-retries rejected requests via stored-credential relogin**. It also exposes unread-count helpers/models that a count-free reader should never call or surface.
- Miniflux: REST API with API keys/Basic; rule-based filtering (block/keep by title/URL/content/author/tags/date, global/per-feed), categories, OPML import, full-text extraction — the concrete precedent for a future filtered-control backlog (miniflux.app docs).
- CommaFeed: unauthenticated server info reports whether OIDC is enabled — a small verified precedent for backend metadata/capability discovery.

### 2.5 What was *not* verifiable this session (honesty list)

- opml.org (OPML 2.0 spec) unreachable; the canonical spec text was not re-read. OPML's role as the portable subscription format is nonetheless supported by the verified NetNewsWire account layout (`Subscriptions.opml` alongside richer private metadata). `scripting/opml` README confirms the ecosystem moved to `daveOpml`/`opmlPackage` toolkits.
- Ink & Switch "Local-first software" — not fetched (see §2.1).
- Newsboat, Thunderbird/JMAP-client internals, NewsFlash plugin internals — not examined; no claims made about them.

---

## 3. [Proposal] Canonical domain & capability contract

This section is a proposal for a semantic backend contract (model, conformance cases, and boundaries), mirroring the structure of the Auth contract. It is semantic only: no wire format, no storage schema, no stack choices.

### 3.1 Design principles carried over from evidence

| Principle | Evidence |
| --- | --- |
| Opaque, typed, stable identifiers; labels are presentation | Auth contract model.md (opaque ids); JMAP "use the role attribute, names may be localised"; backend.md "backends return opaque handles" |
| Immutable content, mutable personal-state facet, stored separately | NetNewsWire ArticlesAndStatuses; JMAP "only flags and mailboxes mutable"; backend.md's separate reading-signal store |
| Capability negotiation instead of backend-type branching | JMAP session capabilities + `using`; CommaFeed OIDC metadata; backend.md capability discovery; Auth contract's auth-option list pattern |
| Commands idempotent, replay-safe, partial-success-aware | microservices.io outbox/idempotence; Feedbin POST/DELETE id-set echoes; backend.md "replay idempotent… partial success" |
| Closed error categories, no raw text, machine-readable `type` | Auth `ErrorCategory`; RFC 9457 (type URI is primary identifier; ignore unknown extensions; don't parse `detail`) |
| Delta channels separate from content channels; state can arrive before content | JMAP `/changes` + queryChanges + `tooManyChanges` resync; NetNewsWire statuses-before-articles; backend.md "sync never fetches/inserts articles" |
| Additive-only evolution; reserve, never reuse; ignore-unknown readers | Protobuf evolution rules; RFC 9457 extension rule; RFC 7396 partial-update semantics |
| Query/command separation with fixed list semantics as query parameters | backend.md's exact per-list filter definitions; JMAP query/get split |

### 3.2 Proposed records (semantic model sketch)

All records are scoped by **`Scope = (connectionId, userId)`** inherited from the Auth contract. Identifiers are opaque strings wrapped in distinct types; they are valid only within their scope, never joinable across scopes.

- **`SourceId`, `Source`** — stable handle + display metadata (name, icon/site reference) + settings summary (Include-in-Feed, First-X override state as *values*, per backend.md's "settings summary"). Source identity is backend-scoped; renaming locally is presentation.
- **`ArticleId`** — stable opaque handle "across refreshes/updates" (backend.md). Each adapter additionally maintains a private **`contentKey`** (its own notion of "same item", e.g. derived from stable feed item ids or a canonical link) to satisfy "dismissal survives publisher edit/re-publication" and the NetNewsWire re-appearance problem. `contentKey` never crosses to UI and is not part of the app-visible contract — it is adapter-internal bookkeeping (observed precedent: NetNewsWire's retained statuses with `dateArrived`).
- **`ArticleContent`** (immutable per `ArticleId` version) — title, published time, rendered/readable content when available, excerpt inputs, word count/read-time *inputs* ("never invent when unavailable"), outline headings, footnote targets, original link, enclosure/media presence when the backend exposes it.
- **`ArticleState`** (mutable facet) — `readingState ∈ {unread, inProgress, read}`; `progressPosition?`; `deferred: bool`; `starred: bool`; `dismissed: bool` + `dismissedAt?`; per-facet updated timestamps. Written only by commands; invariant set mirrors DIS/LATER/FAV rules (dismiss/restore/defer/star never mutate the other facets).
- **`ReadingSignals`** — the OQ-42 record (firstOpenedAt, lastOpenedAt, position tracker + updateTime, completion/manual-override source), stored and transmitted separately from the heuristic; contract marks it resume/detection-only with the privacy forbiddances.
- **`ListQuery`** — a closed enumeration of list specs (`feed`, `laterReadLater`, `laterInProgress`, `favourites`, `dismissed`, `source{sourceId}`) whose filter semantics are *fixed by the contract* (the six-layer precedence), with parameters: `showRead: bool`, cursor, pageSize. Ordering per list is contract-fixed (newest-first; Later sections savedAt/lastReadAt; Dismissed dismissedAt). The user-facing app/UI contract MUST NOT expose unread-count aggregates; counts may exist internally in adapter/storage models if useful but never in user-visible display models (testable at the UI/display boundary — see §6).
- **`Preferences`** — grouped typed records: presentation controls (showRead per list default, firstXGlobal `all|preset(n)|custom(n)`, firstXOverrides per source, includeInFeed per source), reading settings (preset, textSize, lineSpacing, pageWidth, typeface incl. accessibility option, showProgress, immersive), account flags (gestureHintDismissed, onboarding state when in scope). Every group carries `syncCapability: serverSync|deviceLocal` resolved from capability metadata; semantics of reset are contract-fixed ("Reset presentation settings" scope).
- **`Capabilities`** — a map of semantic capability ids → parameter records, e.g. `serverPreferenceSync{}`, `addSource{discovery, preview, advancedOptions}`, `feedDerivedFiltering{}`, `rules{}`, `subscriptionLevels{}`, `opmlImport{}`, `opmlExport{}`, `tags{}` (reserved, unused until researched). Capability ids are CalmColumn-semantic strings with additive-only registry rules (§5). Every adapter reports the *same* vocabulary; absence + plain-language explanation strings are the degradation path. **No capability for unread counts may ever be registered** (contract-level MUST NOT).
- **`OperationResult`** — per-command outcome supporting partial success: applied set / rejected set with per-item closed reasons (Feedbin's echo-what-succeeded, generalized; backend.md's "partial success where meaningful").

### 3.3 Proposed operations

*Queries* (no state change): `listSources`, `listArticles(ListQuery) → Page<ArticleCard>{cursor, items, perItemState}`, `getArticleContent(ArticleId)`, `getReadingSignals(ArticleId)`, `describeCapabilities()`, `describeFirstRunState()`.

*Commands* (idempotent, intent-keyed): `markRead(ArticleIds, read: bool)`, `updateProgress(ArticleId, signals+state delta)`, `setDeferred(ids, deferred)`, `setStarred(ids, starred)`, `setDismissed(ids, dismissed)` (+restore), `applyPreferences(group, patch)` (merge-patch-style semantics per RFC 7396, null = unset where applicable), future: `addSource`, `updateSource`, `importSubscriptions`, export.

Every command carries a client-generated **`intentId`** (like the auth contract's `attemptId`); adapters MUST make replay of the same intent a no-op and MUST implement "latest intent wins" per facet for quick toggles (backend.md). Commands return `OperationResult` or a closed error.

### 3.4 Proposed error taxonomy (`BackendErrorCategory`, closed)

Mirrors Auth categories plus domain ones; raw backend text, HTML, and private content MUST NOT cross the boundary (parity with auth model.md §Errors):

`unreachable`, `networkFailure`, `sessionExpired` (adapter surfaces it; app re-authenticates through the Auth provider — Auth contract invariant 6 already fixes this handshake), `unauthorized`, `unsupported` (capability/backend version), `notFound`, `validation{fields?}`, `scopeConflict` (state moved to another scope/user), `storageUnavailable` (local backend), `quotaOrRateLimit?`, `partialFailure{OperationResult}`, `internal`.

For the CalmColumn HTTP wire, each category maps to RFC 9457 problem types (`type` URIs under CalmColumn's namespace), with structured extension members (e.g. rejected ids) that clients MUST ignore when unknown — combining the Auth pattern with the RFC's evolution rule.

### 3.5 What the contract deliberately does *not* include (anti-overreach, per maintenance.md "solve today's problem")

- No user-visible unread-count query/field/copy (product law); internal storage/use is allowed where useful but counts are never required and never displayed.
- No tags/categories/rules/OPML/search entities in the initial model — only capability slots and reserved ids for later direction. Feedbin's verified `taggings` shape and Miniflux's rules are implementation references when/if researched, not contract entities now.
- No generic "query DSL": the six content-control layers are fixed semantics; Tier-2 rules would extend as capability + typed rule records, not as a raw filter language (content-controls.md already forbids raw query syntax in UX).
- No sync-protocol obligation: adapters *may* implement delta reconciliation internally (JMAP-style) but the app-visible contract only requires "reconcile quietly, never fetch/insert articles" semantics.

---

## 4. [Proposal] Storage ownership & sync architecture

### 4.1 Authority matrix (per data class × backend variant)

Authority levels: **Backend** (backend store is source of truth; device keeps cache), **Device** (device store is source of truth for that facet), **Device-only** (exists only on device, per-user).

| Data class | GReader (V0) | FreshRSS extension (V0 auth + pre-release v1 read-only API) | Fully local | Fully self-hosted |
| --- | --- | --- | --- | --- |
| Subscriptions/sources | Backend (read-only V0) | Backend | Device | Backend |
| Article content | Backend + device cache | Backend + cache | Device-only | Backend + cache |
| Read/starred (server-native subset) | Backend | Backend | Device | Backend |
| Three-state reading, progress, deferred, dismissed ("app-only") | **Device-authoritative**, persisted per user; adapter maps server subset read/star onto it | OQ (see §7): device unless extension adds CalmColumn state endpoints | Device | Backend |
| Presentation prefs (Show read, First X, Include) | Device (explicit "saved on this device" note) | Backend (with backend.md migration rules) | Device | Backend |
| Reading settings, gesture-hint, onboarding | Device | Backend (same rules) | Device | Backend |
| Reading signals (OQ-42 record) | Device | Device/Backend — follow whatever authority ArticleState has there | Device | Backend |
| Offline queue / outbox | Device-only, always app-owned | Device-only | Device-only | Device-only |
| Per-user cache partition | Device-only, keyed `(connectionId, userId)` | same | same | same |

Rationale from evidence: NetNewsWire's per-account folders show device-authoritative local accounts and synced accounts coexisting behind one model; JMAP's accountId shows one contract spanning authorities; the approved Backend doc fixes the *semantics* (identical UX) while leaving authority per-variant — the matrix makes the implicit table explicit and is the single most important thing for a backend semantic model to pin down. Note the GReader column is not "less capable": the approved Backend doc guarantees identical approved behavior via adapter-mapped app-only state; the matrix records *where truth lives*, which drives conflict policy and sign-out/migration behavior only.

### 4.2 Three communication channels (all observed rules preserved)

1. **Content channel (fetch):** only on explicit refresh; returns updated data without reload; pagination cursors opaque and server-issued where possible (Feedbin's `since`-rounding duplicate warning is the cautionary tale). Never triggered by sync/state reconciliation (backend.md; FEED-11).
2. **State reconciliation channel (quiet):** carries `ArticleState`/`Preferences` deltas between device and facet authority; never inserts/reorders content; may add state for articles not yet in cache (NetNewsWire statuses-before-articles verified pattern); idempotent, intent-keyed; deterministic per-facet last-writer-wins with intent timestamps ("latest intent wins for quick toggles"). Where an authority supports deltas (JMAP `/changes`-style), adapters may use them; `tooManyChanges`-style exhaustion falls back to targeted re-reads of affected facets.
3. **Outbox (replay):** local transaction = apply optimistically + append intent; relay replays in order; replay idempotent; partial success reconciles per-item (Feedbin echo pattern); failure rolls back affected UI with plain explanation (PLAT-02). Sign-out handles pending intents explicitly (AUTH-08's grouped confirmation).

### 4.3 Isolation and lifecycle

- Storage physically partitioned per scope `(connectionId, userId)` (NetNewsWire per-account folders; auth contract invariant 5). Sign-out clears credentials/session and keeps caches/queues/prefs hidden and isolated until the same user signs in again; account removal clears them (AUTH-05/06). Inactive/removed backends keep data only per explicit user choice (NetNewsWire's inactive-account precedent), refined by approved sign-out/removal semantics.
- Secrets and session material never live in general storage (Auth contract; NetNewsWire Keychain precedent).

---

## 5. [Proposal] Extensibility rationale and trade-offs

**Boundaries by change reason (not layers alone).** A backend boundary can separate: auth provider / private runtime / backend adapter / app core / platform shell. The proposal keeps each change reason in one crate: *a new backend* = new adapter (+auth provider); *a new capability* = registry entry + optional typed record + adapter support bit + conformance cases; *a UX change* = app core/UI only. This keeps code that looks alike but changes for different reasons separate.

**Capability metadata only where UX needs explanation.** Capabilities exist because the design mandates hide-or-explain degradation (backend.md). Ids stay opaque; adapters translate. The JMAP/CommaFeed precedents show discovery metadata is cheap and stable; the Auth contract's `auth_options_changed` shows the closed-vocabulary way to handle mid-session capability change — a backend analogue (`capabilities_changed`) is worth one error category.

**YAGNI guardrails (explicit non-goals now):** no generic rule engine, no query DSL, no plugin loading/dynamic discovery (adapters are compile-time crates), no CRDT layer (per-facet LWW matches the single-user-multi-device reality and calm determinism; CRDT literature remains unnecessary complexity until a real requirement appears). Tags/rules/OPML occupy reserved capability ids only.

**Stable identifiers policy:** opaque strings; never reuse a semantic id for different meaning (protobuf's reserved-fields rule generalized); renames happen in display layers, never in ids (JMAP role-vs-name lesson); schema/enum evolution additive-only with ignored-unknown readers on every storage boundary (protobuf's JSON caveat).

**Trade-offs acknowledged:** a capability registry is more machinery than three hardcoded adapters would need; justified because backend.md already names six future capability families and mandates graceful degradation — the registry replaces what would otherwise become `match backendKind` branching in UI (the exact leakage backend.md forbids). Per-facet LWW can lose concurrent edits to the same facet on two devices (e.g., contradictory progress); accepted because the UX defines quick-toggle intents as latest-wins and progress conflicts resolve to deterministic resume state; revisit if multi-window/multi-device editing becomes real.

---

## 6. [Proposal] Migration, versioning & conformance strategy

**Contract versioning.** Semantic contract: additive-only within a major version; capability registry is the sanctioned extension point; removals/renames = new major version + adapter transition window. Wire contract (CalmColumn HTTP, OpenAPI): additive fields; reserve retired field names/ids; problem-type URIs are the error vocabulary; unknown fields tolerated by readers everywhere (protobuf + RFC 9457 rules). Local storage schemas: expand-migrate-contract with reserved/deprecated markers, never reuse row-type keys.

**Storage-mode migration hooks.** The approved Backend doc fixes the preference-migration algorithm (server-empty → migrate atomically; both-customized → one-time choice; failure → keep local + note + retry; removal → keep last-synced copy). [Proposal] generalize it into a reusable "authority transfer" procedure for any facet moving Device↔Backend, with: idempotent merge intents, deterministic precedence, keep-local-on-failure, and a per-user export/import bundle (subscriptions in an OPML-compatible form + private metadata record — the NetNewsWire folder layout is the verified existence proof that this split is practical) for future GReader→self-hosted moves (deferred, but the contract should not preclude it).

Implementation notes for the conformance suite and crate placement are recorded in [apps/reader/README.md](../../../../apps/reader/README.md#backend-contract-implementation-notes).

---

## 7. Open questions (future contract/design work)

1. **Article identity strategy per adapter.** What exactly constitutes "same item" for dismissal-survival on GReader-compatible servers (server item id vs canonical link vs content fingerprint)? Needs a FreshRSS prototype check before the contract fixes `contentKey` requirements. *(Evidence gap; the approved Backend doc states the requirement, no verified mechanism yet.)*
2. **Extension-backend reading-state authority.** The approved Backend doc promises server-side *preferences* for the FreshRSS extension; whether app-only reading states move server-side there (or stay device) is unstated — affects the matrix's EXT column and the migration runbook. User decision needed.
3. **Where list filtering executes.** Show read/First X/Include semantics are fixed; should `ListQuery` parameters be evaluated by the backend (self-hosted) or by app core over cached data (GReader/local)? Contract could allow both with a capability flag, but that adds a dimension — recommend deciding per evidence from the first adapter spike.
4. **Is a delta/state-sync channel needed in the initial contract at all**, given refresh-only fetching and quiet reconciliation? Minimum viable answer: define reconciliation semantics but leave transport/delta mechanics adapter-internal (JMAP-style `/changes` only if an authority actually offers it).
5. **Backend error category list** (§3.4) — needs sign-off, especially `quotaOrRateLimit` (keep or drop) and the partial-failure representation.
6. **Export/import bundle** for future cross-backend moves (format, whether OPML-only subscriptions suffice, where private metadata lives). Deferred with Add feed/OPML but the contract should not preclude it.
7. **Follow-up research:** fetch Ink & Switch "Local-first software" (unreachable this session) before finalizing ownership/CRDT trade-off wording; survey Newsboat's local-cache model and a JMAP client's resync implementation when designing the reconciliation channel; verify Feedbin `Updated Entries`/`Imports` semantics if import/export work starts.
8. **OPML spec re-verification** when OPML work begins (opml.org unreachable this session; NetNewsWire's `Subscriptions.opml` usage verified only as existence precedent).

---

## 8. Sources (external, fetched 2026-12-29)

- Microservices.io — Transactional outbox: https://microservices.io/patterns/data/transactional-outbox.html
- Feedbin API v2: https://github.com/feedbin/feedbin-api/blob/master/README.md · https://github.com/feedbin/feedbin-api/blob/master/content/unread-entries.md · https://github.com/feedbin/feedbin-api/blob/master/content/taggings.md
- NetNewsWire technotes: https://github.com/Ranchero-Software/NetNewsWire/blob/main/Technotes/ArticlesAndStatuses.markdown · https://github.com/Ranchero-Software/NetNewsWire/blob/main/Technotes/Accounts.markdown
- JMAP: https://jmap.io/spec/ (RFC 8620 core, RFC 8621 mail index) · https://jmap.io/crash-course/ · https://jmap.io/client/
- RFC 9457 Problem Details for HTTP APIs: https://datatracker.ietf.org/doc/rfc9457/
- RFC 7396 JSON Merge Patch: https://datatracker.ietf.org/doc/html/rfc7396.txt
- Protobuf proto2 language guide (Updating a Message Type / Unknown Fields): https://protobuf.dev/programming-guides/proto2/
- OPML ecosystem pointers (spec site unreachable): https://github.com/scripting/opml → https://github.com/scripting/daveOpml

### Flagged, not verified this session

- Ink & Switch, "Local-first software: You own your data, in spite of the cloud" — https://www.inkandswitch.com/local-first/ (fetch returned empty; see §7 item 7)
- OPML 2.0 canonical spec — http://opml.org/spec2 (unreachable)
- Backend-specific API facts (FreshRSS API mechanics, greader_api crate details, Miniflux/CommaFeed metadata) carry provenance from the earlier [backend and auth research](backend-and-auth.md) rather than a fresh fetch.
