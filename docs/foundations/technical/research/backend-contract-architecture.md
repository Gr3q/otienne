> **Status:** Research report (2026-12-29) — cited evidence and proposals, not approved design direction. See [README](README.md) for review decisions taken after these reports; where a proposal conflicts with those or the approved [Auth](../design/auth.md) / [Backend](../design/backend.md) docs, the latter win.

# Domain & contract architecture research — Backend contract and storage ownership for Otium

**Date:** 2026-12-29 · **Worktree read:** `/home/gr3q/Projects/otium-auth` (auth worktree; repository unmodified)
**Deliverable:** research only. Nothing here is approved design direction; proposals are marked **[Proposal]** and need user decision before any contract doc is written.
**Method note:** every external claim below was checked this session against a fetched source unless explicitly marked otherwise ("recorded in repo research", "not fetched"). Sources are listed with URLs; access date for all external fetches is 2026-12-29.

---

## 1. Current Otium model (observed)

### 1.1 Approved behavior docs

**`docs/foundations/technical/design/backend.md`** (approved) establishes:

- **Backend variants** (table): GReader (first/current; feeds/articles/read/starred from the server; app-only states "mapped behind adapter"; labels/tags unexposed), FreshRSS extension-only (Version 0 auth + pre-release v1 read-only API for paginated subscriptions, views, delta sync, conditional reads, and refresh; full server-side preferences/state and migration deferred), fully local (future), fully self-hosted (future). "Every backend has users from the start."
- **What never changes per backend:** UX flows/copy/state semantics; per-user scoping; "no backend-specific identifiers/concepts/logic in UI (backends return opaque handles)."
- **Ownership:** backend owns users/identity, durable reader data (sources, articles, source settings, reading state unread/in-progress/read, progress, read later, starred, dismissed), durable preferences where supported, capability metadata. App owns presentation, per-user cache/offline queue, optimistic updates/rollback, local prefs when server-side unavailable.
- **Never part of the backend:** unread counts as required/displayed value; hidden-item aggregates; screens assuming SSO/one credential type/FreshRSS specifics.
- **Capabilities:** scoped to the signed-in user; first-run state; sources & feeds (list metadata; Version 0 read-only, no Add feed); article lists with exactly defined filter semantics per page (Feed: Include-in-Feed + Show read + read-later exclusion + First X; Later: deferred-non-dismissed vs in-progress-non-dismissed-not-deferred; Favourites: starred non-dismissed; Dismissed: dismissed only, newest dismissed first; Source view: one source, no First X cap; Reader: content, metadata incl. word count/read-time *inputs*, saved position, outline headings, footnote targets, original link); idempotent mark read/unread, progress, defer, star, dismiss/restore; unread→in progress→read transitions; **reading signals stored separately from the detection heuristic** (last opened/read time, first opened, progress position/tracker + update time, current state, completion/manual-override source; resume/ordering/detection only — never analytics); stable article identity across refreshes; "dismissal survives publisher edit/re-publication of same item"; restore/dismiss never mutates reading/progress/defer/star; pagination/cursors newest-first.
- **Preferences:** per-user read/write/validate/reset; explicit server-sync-vs-device-local capability flag; detailed Post-Version 0 migration/reconciliation rules (server empty → migrate local atomically; local uncustomized → adopt server; both customized → one-time calm choice; failure → keep local + note + Try again; extension removal keeps last-synced copy; sign-out keeps per-user local data hidden, sign-in pulls/reconciles; idempotent, no notifications/badges/counts). Reset presentation settings touches only Include + First X — never article states.
- **Offline/cache/sync:** per-user cache (lists/cards, article content/metadata, local prefs, queued actions); optimistic + queued; replay idempotent; latest intent wins for quick toggles; no duplicates; failure rolls back + reports; backend remains source of truth *for synced state*; local backend's storage is source of truth; per-user isolation, kept hidden on sign-out and cleared on account removal.
- **Capability discovery & graceful degradation:** backend exposes availability; unavailable → hide affordance or explain; core Version 0 behavior stays usable; capability checks must not reintroduce counts/backend-specific UI.
- **Refresh & change propagation:** refresh only on explicit reader action; after refresh "backend returns updated data without reload"; UI preserves scroll; **state changes from another device may reconcile quietly but sync never fetches/inserts articles**; backend operations "return partial success where meaningful (Post-Version 0 import/feed add/filter preview), structured errors for plain-language UI."
- **GReader specifics:** Version 0 via standard GReader API (plain FreshRSS works through it); app-only state mapping (dismissed, read later, progress, three-state reading) is explicitly an implementation detail behind the adapter with the approved behavior guaranteed; no GReader/FreshRSS leakage of labels/categories/IDs/counters.

**`docs/foundations/technical/design/auth.md`** (approved): auth options (redirect/credentials/none) with backend-supplied labels/help; auth provider strictly separate from Backend adapter (which "consumes the established session … and handles no credentials"); session lifecycle incl. offline restore vs online validation, expiry mapping, sign-out clears credentials/session and keeps per-user local data hidden; plain-language structured error categories; multiple users/servers over time stay isolated. Future local/self-hosted notes; OQ-34 covers local user-switching UX.

