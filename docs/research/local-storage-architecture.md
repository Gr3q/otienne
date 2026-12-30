> **Status:** Research report (2026-12-29) — cited evidence and proposals, not approved design direction. See [README](README.md) for review decisions taken after these reports; where a proposal conflicts with those or the approved [Auth](../foundations/technical/design/auth.md) / [Backend](../foundations/technical/design/backend.md) docs, the latter win.
>
> **Review decision:** Otium selected **one SQLite file per saved account plus a small app-global metadata DB**, superseding this report's initial single-database recommendation. The SQLite/Rust findings and schema principles still apply per account database. SQLite schema migrations use **refinery 0.10.0** with embedded per-database SQL files, its `refinery_schema_history` table, one initial V1 schema per database for pre-release (older databases without refinery history must be reset), and pre-migration `VACUUM INTO` snapshots for future migrations.

# Otium local storage architecture — research report

**Date:** 2026-12-29 · **Scope:** local SQLite storage architecture and schema principles for the three approved backend storage models (split store / full backend store / full local backend), the separate Auth vault, multi-account isolation, offline queueing, and Rust-side SQLite options.
**Method:** every external claim below was checked against official documentation or source in this session (sources listed with version/date at the end). Items are labelled **[Fact]** (verified, cited) or **[Recommendation]** (our design judgment). Where something could not be verified, it is explicitly marked **[Unverified]** or omitted. Grounded in the approved docs: `docs/foundations/technical/design/backend.md` and `auth.md` (Otium worktree, 2026-12 state).

---

## 1. Summary

- **One SQLite database file per device is the right physical shape for Otium**, with `account_id` scoping every reader-state row and credentials kept *outside* the database in the OS keychain/Auth vault. WAL journal mode, `foreign_keys=ON` per connection, and sequential file-format-versioned migrations cover the operational baseline. SQLite's own documentation — including its 2026 WAL-reset-bug disclosure (fixed in 3.51.3) and corruption guidance — supports this configuration and warns specifically against network/cloud-synced storage locations for WAL databases.
- **rusqlite 0.44.0 (bundled SQLite 3.55.0) in a Rust core crate is the best fit** for a Tauri 2 app whose storage lives in non-Tauri crates: sync, mature, no runtime requirement, official backup/restore API wrapper, and a standard async bridge (`tokio-rusqlite` 0.11) if needed. `rusqlite::Connection` is `Send` but deliberately **not** `Sync` (verified on docs.rs), which pushes designs toward one writer connection guarded by ownership (mutex/dedicated thread) — which matches SQLite's own single-writer model.
- **The schema should separate server-owned fields, app-owned state, and cache** at the *column* level (ownership flags per domain), so the same physical schema serves all three backend models. Every user-scoped row starts with `account_id`; article identity is (account, backend-stable id) with a local UUIDv7 surrogate for local-only entities.
- **Offline queue = transactional outbox.** The queue row must be written in the *same SQLite transaction* as the state change it reflects (microservices.io / Richardson / Debezium pattern), replayed in order, idempotent by design (RFC 9110 idempotent methods; the Backend doc already requires idempotent replay), with at-least-once delivery and duplicate tolerance.
- **Change tracking:** GReader itself offers timestamp-range + exclusion-tag cursors and opaque continuation tokens (verified from the Google Reader API wiki), Miniflux/Newsboat store per-feed `etag`/`last-modified` columns (verified from source), and JMAP RFC 8620 defines the canonical state-string/changes protocol including the "cannotCalculateChanges → invalidate cache" rule. Otium should store opaque sync cursors per stream, not invent semantics for them.
- **Comparable-reader lessons (verified from source):** FreshRSS `entry.id` is a monotonic time-based BIGINT with `UNIQUE(id_feed, guid)`; Miniflux scopes everything by `user_id` with `ON DELETE CASCADE` and uses `status ∈ {unread, read, removed}`; Newsboat versions its schema in a `metadata` table, appends sequential ALTER patches, keeps an etag/last-modified per feed, a soft-delete flag, and a `google_replay` outbox table (guid, state, ts) for queued sync actions.

---

## 2. Storage roles (the three models + vault)

Grounded in the approved Backend doc's variant table and Ownership sections; physical assignments are **[Recommendation]** built on those approved ownership rules.

| Storage | Model 1: Split store (GReader / plain FreshRSS, Version 0) | Model 2: Full backend (FreshRSS extension / self-hosted) | Model 3: Fully local backend |
| --- | --- | --- | --- |
| **Backend server** | Feeds/subscriptions, articles, read/unread, star. Source of truth for those. | Everything durable: subscriptions, articles, reading state, progress, read later, dismissed, starred, **and preferences** (Backend doc: "server-side preferences"). | None (no server). |
| **Local SQLite: durable store** | Authoritative for: read later, dismissed, reading progress/signals, Version 0 prefs (Backend doc: "local per user on device"), gesture-hint state. Cache for: subscriptions, article metadata/content, server read/star mirrors. | **Cache only** (+ offline queue). All durable state lives server-side; local rows are provisional until server-acked (dirty flags). | **Everything.** SQLite *is* the backend store; backup/export becomes a product obligation (Backend doc: "Local backend storage is source of truth"). |
| **Offline queue** | Actions touching server state (mark read/unread, star/unstar, future prefs) + app-state writes are local anyway. | All mutations queued; replay idempotent (Backend doc). | Mostly unnecessary locally; export/import replaces sync. |
| **Auth vault (OS keychain / Tauri-safe store)** | Server URL, account label, GReader API-password credential (Auth doc: Version 0 uses GReader API-password via `ClientLogin`). | Same, plus redirect/SSO session material where that backend lands. | Local user secrets if any. |

**[Fact — repo]** The Auth doc assigns to the app: "Backend connection selection … and local stored connection/session state", and on sign-out: "always clears that account's saved credentials/session material and active connection while leaving a credential-less saved-account entry and keeping per-user local data (caches, queues, settings, reader state) isolated and hidden until the same user signs in again. A no-auth backend has no session to end but still clears session material. Multiple saved accounts, users, or servers over time on one device stay fully isolated."
**[Recommendation]** Consequence for the schema: (a) secrets never in SQLite; (b) every table keyed by an opaque local `account_id`; (c) account removal must cascade-wipe all per-account rows in one transaction (foreign keys with `ON DELETE CASCADE`), while vault deletion is a separate step — so a crash between the two cannot leak credentials into a "signed-out" database or orphan data.

