# Backend model

Semantic model for the [Backend contract](README.md). Terms are language-neutral; no transport, wire format, or storage schema is implied. Normative keywords are **MUST**, **MUST NOT**, **SHOULD**, and **MAY**.

## 1. Terms and records

### Scope and handles

All records and operations are scoped to **`Scope = (connectionId, userId)`** from the [Auth contract](../../auth/design/README.md). A handle is valid only within its scope and MUST NOT resolve data from another connection, user, or backend.

- **`SourceId`** — opaque, stable, non-reused identifier for a source feed within a scope.
- **`ArticleId`** — opaque, stable, non-reused identifier for an article within a scope.
- **`FieldId`** — contract/operation-defined identifier used to report validation failures without raw backend text.
- **`OperationId`** — optional app-generated opaque identifier for a mutation intent; used for replay- and duplicate-detection. It is not a secret and carries no content.
- **`TargetId`** — a `SourceId` or `ArticleId` target of an operation, as defined by that operation.
- **`Cursor`** — opaque, backend-issued pagination token. Clients MUST NOT parse or construct cursors.

Handles carry no backend-specific meaning across the boundary. Backends return opaque handles; the app never derives behavior from their format.

### Article identity and content

Article identity is independent of mutable content:

- An **`ArticleId`** is stable across refreshes and content updates, survives backend-native handle changes where the adapter can reliably recognize the same source item, and MUST NOT be reused for a different article.
- **`ArticleContent`** is the article's content/metadata view. Refreshing or editing content MUST NOT replace its `ArticleId` or reset reader state.
- **`ArticleState`** and **`ReadingSignals`** are separate mutable records keyed by `ArticleId`.
- Adapters own the mapping between `ArticleId` and backend-native references. Backend-native handles are opaque, canonicalized per backend (for example equivalent GReader ID forms), and never exposed to the app.
- The adapter resolves incoming items by stable evidence, in this order: existing native reference, publisher-stable identifier when the backend exposes one, then source-scoped normalized permalink when publisher identity is unavailable. A recognized match reuses the existing `ArticleId` and records the new native alias. A strong logical reference (canonical native handle or publisher id) MUST resolve to at most one `ArticleId`; binding/insertion MUST be transactional/idempotent so concurrent or repeated ingestion cannot create duplicates for the same reference. Historical native aliases are retained where needed to recognize recrawls.
- Ambiguous or weak matches MUST NOT merge articles. A new article is created when the adapter cannot establish identity. Matching by title, date, or content similarity alone is not allowed for API backends.
- Missing items are not deletions: absence from a page, stream, or retention window MUST NOT erase `ArticleState`/`ReadingSignals`. Cross-feed copies remain separate articles unless an explicit cross-feed dedupe rule is approved later.

### Sources and cards

- **`Source`** — display metadata needed by cards, Source controls, Source view, and Feed controls: `sourceId`, `title`, optional site URL, feed URL, icon/favicon reference, and any source-level metadata the backend reliably provides. Missing metadata is omitted, never invented.
- **`ArticleSummary`** — card/list data: `articleId`, `sourceId`, title, published timestamp, optional excerpt, optional original link, reading state/progress summary, and independent `readLater`, `starred`, and `dismissed` flags. UI labels/copy are derived by the app, not supplied as backend strings.
- **`ArticlePage`** — `items` in contract-fixed order plus an optional opaque `nextCursor`. It MUST NOT contain total/unread/hidden/omitted counts or count-like aggregates.

### Article content

**`ArticleContent`** provides what Reader needs without inventing data:

- identity and display metadata: `articleId`, `sourceId`, title, optional authors, published time, optional updated time, original link, language;
- content available from the backend: rendered/readable content and/or summary when the backend provides it; link-only or unavailable content stays absent rather than fabricated;
- optional enclosures/media references, outline headings and footnote targets when derivable/present;
- word-count and read-time inputs or derived values only when derivable from available content; never estimated for link-only/missing content.

Sanitization, rendering, and style choices belong to the app/reader; content representation details are implementation decisions.