### 1.2 Auth contract (implemented pattern to mirror)

`contracts/auth/design/` contains a complete semantic contract, alongside the authored `contracts/backend/design/` and `contracts/backend/openapi/` contracts:

- `README.md` — boundary roles (auth provider / backend adapter / app-core / platform / backend side), status, alignment notes, local-user rules.
- `model.md` — language-neutral records with opaque identifiers (`ConnectionId`, `OptionId`, `AttemptId`, `sessionRef`, opaque `userId`); `AuthStep` state machine (credentials/challenge/redirect/completed/failed/cancelled); **closed `ErrorCategory` enum** (unreachable, network_failure, invalid_credentials, cancelled, denied, account_unavailable, unauthorized, mfa_timeout, auth_options_changed, unsupported, session_expired, internal) that "MUST NOT carry raw backend text"; explicit invariants ("Restore ≠ validate", expiry recoverable in place, sign-out local-clear-first, isolation by `(connectionId, userId)`, auth-is-not-the-adapter incl. the private-runtime/data-only-capability pattern); variant mappings for GReader/local/self-hosted plus an informative survey table of other servers (Miniflux, TT-RSS, CommaFeed, Nextcloud News, Yarr) proving the contract flexes without new behaviors.
- `conformance.md` — numbered cases AC-01…AC-30 + per-variant coverage (GR-01, LOC-01, …) and "research pattern checks" tying observed provider patterns to cases.
- Implementation alignment: `apps/reader/core/src/lib.rs` realizes this as Rust newtypes (`ConnectionId(pub String)`, …), serde-tagged enums, and an `async_trait` `AuthProvider`; the workspace has `otium-greader-{auth,runtime,adapter}` crates; runtime exposes a **data-only `DataClient` capability** to the adapter; `contracts/backend/design/` defines the backend semantic model and conformance cases, and `contracts/backend/openapi/` defines and validates the pre-release v1 wire contract.

### 1.3 Domain vocabulary and rules the contract must serve (observed from corpus)

From `docs/requirements.md`, `docs/experience/content-controls.md`, `docs/glossary.md`:

- **Entities:** Source feed (subscription); Article (content in Reader) / Card (article as listed); Feed/Later/Favourites/Dismissed/Source-view/Reader as *lists/screens*, not entities; Read state (unread / in progress / read); Reading progress (position + quiet indicator); Read later/Deferred; Starred; Dismissed; Reading settings; Feed controls / Source controls.
- **Content-control precedence (six layers):** Dismissed (permanent exclude, shown only on Dismissed) → Read later (Feed-excluded only) → Include in Feed (per source, Feed only) → Show read (per list) → First X per feed (Feed-only cap, global + per-source override) → libraries (Favourites/Source view/Later sections) independent of Feed. "Dismissed always wins."
- **No-count law:** no unread/hidden/omitted counts or percentages anywhere, including API values the UI would be tempted to display (`FEED-01`, CUR rules; PLAT-01 extends it to window titles/badges).
- **State independence:** dismiss/defer/star/reading-state/progress are orthogonal; every change preserves the others (`DIS-01`, `LATER-01`, `FAV-04`…).
- **Manual-only refresh:** explicit refresh on Feed/Source only; restore-as-you-left (`FEED-06/10`); no automation over feed/attention (`FEED-11`).
- **Offline:** optimistic local application, queued replay, rollback on failure, no per-item pending markers, no duplicate effects from repeated taps (`PLAT-02`, `READ-08`, `DIS-05`).
- **Deferred scope (documented room for growth):** Add feed + advanced per-feed options (ADD-01…10, full FreshRSS capability coverage incl. feed-derived filtering CUR-12), OPML (ONB-07, "Post-Version 0 if ever"), rules/faceted filtering + subscription levels (`CUR-12`, Tier 2/3 in content-controls.md, OQ-32), tags (deferred entirely, `docs/decisions.md` OQ-19), categories (OQ-20), search ("not first release", content-controls.md), share (later scope). Preferences migration semantics are already spelled out (CUR-13, backend.md).

### 1.4 Where the docs deliberately leave room (gaps this research targets)

1. `contracts/backend/design/` and `contracts/backend/openapi/` define the backend semantic model, conformance cases, and wire contract that this research called for.
2. Backend **error taxonomy** undefined (Auth has one; backend.md just says "structured errors for plain-language UI" + partial success).
3. Backend **capability metadata** shape undefined ("backend exposes server-side prefs availability, …").
4. **Identifier semantics** for the backend side: backend.md demands "stable article identity" and opaque handles, but no model defines them; auth contract shows the house style (opaque newtypes).
5. **Change/state reconciliation shape** undefined: "state changes from another device may reconcile quietly" — no delta/sync vocabulary.
6. **Storage authority matrix** implied but not tabulated (which state facet is authoritative where, per variant).
7. Migration between storage modes specified only for the prefs case (FreshRSS extension activation/removal); general local↔server movement (e.g., GReader→self-hosted export/import) is unspecified.