---

## 3. SQLite and Rust findings

### 3.1 SQLite core facts (official docs, sqlite.org)

- **WAL** (sqlite.org/wal.html): readers don't block the writer and vice-versa; one writer at a time; `PRAGMA journal_mode=WAL` is *persistent* across reopens; automatic checkpointing at 1000 pages by default; **"WAL does not work over a network filesystem"** and all processes must be on the same host (shared-memory wal-index). The WAL file "is part of the persistent state of the database and should be kept with the database if the database is copied or moved"; separating db and `-wal` "might become corrupted".
- **WAL-reset bug [Fact, current]**: a rare corruption bug existed in WAL mode from 3.7.0 through **3.51.2**, fixed in **3.51.3 (2026-03-13)** — "a data race … when there are two or more database connections open on the same file, in separate threads or processes, [which] attempt to write or checkpoint at the same instant". Relevant to bundling: the version you ship matters; currently bundled libsqlite3-sys master ships **3.55.0** (verified in `libsqlite3-sys/sqlite3/sqlite3.h`), and SQLite 3.55.0 was released 2026-12-07 (sqlite.org/news.html) — safely past the fix.
- **`synchronous`** (pragma.html): WAL + `NORMAL` "is safe from corruption … but WAL mode does lose durability" across power loss; it is called "the best balance between performance and safety for most applications running in WAL mode". `synchronous=OFF` risks corruption on OS crash/power loss (howtocorrupt.html §7). FULL adds a WAL sync per commit.
- **Transactions** (lang_transaction.html): `BEGIN IMMEDIATE` takes the write lock immediately (fails fast with SQLITE_BUSY rather than failing at upgrade time); DEFERRED read→write upgrade can fail with SQLITE_BUSY. Only one write transaction at a time; read transactions see a stable snapshot.
- **Foreign keys** (foreignkeys.html): "Foreign key constraints are disabled by default … must be enabled separately for each database connection" via `PRAGMA foreign_keys=ON`; pragma "is a no-op within a transaction". Index the child-key columns — "If these queries cannot use an index, they are forced to do a linear scan of the entire child table."
- **Migrations**: `PRAGMA user_version` is an application-owned integer at offset 60 of the header — "an integer that is available to applications to use however they want. SQLite makes no use of the user-version itself." (`schema_version` is for SQLite's internals; docs note it is "not recommended for application programs".) For anything beyond rename/add-column/drop-column, the documented **12-step ALTER procedure** (lang_altertable.html §8) — create new table → copy → drop old → rename *into* the final name, reconstruct indexes/triggers/views, `PRAGMA foreign_key_check`, all in one transaction — is the blessed route; the naive "rename old → create new" order can corrupt trigger/FK references. (SQLite 3.53.0, 2026-04-09, added `ALTER COLUMN SET/DROP NOT NULL`.)
- **Schema hardening**: STRICT tables (3.37.0) allow only INT/INTEGER/REAL/TEXT/BLOB/ANY and reject silent coercion; `integrity_check`/`quick_check` verify STRICT column types too. Index guidance (queryplanner.html): composite indexes serve both equality prefixes and ORDER BY; "your database schema should never contain two indices where one index is a prefix of the other"; covering indexes avoid table lookups entirely.
- **Dates** (lang_datefunc.html): no dedicated date type — store as ISO-8601 TEXT, Julian day, or **Unix timestamp** (seconds, or fractional with `subsec`); UTC internally.
- **Corruption & backup** (howtocorrupt.html): safe live-copy options are `sqlite3_rsync` (3.47.0+; rsync.html — "always generates a consistent copy"; WAL-mode-only restriction lifted in 3.50.0), **`VACUUM INTO 'filename'`**, and the backup API. Never delete/rename a hot `-journal`/`-wal`; never copy db without its journal/WAL; POSIX-lock hazards from third-party `close()` on the db file (3.51.0 added partial defenses); `PRAGMA synchronous=OFF` is a corruption vector.
- **Maintenance**: `PRAGMA optimize` is "the recommended way of running ANALYZE" since 3.46.0; run on connection close for short-lived connections, `optimize=0x10002` on open + periodically for long-lived ones, and after schema changes. `journal_size_limit` defaults to −1 (unbounded journal/WAL leftover growth after large transactions). `PRAGMA application_id` should be set when "SQLite as their application file-format" (registered IDs in magic.txt). `wal_checkpoint(TRUNCATE)` truncates the WAL to zero bytes.
- **FTS5** (fts5.html): virtual tables with MATCH queries, `ORDER BY rank` relevance, built-in tokenizers `unicode61` (default), `ascii`, `porter`, `trigram`; **external-content tables** (`content='table', content_rowid='col'`) index content stored in a normal table; prefix indexes via `prefix='2 3'`; `UNINDEXED` columns; `columnsize=0`, `detail` options to shrink the index. (Application-side note: external-content FTS requires keeping the index in sync on insert/update/delete — the official doc's standard mechanism is triggers; that part of my recollection was not re-verified this session, flagged per the no-invention rule.)
- **Encryption**: **SQLCipher** (zetetic.net/sqlcipher/design) = full SQLite build replacement (not a plugin), "transparent and on-the-fly encryption", **AES-256-CBC per 4096-byte page**, per-page random IV, **HMAC-SHA512** page authentication, **PBKDF2-HMAC-SHA512 key derivation with 256,000 iterations** (runtime-adjustable `PRAGMA kdf_iter`), raw-key mode supported; journal/WAL pages encrypted with the same key. Available in Rust via `libsqlite3-sys` features `bundled-sqlcipher` (pulls `sqlcipher-src` 4.5.x-line) and `bundled-sqlcipher-vendored-openssl` (verified feature list, libsqlite3-sys 0.41.0).

### 3.2 Rust libraries (docs.rs, retrieved 2026-12-29)

| Crate | Version | Model | SQLite notes | Migrations |
| --- | --- | --- | --- | --- |
| **rusqlite** | 0.44.0 | sync wrapper | Features: `bundled`, `backup` (Connection::backup/restore), `blob`, `functions`, `hooks`, `serialize`, `wal`, `load_extension`, `column_decltype`. `Connection`: **implements `Send`, auto-trait `!Sync`** (docs.rs trait list). Default busy_timeout 5000 ms (busy.rs docs). `pragma_update`, `transaction_with_behavior`, `savepoint`, `prepare_cached`, `wal_checkpoint_v2`, interrupt handle. Underlying libsqlite3-sys 0.41.0; bundled SQLite 3.55.0. | none built-in |
| **tokio-rusqlite** | 0.11.0 | async bridge for rusqlite | "A thread is spawned for each opened connection handle … `call` … provided function is boxed, sent to the thread through mpsc channel" — i.e., dedicated-connection actor. Cheap-to-clone handle. | — |
| **sqlx** | 0.9.1 | async, macros | SQLite driver is "runtime-agnostic, including its integration with the query macros", but **`SqlitePool` requires a runtime** for timeouts/management tasks (crate docs). Compile-time-checked `query!` family; `migrate` module + `migrate!` embed macro. Supports tokio/async-std. | built-in (`_sqlx_migrations`) |
| **diesel** | 2.4.1 | sync ORM + query builder | `sqlite` backend; requires libsqlite3 (bundle via libsqlite3-sys `bundled`). Compile-time schema via `table!` macros / `print-schema`; strong type-checked DSL; `upsert` (ON CONFLICT) module; r2d2 pooling. | diesel_migrations 2.4.0 |
| **diesel-async** | 0.10.1 | async extension | For SQLite it provides only **`SyncConnectionWrapper`** (`sqlite` feature) — i.e., sync connection wrapped for async contexts, not a native async driver (Postgres gets the fully-async connection). Pools: r2d2/bb8/mobc/deadpool. | via migrations harness |
| **refinery** | 0.10.0 | migration toolkit | "Currently, Postgres, Rusqlite, and Mysql are supported." Embeds migrations (`embed_migrations!`), files named `V{n}__name`; runner returns Report. | itself |

**[Recommendation]** For Otium's shape (Tauri 2 Rust core crate, no async runtime mandate inside storage, desktop+mobile, long-lived single-process app):

1. **rusqlite with the `bundled` feature** in a dedicated storage crate. Reasons: the storage API surface we need (pragmas, transactions with explicit behavior, savepoints, backup, FTS5 later) is all first-class; no runtime coupling in the core crate (Tauri's tokio stays at the shell boundary); `bundled` pins a known-good SQLite (3.55.0 today, post-WAL-reset-fix) so device SQLite libraries can't vary under us — matching the maintenance rule to guard where drift is silent and costly.
2. **One connection, one owner.** Because `Connection` is `Send`/`!Sync`, hold it in a dedicated owner: either a plain `Mutex<Connection>` accessed from blocking contexts, or a dedicated thread actor (tokio-rusqlite's design is exactly this, if async ergonomics are wanted at the shell). SQLite serializes writes anyway (lang_transaction.html), so a second connection buys nothing for us and reintroduces SQLITE_BUSY handling plus (historically) the multi-connection WAL races the 3.51.3 fix addresses. Keep transactions short; never hold a transaction across network I/O — the outbox exists precisely so the local commit and the server commit are decoupled.
3. **sqlx** would suit a server-heavy, async-first codebase, and its compile-time checked queries are attractive, but they pull a runtime requirement into the storage crate, need `sqlx prepare` offline-mode bookkeeping in CI, and SQLite-under-sqlx is a secondary citizen compared to Postgres. **diesel** gives the strongest compile-time guarantees but its `table!` schema sync and DSL are heavy for a schema we want to hand-tune (STRICT tables, partial indexes, FTS5 shadow tables) — DSL coverage of exotic SQLite features is thinner, and `diesel-async` SQLite is only a sync wrapper anyway. Neither is "wrong"; both add framework surface Otium doesn't need yet. Revisit only if query count explodes.
4. Migration tooling: refinery 0.10 works with rusqlite and embeds versioned SQL files — a reasonable standard choice. **[Recommendation]** Equally defensible (fewer dependencies): a small runner over embedded migration files that tracks applied versions in a `schema_migration` table and wraps each in a transaction. The non-negotiable parts are sequential immutable migrations + a recorded version, whichever tool provides them.

### 3.3 Placement & platform notes

- **[Fact]** WAL needs same-host shared memory and breaks on network filesystems (wal.html). **[Recommendation]** Store the database in the OS app-data directory (Tauri path API at the shell layer, passed into the core crate as a plain path); refuse/fall back gracefully if that path is on a network share; never place it in iCloud/Dropbox-syned folders (network-FS class + howtocorrupt §1.2/2.1 risks). Desktop and Android app-private dirs satisfy this.
- **[Fact]** WAL leaves `-wal`/`-shm` sidecars that "should be kept with the database if the database is copied or moved" (wal.html). **[Recommendation]** For backups/exports always use the consistent-copy mechanisms (`backup` API via rusqlite's `backup` feature, or `VACUUM INTO`) rather than file copies.
- **[Recommendation]** Connection setup on every open: `journal_mode=WAL` (persistent, but verify), `foreign_keys=ON`, `busy_timeout`, `synchronous=NORMAL`, `journal_size_limit` (e.g. a few MiB) to bound WAL growth after large refresh transactions, then `PRAGMA optimize=0x10002`; on close, `PRAGMA optimize` + checkpoint. Set `application_id` to a registered Otium ID when using the file as an application format. Keep a lightweight open-time sanity check (`PRAGMA quick_check` only on suspicion — it's O(N) vs integrity_check O(N·logN) per pragma.html) and a quarantine-then-recreate path for unrecoverable corruption, re-fetchable content notwithstanding (see §8).

---

## 4. Sync / offline patterns (authoritative sources)

**[Fact]** Transactional outbox (microservices.io "Pattern: Transactional outbox", a.k.a. *Application events*; Richardson, *Microservices Patterns* §3.3.7/§8.3.8; Debezium blog 2019-02-19): store the outgoing message **in the same local ACID transaction** that changes business data; a relay publishes afterward. Consequences documented there: messages are sent if-and-only-if the transaction commits; ordering per aggregate is preserved; delivery is **at-least-once**, so consumers must be idempotent ("The Message relay might publish a message more than once … a message consumer must be idempotent, perhaps by tracking the IDs of the messages that it has already processed"). Debezium's canonical outbox columns: `id` (uuid), `aggregatetype`, `aggregateid`, `type`, `payload` (jsonb) — uuid id exists "to detect any duplicate events".
**[Fact]** HTTP semantics (RFC 9110 §9.2.2): a method is idempotent "if the intended effect on the server of multiple identical requests with that method is the same as the effect for a single such request", and idempotent requests "can be repeated automatically if a communication failure occurs" — the license for replay. §13.1.2/§8.8.3: `ETag` + `If-None-Match` give conditional GET with 304 responses — the standard validator mechanism behind per-feed `etag`/`last_modified` columns (Miniflux, Newsboat both store exactly these, verified below).
**[Fact]** Change-token protocols: **JMAP RFC 8620 §5.1–5.2** — every data type exposes a `state` string; `/changes` takes `sinceState`, returns `oldState`/`newState`/`hasMoreChanges` plus `created`/`updated`/`destroyed` id lists; if the server can no longer calculate changes it returns `cannotCalculateChanges` and "The client MUST invalidate its Foo cache"; servers SHOULD support ~30 days of state history. This is the reference shape for "opaque sync cursor + delta fetch + fall back to full refetch".
**[Fact]** GReader API (Google Reader API wiki, mirrored in /tmp/opencode/research/greader-api-wiki): item lists are fetched with `xt` (exclude-tag, typically the read state), `ot`/`nt` (oldest/newst timestamp bounds), ranking `r`, `n` page size, and opaque `continuation` tokens (`c` → `continuation` attribute). Item IDs are 64-bit with long/short forms; the wiki advises: **"If at all possible, you should not attempt to do conversions between forms. Store IDs from responses as string blobs, and pass them back as is."** FreshRSS implements the mapping server-side (`Entry.php`: `'id' => 'tag:google.com,2005:reader/item/' . self::dec2hex($this->id())`).
**[Fact]** Conflict-resolution precedents: Couchbase Lite (docs.couchbase.com, current): default **last-write-wins** on local saves; on pull-replication conflicts a **tombstone (delete) always wins**, otherwise most-revisions/most-recent-timestamp wins, with custom resolvers available. Ink & Switch (*Local-first software*, Kleppmann et al., Onward! 2019) frames the ideals (no spinners, network optional, longevity, privacy, ownership) and reports from the Automerge prototypes that conflicts "are not as significant a problem as we feared" because most concurrent edits touch different properties — supporting the design choice of **splitting independent user states into independent fields** so conflicts mostly cannot arise.
**[Fact]** UUIDv7 (RFC 9562 §5.7, May 2024): 48-bit Unix-epoch-millisecond timestamp + random/counter bits; "Implementations SHOULD utilize UUIDv7 instead of UUIDv1 and UUIDv6 if possible"; monotonicity guidance for batch generation §6.2. Time-ordered, lexically sortable keys.
**[Unverified/flag]** I could not verify an *official* sqlite.org sync engine in this session; what exists and was verified is (a) the official `sqlite3_rsync` replica tool, and (b) third-party CRDT sync extensions (e.g. SQLite Cloud's sqlite-sync, sqliteai/sqlite-sync). Do not assume an official SQLite sync feature exists. CRDT-based sync is also explicitly *not* needed for Version 0 — our concurrency model is single-user-per-account with a server holding authoritative copies, which outbox+idempotent replay covers.

### 4.1 Recommended queue semantics **[Recommendations, each traceable to the above]**

- **Atomic enqueue:** every state mutation that must reach a server writes (a) the new local state and (b) one `queued_action` row in the *same* transaction (outbox). Crash between UI action and commit ⇒ neither happened; crash after commit ⇒ replay happens. This directly implements the Backend doc's "State changes … optimistic + queued offline; replay idempotent".
- **Ordering & idempotency:** monotonic per-account sequence (INTEGER PRIMARY KEY AUTOINCREMENT on an account-scoped table gives ordering; uniqueness via a per-op UUIDv7 `idempotency_key` carried to the server, Debezium-style). Ops for the same article must replay in enqueue order; ops for *different* articles are independent (isolated states again minimize interleaving hazards).
- **Idempotent ops by construction:** "set read=true", "set star=true" (absolute-target ops, not toggles) make replay safe per RFC 9110 §9.2.2 semantics — the Backend doc already specifies idempotent mark/star/dismiss operations. Store the *target value* in the payload, so N replays = 1 effect.
- **Tombstones:** two distinct needs. (1) *Deletes received from the server* — for a cache, deletion is just deletion; a tombstone is only needed if a later incremental sync could re-deliver the item (GReader re-delivery of old items is possible in principle; keeping a `first_seen`/window guard or re-checking against the exclusion-tag query handles it). (2) *Locally deleted synced entities* (future tags/rules) — record `deleted_at` (soft delete) until the delete op is acked, then hard-delete; this mirrors Couchbase's "delete wins" semantics deterministically.
- **Collapse/coalesce:** for quick toggles on one article, later intents supersede earlier unacked ones *only* when the payload is absolute ("set star=true" twice = one row update, keep earliest idempotency key + latest state). The Backend doc's "latest intent wins for quick toggles" maps to this, with the caveat that *independent* states (dismiss vs star vs read-later) are separate columns/rows and never collapse into each other.
- **Reconciliation when a store changes role** (Backend doc's Post-Version-0 prefs migration): local rows carry `dirty`/`synced_at`; on first server-pref availability: server empty ⇒ push local (migrate) atomically; server has values + local uncustomized ⇒ adopt server; both changed ⇒ the doc's one-time user choice. Same three-way rule generalizes to reading state if Model 2 ever takes it over: server-authoritative fields resolve to server values unless the server has never seen the entity, in which case the local value is pushed.
- **Cursors:** one row per (account, stream-kind) holding the opaque token plus validator mirrors (`etag`, `last_modified`) per feed, stored as received — string blobs, per the GReader wiki. A `cannotCalculateChanges`-equivalent (server resets, 404 on cursor) ⇒ mark cache suspect and do a full reconcile fetch on next *explicit* refresh (never an automatic one — repo rule).

---

## 5. Proposed logical schema (entity model)

**[Recommendation]** Single database, account-scoped rows. SQL sketch is illustrative; naming/style to match repo conventions at implementation time. STRICT tables throughout; FKs enforced; timestamps are Unix-epoch INTEGERs (UTC) per lang_datefunc storage options.

### 5.1 Identity & accounts

```sql
CREATE TABLE account (
  id            TEXT PRIMARY KEY,          -- local UUIDv7
  backend_kind  TEXT NOT NULL,             -- 'greader' | freshrss-extension | 'local' (opaque to UI)
  server_url    TEXT,                      -- NULL for local backend
  username      TEXT,                      -- non-secret display/lookup identity
  created_at    INTEGER NOT NULL,
  -- NO credentials here: Auth vault owns them (Auth doc)
);
```

- Local, stable, never reused (repo ID rule: never renumber; account ids immutable). Sign-out keeps per-user rows hidden and clears the vault entry; account removal deletes rows via cascade and the vault entry separately.
- **Ownership registry** — the piece that makes one schema serve all three models:

```sql
CREATE TABLE store_ownership (
  account_id  TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
  domain      TEXT NOT NULL,   -- 'reading_state' | 'star' | 'read_later' | 'dismissed'
                               -- | 'progress' | 'prefs' | 'subscriptions' | ...
  owner       TEXT NOT NULL CHECK (owner IN ('server','local')),
  PRIMARY KEY (account_id, domain)
);
```

Model 1: subscriptions/articles/reading_state/star = server; read_later/dismissed/progress/prefs = local. Model 2: everything server. Model 3: everything local. The adapter declares capabilities at connect time (Backend doc capability discovery); storage enforces nothing beyond recording it — queries consult ownership only at sync boundaries, keeping hot paths ownership-blind.

### 5.2 Feeds / subscriptions

```sql
CREATE TABLE feed (
  account_id     TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
  remote_id      TEXT NOT NULL,            -- backend id as opaque string (GReader wiki advice)
  url            TEXT NOT NULL,
  site_url       TEXT,
  title          TEXT NOT NULL,
  sort_title     TEXT,
  etag           TEXT, last_modified TEXT,  -- validators for conditional fetch (Miniflux/Newsboat pattern)
  last_refreshed INTEGER,
  include_in_feed INTEGER NOT NULL DEFAULT 1,   -- app-owned source setting (Backend doc)
  first_x_override INTEGER,                     -- NULL = use global
  attributes_json TEXT,                         -- opaque adapter extras (FreshRSS 'attributes' pattern)
  PRIMARY KEY (account_id, remote_id)
);
CREATE INDEX feed_list_idx ON feed(account_id, sort_title);
```

Lessons borrowed (verified sources): FreshRSS stores `url`, `website`, `priority`, ttl/mute, and JSON-ish `attributes` TEXT on feed (install.sql.sqlite.php); Miniflux adds `unique(user_id, feed_url)` and etag/last-modified columns; Newsboat keys feeds by `rssurl` and keeps `lastmodified`/`etag` (cache.cpp). **[Recommendation]** Keep a separate surrogate key only if local-only feeds ever exist (Model 3 add-feed) — then add `local_id UUIDv7` and treat `remote_id` as nullable; deferred until add-feed ships (Version 0 reads sources only).

### 5.3 Articles (metadata) and content

```sql
CREATE TABLE article (
  account_id   TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
  feed_remote  TEXT NOT NULL,
  remote_id    TEXT NOT NULL,               -- opaque, stable across refreshes (Backend doc)
  guid         TEXT,                        -- source guid where the adapter has one (FreshRSS UNIQUE(id_feed,guid) pattern)
  title TEXT NOT NULL, author TEXT, url TEXT NOT NULL,
  published_at INTEGER NOT NULL,            -- epoch seconds
  first_seen   INTEGER NOT NULL,            -- dedupe/lateness guard
  -- server-owned state mirrors (ownership per store_ownership):
  read_state   TEXT NOT NULL DEFAULT 'unread' CHECK (read_state IN ('unread','in_progress','read')),
  starred      INTEGER NOT NULL DEFAULT 0,
  -- app-owned independent states (Model 1/2 local; Model 3 local-authoritative):
  read_later   INTEGER NOT NULL DEFAULT 0,
  dismissed_at INTEGER,                     -- NULL = not dismissed (distinct state, repo rule)
  in_feed_excluded INTEGER NOT NULL DEFAULT 0, -- derived feed-options cache if needed
  updated_at   INTEGER NOT NULL,
  dirty        INTEGER NOT NULL DEFAULT 0,  -- local change not yet acked (outbox is truth of pending ops)
  PRIMARY KEY (account_id, remote_id),
  FOREIGN KEY (account_id, feed_remote) REFERENCES feed(account_id, remote_id) ON DELETE CASCADE
);
CREATE INDEX article_feed_list_idx  ON article(account_id, feed_remote, published_at DESC);
CREATE INDEX article_all_list_idx   ON article(account_id, dismissed_at, published_at DESC);
CREATE INDEX article_later_idx      ON article(account_id, read_later, published_at DESC) WHERE read_later = 1;
CREATE INDEX article_starred_idx    ON article(account_id, published_at DESC) WHERE starred = 1;
CREATE INDEX article_unread_mirror  ON article(account_id, read_state, published_at DESC) WHERE read_state <> 'read';
```

- Keyset pagination on `(published_at, remote_id)` tuple cursors — never OFFSET (queryplanner cost model: indexed seek vs scanned skip; partial-index WHERE clauses match the actual screens: Feed/Later/Favourites/Source are all equality-prefix + newest-first queries).
- Independent columns for read/star/later/dismiss mean restore/dismiss never touches the others (repo non-negotiable) and concurrent-conflict surface stays tiny (Ink & Switch finding).
- Content separate, sized deliberately:

```sql
CREATE TABLE article_content (
  account_id TEXT NOT NULL, article_remote TEXT NOT NULL,
  content_text TEXT,            -- extracted readable text (word count/read-time inputs, Backend doc)
  content_html TEXT,            -- original HTML when retention policy allows
  fetched_at INTEGER NOT NULL,
  word_count INTEGER,
  outline_json TEXT,            -- headings/footnote anchors (Reader screen needs, Backend doc)
  PRIMARY KEY (account_id, article_remote),
  FOREIGN KEY (account_id, article_remote) REFERENCES article(account_id, remote_id) ON DELETE CASCADE
);
CREATE VIRTUAL TABLE article_fts USING fts5(
  title, content_text, content='article_content', content_rowid='rowid', tokenize='unicode61'
);
```

- FreshRSS keeps content inline (`content`/compressed `content_bin`) but also maintains a separate `entrytmp` staging table for ingests (install.sql + EntryDAO). **[Recommendation]** For us, separate content table = cache that can be rebuilt, keeps list queries on a narrow table (covering-index friendly), and lets full-text indexing attach to external content rather than duplicating bodies.
- **Unread counts: internal storage/use allowed, never user-visible.** Cached/internal count columns are allowed if useful (for example to avoid recomputing), but they must never enter user-facing models or copy and must not be the source of correctness for lists/sync (some backends lack counts or cap them). Sync cursors that internally exclude read items (`xt`) are technical plumbing, never surfaced (Backend doc "Never part of the backend").

### 5.4 Reading progress & signals (separate from state, per Backend doc)

```sql
CREATE TABLE reading_progress (
  account_id TEXT NOT NULL, article_remote TEXT NOT NULL,
  state           TEXT NOT NULL CHECK (state IN ('unread','in_progress','read')),
  resume_anchor   TEXT,        -- opaque position anchor (JSON; format owned by reader feature)
  completion_source TEXT,      -- 'end_reached' | 'manual' | ... (Backend doc: completion/manual-override source)
  first_opened_at INTEGER,
  last_opened_at  INTEGER,     -- orders "In progress: most recently read first" (Backend doc)
  updated_at      INTEGER NOT NULL,
  dirty           INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (account_id, article_remote),
  FOREIGN KEY (account_id, article_remote) REFERENCES article(account_id, remote_id) ON DELETE CASCADE
);
```

Quiet-state rule: progress data is deterministic personal state only; indexes serve resume + in-progress ordering, nothing else.

### 5.5 Preferences (small, typed, sync-aware)

```sql
CREATE TABLE preference (
  account_id  TEXT,            -- NULL = device-global
  scope       TEXT NOT NULL,   -- 'global' | per-screen scopes per Backend doc list
  key         TEXT NOT NULL,
  value_json  TEXT NOT NULL,   -- small scalars/objects only; STRICT TEXT, validated in app layer
  updated_at  INTEGER NOT NULL,
  dirty       INTEGER NOT NULL DEFAULT 0,
  synced_at   INTEGER,
  PRIMARY KEY (account_id, scope, key)
);
```

Mirrors the Backend doc pref inventory (Show read per page, First X global+overrides, Include in Feed, reading settings, progress visibility, immersive, gesture-hint). Complex future structures (filters/rules) get their **own tables**, not JSON piles — FreshRSS's `attributes` TEXT columns show how JSON-in-TEXT accretes (it works, but only for genuinely opaque extras).

### 5.6 Outbox / queue + cursors

```sql
CREATE TABLE queued_action (
  seq        INTEGER PRIMARY KEY AUTOINCREMENT,   -- replay order, per account
  account_id TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
  op_id      TEXT NOT NULL UNIQUE,                -- idempotency key (UUIDv7, RFC 9562)
  op_type    TEXT NOT NULL,                       -- 'set_read' | 'set_star' | 'set_progress' | 'pref_upsert' ...
  target     TEXT NOT NULL,                       -- opaque target ref (article remote id etc.)
  payload    TEXT NOT NULL,                       -- absolute target values, JSON
  created_at INTEGER NOT NULL,
  state      TEXT NOT NULL DEFAULT 'pending' CHECK (state IN ('pending','in_flight','acked','failed_permanent')),
  attempts   INTEGER NOT NULL DEFAULT 0,
  last_error TEXT
);
CREATE INDEX queued_action_pending_idx ON queued_action(account_id, seq) WHERE state = 'pending';

CREATE TABLE sync_cursor (
  account_id TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
  stream     TEXT NOT NULL,          -- 'subscriptions' | 'unread-items' | 'starred' | 'prefs' ...
  cursor     TEXT,                   -- opaque continuation/state string (JMAP state / GReader continuation)
  etag TEXT, last_modified TEXT,     -- validators where the stream supports them
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (account_id, stream)
);
```

Enqueue is always inside the state-change transaction (§4.1). Replay on reconnect is a deterministic consequence of the reader coming back online + explicit user actions having been taken — permitted invisible infrastructure per the repo's automation rule, and it never fetches/inserts articles (Backend doc).

### 5.7 What is deliberately absent

- No tags tables (deferred by design; FreshRSS has `tag`/`entrytag` but Otium's design defers them).
- No credential/session tables — Auth vault territory (Auth doc).
- No user-visible numeric unread aggregates; internal cached counts are permitted if useful and kept out of display models.
- No per-device sync-of-syncs (single user's devices reconcile only through the backend; local backend = no cross-device sync, per Backend doc).

---

## 6. Ownership boundaries (cache vs adapter-local durable vs local backend)

**[Recommendation]** Three tiers, enforced by *where writes flow*, recorded by `store_ownership`:

1. **Cache tier** (`feed`, `article` server-mirrored fields, `article_content`, cursors): rebuildable from the backend. Sign-out hides it per user and account removal clears it (Auth doc), so cache loss is lossless. On corruption, quarantine + full refetch on next explicit refresh is an acceptable recovery *for cache-only loss*.
2. **App-durable tier** (Model 1/2: `read_later`, `dismissed_at`, `reading_progress`, Version 0 `preference` rows): authoritative *only locally*; every mutation writes dirty flags + outbox rows (when a server mirror exists or will exist); exportable via `VACUUM INTO`; loss here is real data loss → backup/export affordances and corruption recovery must prioritize it.
3. **Local-backend tier** (Model 3): tiers 1–2 collapse — everything is tier 2 semantics. Export/import and defensive backups become user-facing obligations, and integrity failures need calm, explicit recovery UX (never silent auto-wipe; repo rule: no autonomous content decisions).

Boundary rules that keep adapters honest: adapters translate backend IDs/states into opaque handles (Backend doc "backends return opaque handles"); the GReader wiki's "store IDs as string blobs" is the storage-side echo; no GReader column names or concepts leak into schema semantics beyond the adapter (`remote_id`, not `greader_item_id`).

---

## 7. Migrations & future-proofing

- **[Fact]** Mechanisms available: `PRAGMA user_version` (app-owned header integer) or a version table (Newsboat `metadata` db_schema_version_major/minor; Miniflux `schema_version` table; sqlx `_sqlx_migrations`; diesel `__diesel_schema_migrations`; refinery's history table). FreshRSS ships *no* version table for entries — it catches "bad field" errors at runtime and conditionally ALTERs (`autoUpdateDb`/`addColumn('attributes') //v1.20.0` in EntryDAO.php) — workable for a PHP server with millions of installs, but error-driven migrations are undebuggable for an offline client; don't copy it. Miniflux's rule — "**Order is important. Add new migrations at the end of the list**" — and Newsboat's release-numbered patch list are the sane client pattern.
- **[Recommendation]** Sequential, immutable, embedded migrations (V1__, V2__, …) recorded in a `schema_migration` table **plus** `PRAGMA user_version` kept in lockstep (belt-and-braces: the header integer is visible in `file(1)`-style inspection and survives table loss). Each migration in one transaction; **before** running any, take `VACUUM INTO` snapshot of the old file (cheap insurance, howtocorrupt-sanctioned copy method). Structural changes follow the 12-step ALTER recipe; never `writable_schema` hacks (howtocorrupt §7 lists it as a corruption vector).
- **Forward-extensibility placement already in the schema:** tags ⇒ new `tag` + join tables (FreshRSS/Miniflux both show the shape); rules/filters ⇒ own tables referencing feed/article predicates, never JSON blobs in `preference`; add-feed ⇒ `feed.local_id` surrogate + pending-subscription state in the queue; server prefs ⇒ preference rows gain `dirty/synced_at` semantics they already carry; FTS5 ⇒ external-content index creatable *later* over existing `article_content` without touching base tables (FTS5 shadow tables are additive).
- **Version skew:** migrations run at startup before any adapter touches the store. If a downgrade is detected (newer file, older binary), refuse politely rather than guessing — SQLite file format is stable but *schema* isn't.
- **Testing hooks (maintenance.md: checks where drift is silent/costly):** a fixture corpus of real schemas upgraded end-to-end; an FK-enforcement assertion at open (`PRAGMA foreign_keys` returns 1); index-usage spot checks via `EXPLAIN QUERY PLAN` on the five canonical list queries.

---

## 8. Risks, pitfalls, and what **not** to do

**Pitfalls with official-doc or source-code teeth:**

1. **Don't put the DB in a synced/network folder.** WAL breaks there (wal.html) and inconsistent copies corrupt (howtocorrupt §1.2).
2. **Don't rely on default pragmas.** FKs are OFF by default per connection; `synchronous=OFF` invites corruption; journal/WAL files must travel with the db file.
3. **Don't share one Connection across threads expecting it to be safe by type system grace** — rusqlite `Connection` is `!Sync` (docs.rs); route writes through one owner.
4. **Don't hold transactions across network calls** — one-writer model means you'd block all local reads (lang_transaction.html) for the duration of a mobile timeout. The outbox decouples them.
5. **Don't re-deliver-safe-store numeric ID conversions for GReader items** — the API wiki explicitly says store IDs as opaque strings.
6. **Don't paginate with OFFSET** on ever-growing lists; keyset cursors keep "restore the feed as you left it" cheap and stable.
7. **Don't denormalize counters** (FreshRSS's `cache_nbUnreads` is a server-side UI aid; for Otium they're prohibited product-state).
8. **Don't write ad-hoc JSON schema evolution** into `attributes`-style columns for queryable data (FreshRSS does this only for opaque extras; Miniflux's indexed relational columns are the better model for anything filtered).
9. **Don't adopt CRDT sync machinery for Version 0** — server-authoritative + outbox + idempotency is sufficient and vastly simpler; the local-first literature is direction-setting, not a mandate (Ink & Switch themselves: prototypes, not production prescriptions).
10. **Don't hand-roll encryption** over SQLite pages; if at-rest encryption is ever required, SQLCipher via `bundled-sqlcipher` is the maintained route (key in the Auth vault, OQ on whether threat model justifies it — cached article text and prefs are not credentials).
11. **Don't auto-delete "old" cache rows** to reclaim space as an invisible background behavior — content eviction touches the reader's material. If storage pressure becomes real, make it an explicit, calm user affordance (OQ below).

**Open questions to carry into docs/decisions.md (new OQs, recommended proposals):**
- Encryption at rest: default off with keychain-only secrets (recommended), or SQLCipher bundle from day one (cost: build complexity, PBKDF2 open latency ~256k iterations on cold start).
- Content-cache retention: unlimited (recommended for v0 — smallest surface, no autonomy) vs explicit "free up space" control later.
- Quarantine-on-corruption UX: auto-recreate cache silently vs quiet explanatory note + restore path (recommend the note; never a notification per repo rules).
- Whether Model 2 (extension backend) syncs progress server-side in v0-era code paths or keeps progress local-only until the extension exists (Backend doc lists progress under server-owned durable data — schema already supports either via ownership rows).

---

## 9. Sources (all retrieved/verified 2026-12-29)

**SQLite official (sqlite.org):**
- WAL — https://www.sqlite.org/wal.html (incl. §11 WAL-reset bug, fixed 3.51.3, 2026-03-13; page updated 2026-08-25)
- Foreign keys — https://www.sqlite.org/foreignkeys.html (updated 2026-12-05)
- Transactions — https://www.sqlite.org/lang_transaction.html (updated 2026-02-18)
- ALTER TABLE / 12-step procedure — https://www.sqlite.org/lang_altertable.html (3.53.0 ALTER COLUMN note)
- PRAGMA statements — https://www.sqlite.org/pragma.html (user_version, application_id, foreign_keys, synchronous matrix, busy_timeout, journal_size_limit, wal_checkpoint, auto_vacuum, optimize; updated 2026-12-04)
- How to corrupt — https://www.sqlite.org/howtocorrupt.html (updated 2026-04-13)
- STRICT tables — https://www.sqlite.org/stricttables.html (3.37.0)
- Query planning — https://www.sqlite.org/queryplanner.html (updated 2026-03-22)
- Date & time functions — https://www.sqlite.org/lang_datefunc.html
- FTS5 — https://www.sqlite.org/fts5.html (updated 2026-11-28)
- sqlite3_rsync — https://www.sqlite.org/rsync.html (updated 2025-11-13); release history https://www.sqlite.org/news.html + https://www.sqlite.org/changes.html (3.47.0 rsync; 3.50.0 relaxation; 3.55.0 2026-12-07)

**Rust crates (docs.rs, latest at retrieval):**
- rusqlite 0.44.0 — crate docs + Connection page (Send/!Sync; busy_timeout 5000 ms default; backup/restore features)
- libsqlite3-sys 0.41.0 — crate + feature pages (`bundled`, `bundled-sqlcipher` → sqlcipher-src 421.0.0, vendored-openssl; min_sqlite_version_3_45_3); bundled amalgamation `sqlite3.h` = SQLITE_VERSION "3.55.0" (rusqlite repo master)
- sqlx 0.9.1 — crate docs (runtime features; SQLite driver runtime-agnostic; SqlitePool needs runtime; query! macros; migrate module)
- diesel 2.4.1 + diesel-async 0.10.1 — crate docs (sqlite backend + bundled; SyncConnectionWrapper for SQLite; pools; migrations harness; diesel_migrations 2.4.0)
- refinery 0.10.0 — crate docs (Postgres/Rusqlite/Mysql; embed_migrations!; V{n}__ naming)
- tokio-rusqlite 0.11.0 — crate docs (per-connection background thread design)

**Encryption:** SQLCipher design — https://www.zetetic.net/sqlcipher/design/ (AES-256-CBC, HMAC-SHA512, PBKDF2-HMAC-SHA512 256k iterations, journal/WAL encrypted, not-a-plugin rationale)

**Offline-first / sync patterns:**
- Transactional outbox — https://microservices.io/patterns/data/transactional-outbox.html (+ transaction-log-tailing); Debezium, "Reliable Microservices Data Exchange With the Outbox Pattern" (2019-02-19, outbox table spec); Richardson, *Microservices Patterns* ch. 3/8 (Manning livebook); Confluent developer course (at-least-once + dedup)
- Local-first software — Kleppmann, Wiggins, van Hardenberg, McGranaghan, Ink & Switch, April 2019 (https://www.inkandswitch.com/local-first/; Onward! 2019 doi:10.1145/3359591.3359737)
- JMAP — RFC 8620 §5.1–5.2 (rfc-editor.org/info/rfc8620; jmap.io mirror): state strings, /changes, cannotCalculateChanges, 30-day guidance
- HTTP — RFC 9110 §8.8.3 (ETag), §9.2.2 (idempotent methods), §13.1.2/13.2.2 (If-None-Match, precondition order) — httpwg.org/specs/rfc9110.html
- UUID — RFC 9562 §5.7, §6.2 (UUIDv7; rfc-editor.org/info/rfc9562, May 2024)
- Couchbase Lite conflicts — https://docs.couchbase.com/couchbase-lite/current/android/conflict.html (+ swift/c variants): LWW default, delete/tombstone wins, concurrency-control APIs
- Google Reader API wiki (local copies under /tmp/opencode/research/greader-api-wiki/): ItemId.wiki (64-bit long/short forms; "store IDs … as string blobs"), ApiStreamContents.wiki (continuation tokens), ApiStreamItemsIds.wiki (xt/ot/nt/r/n inputs)

**Comparable reader schemas (source files, pinned to default branches at retrieval):**
- FreshRSS (edge branch ≈ 1.31.2-dev; CHANGELOG 1.31.1 2026-12-24): `app/SQL/install.sql.sqlite.php` + `install.sql.mysql.php` (category/feed/entry/entrytmp/tag/entrytag DDL, indexes, UNIQUE(id_feed,guid), cache_nbUnreads); `lib/FreshRSS/EntryDAO.php` (error-driven autoUpdateDb/addColumn migrations, v1.20.0 `attributes`, MEDIUMBLOB update); `lib/FreshRSS/Entry.php` (hash = md5(link+title+authors+content+tags+attrs); GReader id mapping `tag:google.com,2005:reader/item/` + dec2hex; id microsecond basis, `substr(id,0,-6)` microseconds→seconds)
- Miniflux v2 (main): `internal/database/migrations.go` — schema_version table; user_id FK ON DELETE CASCADE everywhere; feeds unique(user_id,feed_url) + etag_header/last_modified_header; entries unique(feed_id,hash), status enum('unread','read','removed'), starred migration, `(user_id,status)`-prefixed index set, redundancy-cleanup migrations with rationale comments; api_keys token_hash-only storage
- Newsboat (master): `src/cache.cpp` — rss_feed/rss_item/google_replay DDL; metadata schema-version table; release-numbered schema_patches (2.10/2.11/2.22/2.33); per-feed lastmodified+etag; item soft-delete flag; ANALYZE after indexing

**Repo grounding (read-only):** `docs/foundations/technical/design/backend.md`, `docs/foundations/technical/design/auth.md` (Otium worktree otium-auth, approved status).