### Reader state

**`ArticleState`** contains independent facets:

- `readingState`: `unread`, `in_progress`, or `read` (three-state reading model);
- `progress`: optional reading position for resume/progress display, plus its update time; exact position representation is a reader/implementation detail stored opaquely;
- `readLater` (deferred): boolean;
- `starred`: boolean;
- `dismissed`: boolean, and `dismissedAt` when dismissed (needed for Dismissed ordering).

State semantics are fixed by the [Backend doc](../../../docs/foundations/technical/design/backend.md):

- Reading transitions unread → in progress → read come from the reader's first user-driven scroll and user-driven end detection; opening and leaving at the top stays unread; manual Mark as read / Mark as unread overrides; Mark as unread clears saved progress.
- Dismissed, deferred, starred, reading state, and progress are independent. Dismiss/restore, defer/un-defer, star/unstar, and content refresh MUST NOT change the other facets.
- Dismissed articles appear only in Dismissed, never in Feed, Later, Favourites, or Source view. Read later excludes an article from Feed only and places it in Later → Read later; it remains eligible in Source/Favourites. Dismissed wins over every other list rule.
- Lists follow the approved six-layer content-control semantics: Dismissed → Read later → Include in Feed → Show read → First X per source → independent libraries (Favourites, Source view, Later sections). Feed/Later/Favourites/Dismissed/Source orderings follow the Backend doc.

**`ReadingSignals`** is stored separately from the detection heuristic and contains only the signals needed for resume, ordering, detection, and manual-override provenance (for example first/last opened time, progress tracker/update time, completion/manual-override source). It MUST NOT be used for engagement analytics, recommendations, notifications, or profiling. Its exact storage layout and detection thresholds remain implementation/validation (OQ-42) details.

### List queries

**`ListQuery`** is a closed semantic query:

- kind: `feed`, `laterReadLater`, `laterInProgress`, `favourites`, `dismissed`, or `source{sourceId}`;
- optional `showRead` for the view (effective value from preferences/app control);
- optional opaque `cursor` and page size.

Filtering, ordering, and exclusions are contract-fixed by the Backend doc. A backend adapter MAY compute lists remotely or locally; results MUST be identical. No list response contains user-facing counts. Pagination is stable and cursor-based; clients MUST NOT rely on offsets.

### Preferences

**`Preferences`** is the typed, per-user preference record, grouped semantically:

- **Presentation controls:** `showRead` per page (Feed, Later, Favourites, Dismissed, Source view); First X global default (All/preset/custom) with per-source overrides (use default/All/number); Include in Feed per source.
- **Reading preferences:** reading preset, text size, line spacing, page width, reading typeface (including accessible options), progress visibility, immersive mode.
- **Account state:** gesture-hint dismissed state; Post-Version 0 onboarding state (`not_started` / `completed` / `skipped`) when in scope.

Rules:

- All preferences are per user and validated; invalid values return `validation` with field ids and leave prior values unchanged.
- Writes are idempotent/replay-safe; repeated/out-of-order writes for quick toggles resolve by latest intent where applicable.
- **Reset presentation settings** resets Include in Feed and First X/overrides only; it MUST NOT change reading state, progress, read later, starred, dismissed, gesture hint, or onboarding state.
- When a backend supports server-side preferences, the Backend doc's Post-Version 0 migration/reconciliation rules apply (server empty → migrate local atomically; local uncustomized → adopt server; both customized/differ → one-time reader choice; failure/offline → keep local/retry; extension removal → keep last-synced local copy; extension active → reconcile; sign-out keeps per-user local cache/prefs hidden; sign-in pulls/reconciles server prefs). These are idempotent and per user, with no notifications/badges/counts.
- `Capabilities` reports whether preferences sync server-side; when unavailable, prefs are device-local per user. The app may show the approved quiet device-local note.

### Capabilities

**`Capabilities`** is an additive map of semantic capability ids to typed metadata, reported per scope before operations. Initial capability families come from the approved Backend doc:

- `serverPreferences` — preferences are backend-synced vs device-local (observable Account note);
- future/Post-Version 0 families: `addSources` (discovery/preview/advanced options), `feedOptions`, `feedDerivedFiltering`, `rules`, `subscriptionLevels`; deferred features such as tags/OPML remain absent until approved.

Rules:

- An unavailable capability means dependent affordances are hidden or explained plainly; core Version 0 reading, state, lists, preferences, and explicit refresh remain usable.
- Unknown capability ids are ignored by older clients; adding a capability is additive. Capability meaning is never reused.
- Capability checks MUST NOT reintroduce user-visible counts, notifications, automatic refresh of saved content, or backend-specific concepts.
- If a previously reported capability disappears, operations relying on it return `unsupported`; the app can call `describeCapabilities` again.

### Errors and outcomes

A failure carries one closed **`BackendErrorCategory`** plus only category-specific metadata. It MUST NOT carry raw backend text, HTTP bodies/statuses, HTML, private content, credentials, or session material.

| Category | Meaning / app response |
| --- | --- |
| `unreachable` | Target cannot be reached (DNS/connect/invalid host). Keep cached content; offer retry. |
| `network_failure` | Transfer failed/interrupted/timed out after target was known. Keep cached content/queued intent; retry. |
| `unavailable` | Backend temporarily unavailable or failing server-side. Show unavailable note; retry later. |
| `rate_limited` | Backend temporarily rate-limited requests. Calm try-later; never show a countdown. |
| `session_expired` | Established session rejected. Hand off to Auth re-authentication; preserve context; adapter MUST NOT sign in. |
| `unauthorized` | Authenticated but not permitted/access not enabled. Explain access; do not loop re-auth. |
| `unsupported` | Operation/capability/version unsupported. Hide/explain; app may re-read capabilities. |
| `not_found` | Handle does not exist in scope (also used for cross-scope handles; no existence leak). Reconcile stale view without assuming broad server deletion. |
| `validation` | Invalid input/request. `fields` lists invalid `FieldId`s; no raw messages. |
| `storage_unavailable` | Local account storage cannot be read/written. Quiet local-storage error; never silently discard state. |
| `cancelled` | Operation cancelled by app/user/OS. Leave prior state intact; no error copy required. |
| `conflict` | Target/revision changed concurrently (stale revision/optimistic concurrency). Reconcile/retry; not auth. |
| `internal` | Unexpected adapter/provider failure. Generic plain-language copy; details stay internal. |

Category-specific metadata:

- `validation { fields: [FieldId] }` — field ids only, no raw messages.
- `rate_limited { retryAfter?: Duration }` and `unavailable { retryAfter?: Duration }` — relative delay normalized by the adapter from backend `Retry-After`/equivalent; absent when unknown; never an absolute wall-clock time. The app uses it to avoid immediate duplicate calls and to retry an explicit user-initiated refresh only while the total wait stays under a sub-5-second cutoff with bounded attempts; it never auto-retries list reads or an initial snapshot ensure and never shows a timer or countdown.

Adapters MUST NOT use Auth-flow categories (`invalid_credentials`, `mfa_timeout`, `denied`, `auth_options_changed`, etc.) from this contract.

**Batch results** use:

- **`OperationOutcome`** — `applied: [TargetId]` and `rejected: [{ target: TargetId, error: BackendError }]`.

A top-level `BackendError` means the whole operation could not run or complete (network/auth/storage failure). If the operation ran and some targets succeeded, it returns `Ok(OperationOutcome)` with per-target rejections so the app rolls back only rejected targets. `partial_failure` is not an error category.

## 2. Operations

All operations are asynchronous in spirit; blocking/threading/transport choices are implementation details. Mutating operations are idempotent by absolute target values and MAY carry `operationId` for duplicate-intent suppression; replaying the same intent produces one logical effect.

### Queries

- **`describeCapabilities() -> Capabilities`**
  - Reports current semantic capabilities for the scope. MUST NOT fetch reader content or mutate state.