---

## 2. External patterns (observed, with sources)

### 2.1 Sync and reference architectures

**Transactional outbox + idempotent consumers** — [microservices.io, "Pattern: Transactional outbox"](https://microservices.io/patterns/data/transactional-outbox.html) (fetched): a service stores the message in its own database *as part of the transaction* that updates business data; a relay publishes afterward. Consequence documented there: the relay "might publish a message more than once… a message consumer must be idempotent, perhaps by tracking the IDs of the messages that it has already processed." Directly validates Otium's offline-queue design: local state write + queue append in one local transaction, replay-safe server operations keyed by client intent ids.

**JMAP (RFC 8620 core, RFC 8621 mail)** — verified via jmap.io's [crash course](https://jmap.io/crash-course/) and [client guide](https://jmap.io/client/) (the site's spec index confirms RFC 8620 = "generic JMAP protocol for efficiently querying, fetching, and modifying JSON data, with push notifications and fast resync"). Observed mechanisms worth borrowing conceptually:

- **Capability negotiation + discovery in one object:** the session object carries `capabilities` (per-extension parameters), `accounts`, per-account `accountCapabilities`, and `primaryAccounts`; every method call takes an explicit `accountId`; the request's `using` array declares which capabilities the client will rely on. This is the cleanest verified precedent for Otium's "capability metadata + graceful degradation."
- **Multi-account in one session:** a single login "may have access to multiple accounts"; methods address data through `accountId` — precedent for per-user scope keys crossing the contract.
- **State strings + `/changes`:** every fetch returns a `state` (e.g. `"state": "123"`); `Type/changes` with `sinceState` returns `oldState/newState/created/destroyed/updated/updatedProperties`; queries have their own `queryState` and `Email/queryChanges` with `sinceQueryState/maxChanges/upToId`; exceeding `maxChanges` yields a `tooManyChanges` error whose documented recovery is to drop the affected cache segment and re-query. `canCalculateChanges` tells the client whether delta calculation is even supported.
- **Sparse-cache philosophy:** "JMAP methods tend not to perform multiple jobs" (query returns ids; `/get` fetches objects); ids chained within one request via result references; paging by `position`/`limit`.
- **Mutability discipline:** in the guide's resync logic, "since only the flags and mailboxes it belongs to are mutable, the data you need to fetch can be reduced" — immutable content + small mutable flag facet.
- **Optimistic apply then reconcile:** for moves, the guide says apply "the effects we think the changes will have instantly", and on next resync "undo the preemptive changes made above and apply the real changes" — the exact optimistic-rollback shape Otium's UX already mandates.
- **Stable roles, not names:** "you should always use the role attribute, as names may be localised (or even different between different servers…)" — a verified precedent for exposing stable semantic identifiers and treating display labels as presentation.

**Feedbin API v2** — verified from [feedbin-api README](https://github.com/feedbin/feedbin-api/blob/master/README.md), [unread-entries](https://github.com/feedbin/feedbin-api/blob/master/content/unread-entries.md), [taggings](https://github.com/feedbin/feedbin-api/blob/master/content/taggings.md):

- Read/star state managed as **id-set deltas**: `POST /v2/unread_entries.json` marks ids unread, `DELETE` marks read; limit 1,000 ids/request; the response "will contain all of the entry_ids that were successfully marked", and "if any ids that were sent are not returned… the user no longer has access" — a real, verified **partial-success echo** precedent.
- Ids are plain integers; content fetch is batched (`entries.json?ids=…`, max 100); pagination via `Link` headers (`first/prev/next/last`) + `per_page`; `X-Feedbin-Record-Count` reports totals (an internal-API count Otium-style adapters would have to refuse to surface).
- High-resolution ISO 8601 timestamps with an explicit warning that rounding a `since` cursor "will most likely cause duplicates" — evidence for opaque, server-issued cursors instead of client-round timestamps.
- HTTP caching via `ETag`/`Last-Modified`/`304` for list endpoints.
- Tags exist as a separate `taggings` resource (`feed_id` + `name`) — i.e., even "tags" in the dominant hosted API are per-feed groupings, confirming Otium's decision to keep tags out of the core model until researched.
- The API object list (README) includes `Updated Entries`, `Recently Read Entries`, `Imports`, `Saved Searches`, `Icons` — existence verified from the index; semantics not fetched this session.

**Local-first software** (Ink & Switch, Kleppmann et al.) — **not fetched this session** (inkandswitch.com returned empty responses on three attempts, incl. the PDF). It remains the canonical citation for "you own your data, in spite of the cloud" and CRDT-based sync; flagged in §8 as follow-up reading before any final storage-ownership decision. Nothing in this report relies on its content.

### 2.2 Reader-local storage and identity models

**NetNewsWire** (Ranchero-Software/NetNewsWire, `Technotes/`):

- [`ArticlesAndStatuses.markdown`](https://github.com/Ranchero-Software/NetNewsWire/blob/main/Technotes/ArticlesAndStatuses.markdown) (fetched): "`Article` is an immutable struct; an `ArticleStatus` is a mutable object", stored in separate `articles`/`statuses` tables (`articleID`, `read`, `starred`, `dateArrived`). Two documented reasons: (1) **syncing** — "the app might learn about statuses for articles it hasn't seen yet… store those statuses without having to have their corresponding articles"; (2) **identity across disappearance** — old read articles are deleted but statuses are kept much longer; if a no-pubDate article re-appears, the retained `dateArrived` proves it is old, not new.
  → Verified precedent for exactly the shape Otium needs: immutable content table + long-lived mutable personal-state table that can arrive before/outlive content, with adapter-side identity bookkeeping for "same item re-published".
- [`Accounts.markdown`](https://github.com/Ranchero-Software/NetNewsWire/blob/main/Technotes/Accounts.markdown) (fetched): multiple accounts always exist ("There is always a default local account"); per-account folder contains `Settings.plist`, `DB.sqlite3` (articles + statuses), `FeedMetadata.plist` ("feed attributes that don't belong in a traditional OPML file"), `Subscriptions.opml` ("a traditional OPML file listing the account's feeds and folders"), plus `Sync.sqlite3` for sync info; the `Account` class "may not be subclassed — instead, there's an AccountDelegate protocol"; passwords live in the Keychain; account deletion is confirmed and wipes the folder; inactive accounts keep data on disk.
  → Verified precedent for: per-scope storage partitioning (Otium's `(connectionId, userId)`), a protocol/delegate (capability) boundary instead of type-switching, OPML as the interoperable subscription serialization alongside richer private metadata, secrets outside general storage.

### 2.3 Wire-format evolution and error models

- **RFC 9457, Problem Details for HTTP APIs** (obsoletes 7807; fetched via [datatracker](https://datatracker.ietf.org/doc/rfc9457/)): `application/problem+json` with `type` (URI, "primary identifier" of the problem), advisory `status`, `title`, occurrence `detail`, `instance`; new problem types MUST document type URI + title + status; **"Clients consuming problem details MUST ignore any such extensions that they don't recognize; this allows problem types to evolve"**; "consumers SHOULD NOT parse the 'detail' member for information; extensions are more suitable". This is the standard-shaped version of what Auth's contract already does with its closed category enum, and the right wire encoding for Otium's own HTTP backend errors.
- **RFC 7396, JSON Merge Patch** (fetched): patch-by-example; members absent from target are added, present members replaced, **`null` means removal**; explicit limitation: "not appropriate for all JSON syntaxes" (cannot patch inside arrays partially). Useful for preference/partial updates, with the array caveat noted.
- **Protocol Buffers evolution rules** ([proto2 language guide](https://protobuf.dev/programming-guides/proto2/), fetched): adding fields is safe ("old binaries simply ignore the new field"); removing is safe only if the number/name is **reserved** ("The same field number must not be used again"; reuse "makes decoding wire-format messages ambiguous… data corruption"); **"Proto2 messages preserve unknown fields"**, but serializing to JSON can *lose* unknown fields — a direct warning that any JSON wire/storage layer needs tolerate-unknown deserialization to keep evolution safe; removing enum values is breaking; enums should start at `UNSPECIFIED = 0` so unknown values are tolerated rather than fatal.
- Together these give a verified, standard pattern set for **additive-only schema evolution**: reserve-and-never-reuse identifiers, ignore-unknown readers, typed extension points, versioned capability gates.

### 2.4 Backend-specific API facts already verified by the repo (provenance: `docs/foundations/technical/research/backend-and-auth.md`, verified there; not re-fetched this session)

- FreshRSS GReader API: `ClientLogin` with username + per-user **API password** only; `Authorization: GoogleLogin auth=…`; web access-control mode never authorizes the API (FreshRSS 1.31.0 Docker prototype check). FreshRSS extensions can expose endpoints via the `ApiMisc` hook (`p/api/misc.php`), unauthenticated by default — the extension must enforce access itself. (Sources listed in repo research: FreshRSS developer/admin manuals, `p/api/greader.php`, `.htaccess`, Docker conf.)
- `greader_api` 0.8.0 crate (GPL-3.0-or-later, MSRV 1.88, used by NewsFlash): login/auth helpers, subscriptions, stream/items, tags, preferences, OPML; embeds `AuthData::Google` and **auto-retries rejected requests via stored-credential relogin** — which Otium's runtime deliberately suppresses so expiry surfaces as `SessionExpired` (repo research + runtime README). It also exposes unread-count helpers/models that Otium must never call or surface.
- Miniflux: REST API with API keys/Basic; rule-based filtering (block/keep by title/URL/content/author/tags/date, global/per-feed), categories, OPML import, full-text extraction — the concrete precedent for the Tier-2/Tier-3 control backlog (repo research, miniflux.app docs).
- CommaFeed: unauthenticated server info reports whether OIDC is enabled — a small verified precedent for backend metadata/capability discovery (repo research).

### 2.5 What was *not* verifiable this session (honesty list)

- opml.org (OPML 2.0 spec) unreachable; the canonical spec text was not re-read. OPML's role as the portable subscription format is nonetheless supported by the verified NetNewsWire account layout (`Subscriptions.opml` alongside richer private metadata). `scripting/opml` README confirms the ecosystem moved to `daveOpml`/`opmlPackage` toolkits.
- Ink & Switch "Local-first software" — not fetched (see §2.1).
- Newsboat, Thunderbird/JMAP-client internals, NewsFlash plugin internals — not examined; no claims made about them.

---

## 3. [Proposal] Canonical domain & capability contract

This section is a proposal for what `contracts/backend/design/{README,model,conformance}.md` should contain, mirroring the Auth contract's proven structure. It is semantic only: no wire format, no storage schema, no stack choices (per `maintenance.md` and the technical docs' status lines).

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

All records are scoped by **`Scope = (connectionId, userId)`** inherited from the Auth contract. Identifiers are opaque strings wrapped in distinct types (house style from `apps/reader/core/src/lib.rs`); they are valid only within their scope, never joinable across scopes.

- **`SourceId`, `Source`** — stable handle + display metadata (name, icon/site reference) + settings summary (Include-in-Feed, First-X override state as *values*, per backend.md's "settings summary"). Source identity is backend-scoped; renaming locally is presentation.
- **`ArticleId`** — stable opaque handle "across refreshes/updates" (backend.md). Each adapter additionally maintains a private **`contentKey`** (its own notion of "same item", e.g. derived from stable feed item ids or a canonical link) to satisfy "dismissal survives publisher edit/re-publication" and the NetNewsWire re-appearance problem. `contentKey` never crosses to UI and is not part of the app-visible contract — it is adapter-internal bookkeeping (observed precedent: NetNewsWire's retained statuses with `dateArrived`).
- **`ArticleContent`** (immutable per `ArticleId` version) — title, published time, rendered/readable content when available, excerpt inputs, word count/read-time *inputs* ("never invent when unavailable"), outline headings, footnote targets, original link, enclosure/media presence when the backend exposes it.
- **`ArticleState`** (mutable facet) — `readingState ∈ {unread, inProgress, read}`; `progressPosition?`; `deferred: bool`; `starred: bool`; `dismissed: bool` + `dismissedAt?`; per-facet updated timestamps. Written only by commands; invariant set mirrors DIS/LATER/FAV rules (dismiss/restore/defer/star never mutate the other facets).
- **`ReadingSignals`** — the OQ-42 record (firstOpenedAt, lastOpenedAt, position tracker + updateTime, completion/manual-override source), stored and transmitted separately from the heuristic; contract marks it resume/detection-only with the privacy forbiddances.
- **`ListQuery`** — a closed enumeration of list specs (`feed`, `laterReadLater`, `laterInProgress`, `favourites`, `dismissed`, `source{sourceId}`) whose filter semantics are *fixed by the contract* (the six-layer precedence), with parameters: `showRead: bool`, cursor, pageSize. Ordering per list is contract-fixed (newest-first; Later sections savedAt/lastReadAt; Dismissed dismissedAt). The user-facing app/UI contract MUST NOT expose unread-count aggregates; counts may exist internally in adapter/storage models if useful but never in user-visible display models (testable at the UI/display boundary — see §6).
- **`Preferences`** — grouped typed records: presentation controls (showRead per list default, firstXGlobal `all|preset(n)|custom(n)`, firstXOverrides per source, includeInFeed per source), reading settings (preset, textSize, lineSpacing, pageWidth, typeface incl. accessibility option, showProgress, immersive), account flags (gestureHintDismissed, onboarding state when in scope). Every group carries `syncCapability: serverSync|deviceLocal` resolved from capability metadata; semantics of reset are contract-fixed ("Reset presentation settings" scope).
- **`Capabilities`** — a map of semantic capability ids → parameter records, e.g. `serverPreferenceSync{}`, `addSource{discovery, preview, advancedOptions}`, `feedDerivedFiltering{}`, `rules{}`, `subscriptionLevels{}`, `opmlImport{}`, `opmlExport{}`, `tags{}` (reserved, unused until researched). Capability ids are Otium-semantic strings with additive-only registry rules (§5). Every adapter reports the *same* vocabulary; absence + plain-language explanation strings are the degradation path. **No capability for unread counts may ever be registered** (contract-level MUST NOT).
- **`OperationResult`** — per-command outcome supporting partial success: applied set / rejected set with per-item closed reasons (Feedbin's echo-what-succeeded, generalized; backend.md's "partial success where meaningful").

### 3.3 Proposed operations

*Queries* (no state change): `listSources`, `listArticles(ListQuery) → Page<ArticleCard>{cursor, items, perItemState}`, `getArticleContent(ArticleId)`, `getReadingSignals(ArticleId)`, `describeCapabilities()`, `describeFirstRunState()`.

*Commands* (idempotent, intent-keyed): `markRead(ArticleIds, read: bool)`, `updateProgress(ArticleId, signals+state delta)`, `setDeferred(ids, deferred)`, `setStarred(ids, starred)`, `setDismissed(ids, dismissed)` (+restore), `applyPreferences(group, patch)` (merge-patch-style semantics per RFC 7396, null = unset where applicable), future: `addSource`, `updateSource`, `importSubscriptions`, export.

Every command carries a client-generated **`intentId`** (like the auth contract's `attemptId`); adapters MUST make replay of the same intent a no-op and MUST implement "latest intent wins" per facet for quick toggles (backend.md). Commands return `OperationResult` or a closed error.

### 3.4 Proposed error taxonomy (`BackendErrorCategory`, closed)

Mirrors Auth categories plus domain ones; raw backend text, HTML, and private content MUST NOT cross the boundary (parity with auth model.md §Errors):

`unreachable`, `networkFailure`, `sessionExpired` (adapter surfaces it; app re-authenticates through the Auth provider — Auth contract invariant 6 already fixes this handshake), `unauthorized`, `unsupported` (capability/backend version), `notFound`, `validation{fields?}`, `scopeConflict` (state moved to another scope/user), `storageUnavailable` (local backend), `quotaOrRateLimit?`, `partialFailure{OperationResult}`, `internal`.

For the Otium HTTP wire, each category maps to RFC 9457 problem types (`type` URIs under Otium's namespace), with structured extension members (e.g. rejected ids) that clients MUST ignore when unknown — combining the Auth pattern with the RFC's evolution rule.

### 3.5 What the contract deliberately does *not* include (anti-overreach, per maintenance.md "solve today's problem")

- No user-visible unread-count query/field/copy (product law); internal storage/use is allowed where useful but counts are never required and never displayed.
- No tags/categories/rules/OPML/search entities in the V0 model — only capability slots and reserved ids, gated behind Post-Version 0 direction (CUR-12/OQ-19/OQ-20/OQ-32). Feedbin's verified `taggings` shape and Miniflux's rules are implementation references when/if researched, not contract entities now.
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
| Three-state reading, progress, deferred, dismissed ("app-only") | **Device-authoritative**, persisted per user; adapter maps server subset read/star onto it | OQ (see §7): device unless extension adds Otium state endpoints | Device | Backend |
| Presentation prefs (Show read, First X, Include) | Device (explicit "saved on this device" note) | Backend (with backend.md migration rules) | Device | Backend |
| Reading settings, gesture-hint, onboarding | Device | Backend (same rules) | Device | Backend |
| Reading signals (OQ-42 record) | Device | Device/Backend — follow whatever authority ArticleState has there | Device | Backend |
| Offline queue / outbox | Device-only, always app-owned | Device-only | Device-only | Device-only |
| Per-user cache partition | Device-only, keyed `(connectionId, userId)` | same | same | same |

Rationale from evidence: NetNewsWire's per-account folders show device-authoritative local accounts and synced accounts coexisting behind one model; JMAP's accountId shows one contract spanning authorities; backend.md already fixes the *semantics* (identical UX) while leaving authority per-variant — the matrix just makes the implicit table explicit and is the single most important thing for `contracts/backend/design/model.md` to pin down. Note the GReader column is not "less capable": backend.md guarantees identical approved behavior via adapter-mapped app-only state; the matrix records *where truth lives*, which drives conflict policy and sign-out/migration behavior only.

### 4.2 Three communication channels (all observed rules preserved)

1. **Content channel (fetch):** only on explicit refresh; returns updated data without reload; pagination cursors opaque and server-issued where possible (Feedbin's `since`-rounding duplicate warning is the cautionary tale). Never triggered by sync/state reconciliation (backend.md; FEED-11).
2. **State reconciliation channel (quiet):** carries `ArticleState`/`Preferences` deltas between device and facet authority; never inserts/reorders content; may add state for articles not yet in cache (NetNewsWire statuses-before-articles verified pattern); idempotent, intent-keyed; deterministic per-facet last-writer-wins with intent timestamps ("latest intent wins for quick toggles"). Where an authority supports deltas (JMAP `/changes`-style), adapters may use them; `tooManyChanges`-style exhaustion falls back to targeted re-reads of affected facets.
3. **Outbox (replay):** local transaction = apply optimistically + append intent; relay replays in order; replay idempotent; partial success reconciles per-item (Feedbin echo pattern); failure rolls back affected UI with plain explanation (PLAT-02). Sign-out handles pending intents explicitly (AUTH-08's grouped confirmation).

### 4.3 Isolation and lifecycle

- Storage physically partitioned per scope `(connectionId, userId)` (NetNewsWire per-account folders; auth contract invariant 5). Sign-out clears credentials/session and keeps caches/queues/prefs hidden and isolated until the same user signs in again; account removal clears them (AUTH-05/06). Inactive/removed backends keep data only per explicit user choice (NetNewsWire's inactive-account precedent), refined by Otium's approved sign-out/removal semantics.
- Secrets and session material never live in general storage (Auth contract; NetNewsWire Keychain precedent; GReader runtime already token-gated).

---

## 5. [Proposal] Extensibility rationale and trade-offs

**Boundaries by change reason (not layers alone).** The repo already separates: auth provider / private runtime / backend adapter / app core / platform shell. The proposal keeps each change reason in one crate: *a new backend* = new adapter (+auth provider); *a new capability* = registry entry + optional typed record + adapter support bit + conformance cases; *a UX change* = app core/UI only. This matches maintenance.md's "code that looks alike but changes for different reasons stays separate."

**Capability metadata only where UX needs explanation.** Capabilities exist because the design mandates hide-or-explain degradation (backend.md). Ids stay opaque; adapters translate. The JMAP/CommaFeed precedents show discovery metadata is cheap and stable; the Auth contract's `auth_options_changed` shows the closed-vocabulary way to handle mid-session capability change — a backend analogue (`capabilities_changed`) is worth one error category.

**YAGNI guardrails (explicit non-goals now):** no generic rule engine, no query DSL, no plugin loading/dynamic discovery (adapters are compile-time crates), no CRDT layer (per-facet LWW matches the single-user-multi-device reality and Otium's calm determinism; CRDT literature remains unnecessary complexity per technical ethos KISS until a real requirement appears). Tags/rules/OPML occupy reserved capability ids only.

**Stable identifiers policy:** opaque strings; never reuse a semantic id for different meaning (protobuf's reserved-fields rule generalized); renames happen in display layers, never in ids (JMAP role-vs-name lesson); schema/enum evolution additive-only with ignored-unknown readers on every storage boundary (protobuf's JSON caveat).

**Trade-offs acknowledged:** a capability registry is more machinery than three hardcoded adapters would need; justified because backend.md already names six future capability families and mandates graceful degradation — the registry replaces what would otherwise become `match backendKind` branching in UI (the exact leakage backend.md forbids). Per-facet LWW can lose concurrent edits to the same facet on two devices (e.g., contradictory progress); accepted because the UX defines quick-toggle intents as latest-wins and progress conflicts resolve to deterministic resume state; revisit if multi-window/multi-device editing becomes real.

---

## 6. [Proposal] Migration, versioning & conformance strategy

**Contract versioning.** Semantic contract: additive-only within a major version; capability registry is the sanctioned extension point; removals/renames = new major version + adapter transition window. Wire contract (Otium HTTP, OpenAPI): additive fields; reserve retired field names/ids; problem-type URIs are the error vocabulary; unknown fields tolerated by readers everywhere (protobuf + RFC 9457 rules). Local storage schemas: expand-migrate-contract with reserved/deprecated markers, never reuse row-type keys; a migration guard per maintenance.md ("migrations get a guard").

**Storage-mode migration hooks.** backend.md already fixes the preference-migration algorithm (server-empty → migrate atomically; both-customized → one-time choice; failure → keep local + note + retry; removal → keep last-synced copy). [Proposal] generalize it into a reusable "authority transfer" procedure for any facet moving Device↔Backend, with: idempotent merge intents, deterministic precedence, keep-local-on-failure, and a per-user export/import bundle (subscriptions in an OPML-compatible form + private metadata record — the NetNewsWire folder layout is the verified existence proof that this split is practical) for future GReader→self-hosted moves (currently deferred, but the contract should not preclude it).

**Conformance suite (mirror of Auth's).** `contracts/backend/design/conformance.md` with numbered cases; proposed groups: scope isolation (`(connectionId, userId)` partitions; cross-scope ids rejected — AC-26 analogue), state-independence (dismiss preserves star/state/progress — DIS/LATER/FAV matrix as executable cases), idempotency & replay (duplicate intents, out-of-order replay, partial-success echoes), no user-visible-count check (user-facing display models/screens/components cannot present counts or guilt copy; internal backend/storage count fields are permitted and kept out of UI models), capability degradation (each capability off → hide/explain behavior, core behaviors usable), offline behaviors (queued replay, rollback, no per-item markers), session-expiry handoff (adapter surfaces `sessionExpired`, never self-re-authenticates — auth invariant 6), refresh semantics (no fetch without explicit trigger), pagination/identity stability (article identity across refresh; dismissal survives republication via adapter `contentKey` behavior), authority matrix per variant (GR-x/EXT-x/LOC-x/SELF-x variant coverage rows like auth's variant table). Implemented as a shared Rust test-suite crate exercised by every adapter with a backend-specific fixture layer, plus a reference in-memory backend for UI/app-core tests (fits technical ethos "integration tests at stable cut points").

**Crate layout (no changes proposed now; placement note only):** semantic contract types + traits live app-side (e.g., evolution of `apps/reader/core` alongside its auth half — it already hosts the auth model); adapters under `backends/implementations/*` implement them; the Otium HTTP wire stays in `contracts/backend/openapi/` with the shared HTTP adapter in `backends/http/`. Workspace GPL-3.0-or-later already covers the greader_api dependency reality recorded in repo research.

---

## 7. Open questions (candidates for `docs/decisions.md` / future contract work)

1. **Article identity strategy per adapter.** What exactly constitutes "same item" for dismissal-survival on GReader-compatible servers (server item id vs canonical link vs content fingerprint)? Needs a FreshRSS prototype check before the contract fixes `contentKey` requirements. *(Evidence gap; backend.md states the requirement, no verified mechanism yet.)*
2. **Extension-backend reading-state authority.** backend.md promises server-side *preferences* for the FreshRSS extension; whether app-only reading states move server-side there (or stay device) is unstated — affects the matrix's EXT column and the migration runbook. User decision needed.
3. **Where list filtering executes.** Show read/First X/Include semantics are fixed; should `ListQuery` parameters be evaluated by the backend (self-hosted) or by app core over cached data (GReader/local)? Contract could allow both with a capability flag, but that adds a dimension — recommend deciding per evidence from the first adapter spike.
4. **Is a delta/state-sync channel needed in the V0 contract at all**, given refresh-only fetching and quiet reconciliation? Minimum viable answer: define reconciliation semantics but leave transport/delta mechanics adapter-internal (JMAP-style `/changes` only if an authority actually offers it).
5. **Backend error category list** (§3.4) — needs sign-off, especially `quotaOrRateLimit` (keep or drop) and the partial-failure representation.
6. **Export/import bundle** for future cross-backend moves (format, whether OPML-only subscriptions suffice, where private metadata lives). Deferred with Add feed/OPML but the contract should not preclude it.
7. **Follow-up research:** fetch Ink & Switch "Local-first software" (unreachable this session) before finalizing ownership/CRDT trade-off wording; survey Newsboat's local-cache model and a JMAP client's resync implementation when designing the reconciliation channel; verify Feedbin `Updated Entries`/`Imports` semantics if import/export work starts.
8. **OPML spec re-verification** when OPML work begins (opml.org unreachable this session; NetNewsWire's `Subscriptions.opml` usage verified only as existence precedent).

---

## 8. Sources

### Otium (read this session, worktree `otium-auth`; paths repo-relative)

- `docs/foundations/technical/design/backend.md` (approved Backend doc)
- `docs/foundations/technical/design/auth.md` (approved Auth doc)
- `contracts/README.md`, `contracts/auth/design/{README,model,conformance}.md`, `contracts/backend/design/README.md`, `contracts/backend/openapi/README.md`
- `docs/requirements.md` (AUTH/FEED/GEST/DIS/FAV/READ/LATER/ADD/ONB/CUR/A11Y/PLAT + scope)
- `docs/experience/content-controls.md` (precedence model, control catalog, Tier 2/3)
- `docs/foundations/technical/research/backend-and-auth.md` (incl. FreshRSS/GReader API findings; greader_api 0.8.0; Miniflux/TT-RSS/CommaFeed/Nextcloud/Yarr survey; source-link list)
- `docs/decisions.md` (OQ-18/19/20/32/34/42/43), `docs/glossary.md`, `docs/foundations/technical/ethos.md`
- Implementation shape: root `Cargo.toml` (workspace members/lints), `apps/reader/core/src/lib.rs` (`AuthProvider`, opaque id newtypes), `apps/reader/core/Cargo.toml`, `backends/README.md`, `backends/implementations/**/README.md` (greader auth/runtime/adapter; DataClient capability), `backends/http/README.md`, `.agents/conventions/maintenance.md`

### External (fetched 2026-12-29)

- Microservices.io — Transactional outbox: https://microservices.io/patterns/data/transactional-outbox.html
- Feedbin API v2: https://github.com/feedbin/feedbin-api/blob/master/README.md · https://github.com/feedbin/feedbin-api/blob/master/content/unread-entries.md · https://github.com/feedbin/feedbin-api/blob/master/content/taggings.md
- NetNewsWire technotes: https://github.com/Ranchero-Software/NetNewsWire/blob/main/Technotes/ArticlesAndStatuses.markdown · https://github.com/Ranchero-Software/NetNewsWire/blob/main/Technotes/Accounts.markdown
- JMAP: https://jmap.io/spec/ (RFC 8620 core, RFC 8621 mail index) · https://jmap.io/crash-course/ · https://jmap.io/client/
- RFC 9457 Problem Details for HTTP APIs: https://datatracker.ietf.org/doc/rfc9457/
- RFC 7396 JSON Merge Patch: https://datatracker.ietf.org/doc/html/rfc7396.txt
- Protobuf proto2 language guide (Updating a Message Type / Unknown Fields): https://protobuf.dev/programming-guides/proto2/
- OPML ecosystem pointers (spec site unreachable): https://github.com/scripting/opml → https://github.com/scripting/daveOpml

### Flagged, not verified this session

- Ink & Switch, "Local-first software: You own your data, in spite of the cloud" — https://www.inkandswitch.com/local-first/ (fetch returned empty; see §7.7)
- OPML 2.0 canonical spec — http://opml.org/spec2 (unreachable)
- Repo-recorded facts (FreshRSS API mechanics, greader_api crate details, Miniflux/CommaFeed metadata) carry provenance from Otium's own verified `docs/foundations/technical/research/backend-and-auth.md` rather than a fresh fetch.