- **`listSources() -> [Source]`**
  - Lists sources for the scope. Version 0 reads sources present on the backend; no Add-source operation exists in Version 0.

- **`listArticles(ListQuery) -> ArticlePage`**
  - Applies contract-fixed list semantics and ordering; returns summaries + state flags with an opaque cursor. MUST NOT contain counts. MUST NOT fetch/insert new content on its own.

- **`getArticleContent(ArticleId) -> ArticleContent`**
  - Returns content/metadata or an error; missing content is omitted, never invented. Does not alter state.

- **`getArticleReading(ArticleId) -> { state: ArticleState, signals: ReadingSignals }`**
  - Returns durable reader state and reading signals for resume/ordering/detection. Privacy restrictions apply.

- **`getPreferences() -> Preferences`**
  - Returns per-user preferences from the active authority (backend or device-local per capability).

### Commands

- **`markRead(articleIds, operationId?) -> OperationOutcome`**
  - Sets reading state to `read` for each target; preserves later/star/dismissed/progress per state-independence rules; idempotent.

- **`markUnread(articleIds, operationId?) -> OperationOutcome`**
  - Sets reading state to `unread` and clears saved progress; preserves other facets. Idempotent.

- **`updateReading(articleId, ReadingUpdate, operationId?) -> ArticleState`**
  - Stores reader-detected progress/state/signals (for example transition to `in_progress` or `read`, position update, first/last-opened timestamps, completion/manual-override source). Adapter persists; it does not implement scroll detection. MUST preserve other facets and be idempotent/replay-safe.

- **`setDeferred(articleIds, deferred: bool, operationId?) -> OperationOutcome`**
  - Read later/defer or un-defer. Does not change reading/progress/star/dismiss.

- **`setStarred(articleIds, starred: bool, operationId?) -> OperationOutcome`**
  - Star/unstar. Does not change other facets.

- **`setDismissed(articleIds, dismissed: bool, operationId?) -> OperationOutcome`**
  - Dismiss/restore. Does not change reading/progress/later/star.

- **`updatePreferences(patch: PreferencesPatch, operationId?) -> Preferences`**
  - Applies a validated partial update (omitted fields unchanged; explicit unset allowed where defined); returns resulting validated preferences. No-op on validation failure.

- **`resetPresentationSettings(operationId?) -> Preferences`**
  - Resets Include in Feed and First X/overrides only; never other preferences or reader state.

- **`ensureInitialSnapshot() -> OperationOutcome`**
  - Fetches and stores the initial snapshot once when no local snapshot exists for the account; no-op when a snapshot already exists. The app invokes it only for a first Feed load with no saved snapshot, after Auth validates or renews the session, and surfaces failure as the normal error + retry. It never refreshes an existing snapshot.
- **`refresh(sourceIds?: [SourceId]) -> OperationOutcome`**
  - Fetches new content for an explicit reader refresh. Runs only when explicitly invoked by the app/reader; returns per-source applied/rejected outcomes. No background/scheduled/automatic refresh behavior is implied. An explicit refresh may retry retryable unavailable/rate-limited failures within its sub-5-second `retryAfter` budget while reusing the same refresh attempt key so a lost response does not repeat completed server work; an initial snapshot ensure is not automatically retried. After it returns, list/content queries reflect updated data; UI preserves scroll/calm updates.

The CalmColumn app does not consume a public delta or cross-device state-reconciliation operation in Version 0. A new device starts from clean local state and obtains data through normal backend queries, explicit `refresh`, or the one-time `ensureInitialSnapshot` when no local snapshot exists. The HTTP wire contract defines an additive read-only delta sync endpoint for other clients and future adapter use without changing app content-fetch rules. Adapters MAY internally reconcile state changes exposed by the backend, but MUST NOT insert/fetch article content except through explicit `refresh` or `ensureInitialSnapshot`; any future reconciliation capability is additive and preserves these semantics. Future operations (add/edit sources, imports/exports, filters/rules, tags) are added additively with capabilities and approved design; they do not change the semantics above.

## 3. Invariants and lifecycle

1. **Scope isolation.** Every record/operation is scoped to `(connectionId, userId)`. Cross-scope handles are rejected (`not_found`/`unauthorized` without leaking existence). Sign-out clears credentials/session and active connection but keeps per-user local data (caches, queues, preferences, reader state) isolated and inaccessible until the same user signs in again; account removal clears it. The next user never sees prior data.
2. **Content vs state.** Identity is durable across content refresh; content updates never reset state; state mutations never mutate unrelated facets; missing/absent items do not delete state.
3. **List semantics.** All lists use the contract-fixed precedence/filters/order above; filtering execution is implementation-defined; no list/error/record exposes user-visible counts.
4. **Explicit refresh and initial snapshot establishment.** Loading a saved snapshot, launch/resume with a saved snapshot, reconnect, state queries/mutations, list queries, preference writes, and background timing MUST NOT fetch or insert new content. Only explicit `refresh` may refresh content once a snapshot exists; a first Feed load with no local snapshot may run one initial snapshot ensure/fetch to establish it (failure surfaces the normal error + retry), and never auto-refreshes an existing snapshot. State changes from another device MAY reconcile quietly but MUST NOT insert/fetch content, change ordering, notify, or add counts.
5. **Offline/cache/queue.** Per-user cache and queued actions are app/core-owned; state changes apply optimistically, queue atomically with local state, replay idempotently, latest intent wins for quick toggles, failures roll back affected UI, and retries never duplicate effects. Backend remains source of truth for backend-synced state; local backend storage is source of truth. Queue replay is deterministic infrastructure, not attention automation.
6. **Auth handoff.** Adapters consume the Auth session/data capability; they never read credentials, log in, handle redirects/cookies, or sign out. Any rejected session becomes `session_expired`; the app invokes the Auth flow and preserves context; failed/cancelled re-auth keeps cached content visible/read-only for synced actions.
7. **Privacy.** No tracking/analytics/behavioural profiling; feeds/state/progress/preferences stay with the chosen backend/app cache. Reading signals are resume/detection only. No notifications of any kind. Word count/read time are quiet metadata, never countdowns/pressure.
8. **Storage authority.** The Backend adapter routes each domain to its authority; the app never branches on backend kind. Authority is internal to the adapter except observable capabilities (e.g., `serverPreferences`). Cache/outbox are always app/local; backend-authoritative domains are rebuilt/kept per backend; device-authoritative domains are durable locally and exportable. Per-account storage is isolated; sign-out/removal policies follow Auth.

## 4. Storage authority and variant mappings

The table records **authority** (where truth lives for durable reader data); it is not an app-visible branching mechanism. `Backend` means the adapter's authoritative store (remote server, or local backend's database). `Device` means per-user app-local durable storage managed for the adapter. `App cache/outbox` is always local and non-authoritative for server-backed data.

| Data class | GReader (V0 split store) | FreshRSS extension (V0 auth + pre-release v1 read-only API) | Fully local | Fully self-hosted |
| --- | --- | --- | --- | --- |
| Sources/subscriptions, article content/metadata | Backend + device cache | Backend + cache | Backend (local DB) | Backend + cache |
| Server-native read/starred | Backend | Backend | Backend (local DB) | Backend |
| Three-state reading, progress, read later, dismissed, reading signals | Device-authoritative; adapter merges with server read/star | Backend | Backend (local DB) | Backend |
| Preferences/content controls | Device (quiet device-local note) | Backend (migration rules apply) | Backend (local DB) | Backend |
| Offline queue/outbox | App/local only | App/local only | App/local (no remote sync) | App/local only |
| Credentials/sessions | Auth vault, separate | Auth vault/extension auth, separate | Auth local store, separate | Auth provider/server, separate |

- **GReader (Version 0):** shared GReader adapter serving the FreshRSS over GReader representation (`freshrss-greader`) through FreshRSS's standard API; other representations added after testing. Server provides sources/articles/content/read/star; app-local durable storage provides app-only states, reading signals, prefs, cache/outbox (device-authoritative and exportable); adapter combines them. Labels/tags are unexposed and MUST NOT be used to encode CalmColumn app state. Identity uses local `ArticleId` + adapter bindings (native canonical forms, publisher ID if available, normalized permalink fallback); missing items retain state; ambiguous matches create new articles. All counts are internal-only; user-visible counts are prohibited. Explicit refresh fetches through the client; a first-load snapshot ensure may fetch once when no local snapshot exists; no remote logout/session invention.
- **FreshRSS extension (Version 0 auth + pre-release v1 read-only API path):** native FreshRSS auth, direct OIDC/SSO redirect, and extension-enforced access/session rules are Version 0 through the generic FreshRSS ClientAuth bridge and `freshrss-extension`; the CalmColumn FreshRSS extension implements the pre-release v1 read-only HTTP subset for service/capabilities, paginated subscriptions, view-filtered sparse article summaries, bounded delta sync, conditional reads, and explicit/initial snapshot refresh, consumed by `calmcolumn-freshrss-adapter`. Full server-side reader state/writes, preferences, article content, export, and migration from GReader/plain FreshRSS remain deferred; the service requires both extensions, and Version 0 keeps preferences device-local while the Connect all-server copy remains the completed-backend target. When implemented, all durable reader state and preferences are backend-authoritative server-side from the start; FreshRSS auth stays in the FreshRSS Auth provider; extensions enforce FreshRSS access rules; migration preserves stable article identity/state where matchable.
- **Fully local backend (Version 0):** service representation `local` (`On this device`, no server address) serves the on-device backend; all data/users/preferences/state live in the per-user local backend database; multiple local users identified by username are isolated from start; network is used only for the first Feed snapshot fetch or explicit local feed refresh while saved snapshots restore offline; Version 0 has no Add source flow (reads sources already present on the backend; debug builds seed a source fixture); cache/export/backup are product obligations; Auth handles local users/session per Auth contract and OQ-34 (provisional username-only sign-in, no password).
- **Fully self-hosted backend (future):** server owns accounts/state/preferences per user from start; same approved semantics; HTTP wire contract is separate and later; no FreshRSS assumptions; Auth remains separate.

Other surveyed RSS/feed APIs are informative only; they are not approved variants or planned adapters. Their common core (subscriptions, entries, read/star, pagination) and optional features (folders, tags, prefs, search, rules, OPML, deltas, counts) map onto this contract via adapter-local storage and capability flags; details are in [the API survey](../../../docs/foundations/technical/research/reader-api-survey.md) and [Backend contract research](../../../docs/foundations/technical/research/backend-contract-architecture.md).

## 5. Evolution and prohibitions

- **Additive evolution:** add fields/capabilities/operations without renaming/reusing meanings; unknown capabilities and extension metadata are ignored by older clients; retired identifiers are never reused. A breaking semantic change requires a contract version rev.
- **No user-visible counts:** no list, record, error, capability, or UI-facing contract field may expose unread/hidden/omitted counts or count-like aggregates. Internal adapter/storage counts are allowed when useful, must never become required for correctness, and are kept out of user-facing models.
- **No backend leakage:** no backend-specific identifiers/concepts in app/UI; only opaque handles, provider-neutral records, capability ids, and closed error categories cross the boundary.
- **No automation:** no automatic fetch, refresh, mark, dismiss, notify, rank, or reorder. Every content/state change comes from an explicit reader action or deterministic infrastructure response (session validity, offline replay, or the one-time initial snapshot ensure when no local snapshot exists for a first Feed load, which never refreshes an existing snapshot).
- **No notifications/tracking/profiling:** never expose or use reader data for engagement optimisation, recommendations, notifications, or third-party tracking.
- **Open implementation/design questions** from research (for example progress-position format, sync-token retention, cache-retention/cleanup UX, exact local schema) do not change these semantics; they stay in [technical research notes](../../../docs/foundations/technical/research/README.md) / open questions until decided.
