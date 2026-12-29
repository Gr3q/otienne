> **Status:** Research report (2026-12-29) — cited evidence and proposals, not approved design direction. See [README](README.md) for review decisions taken after these reports; where a proposal conflicts with those or the approved [Auth](../foundations/technical/design/auth.md) / [Backend](../foundations/technical/design/backend.md) docs, the latter win.

# FreshRSS Google Reader API & the GReader ecosystem — research for the Otienne Backend contract

- **Date:** 2026-12-29
- **Worktree context:** Otienne auth work (`otienne-auth`); this file is the only artifact produced (no repository files modified).
- **Primary sources inspected (versions pinned):**
  - FreshRSS `edge` branch, `FRESHRSS_VERSION = '1.31.2-dev'` (`constants.php`; 1.31.1 released 2026-12-24, 1.31.2 unreleased at research date). Files: `p/api/greader.php` (1438 lines, heavily modified through 2026-12-28), `app/Models/Entry.php`, `app/Models/EntryDAO.php`, `app/Models/Feed.php`, `app/Models/TagDAO.php`, `app/Models/Search.php`, `app/Controllers/feedController.php`, `lib/lib_rss.php`, `CHANGELOG.md`.
  - `greader_api` 0.8.0 crate source at `~/.cargo/registry/src/index.crates.io-…/greader_api-0.8.0` (published to crates.io 2026-11-21; GitLab `news-flash/greader_api`; GPL-3.0-or-later; edition 2024, MSRV 1.88).
  - Google Reader API wiki (mirrored in `mihaip/google-reader-api` repo, `wiki/*.wiki`, archived 2018-10-31).
  - FreshRSS official docs (`freshrss.github.io/FreshRSS/en/developers/06_GoogleReader_API.html`, `en/users/06_Mobile_access.html`).
  - The Old Reader API README (`github.com/theoldreader/api`) and FeedHQ API docs referenced for cross-server comparison.
- **Convention used below:** **[F]** = observed fact (source-cited), **[R]** = recommendation for Otienne (not observed), **[U]** = unverified/ambiguous.

---

## Summary

FreshRSS's Google Reader compatible API (`p/api/greader.php`, "layer 2" compatibility) is a single PHP entry point implementing the unofficial GReader protocol: ClientLogin with a **dedicated per-user API password**, a deterministic **never-expiring** auth token and POST token, subscription/label management, stream listings with numeric-continuation keyset pagination, per-item state mutations (`edit-tag`), mark-all-as-read, OPML import/export, and unread counts. Its item IDs are **64-bit microsecond insertion timestamps**, stable only for the lifetime of the entry row on that server instance. Read and starred are server-synced; FreshRSS adds feed priorities surfaced as `org.freshrss/main|important|hidden` state streams; user labels are shared with (and visible/manageable in) the FreshRSS web UI. **Dismissal, reading progress, and any richer state have no server representation** and must be modeled by Otienne (locally, or via a reserved label with known caveats). Unread counts are a first-class API feature. Otienne must never show them to the reader (the product rule), but internal storage/use is allowed if useful; counts are never required as a UI or contract foundation.

`greader_api` 0.8.0 (NewsFlash's crate) is a solid, actively maintained transport for this protocol — including automatic re-login and POST-token caching — but it (a) cannot express FreshRSS-specific fields (`frss:priority`, canonical links, entry tags), (b) offers endpoints that are no-ops or 400s on FreshRSS (`preference/stream/list`, `subscribed`, `stream/items/count`), (c) requires storing the API password in memory indefinitely (because tokens never expire, there is no refresh concept), and (d) cannot distinguish "wrong credentials" from "revoked token". Otienne's Backend contract should treat the wire protocol as an adapter detail and define its own capability-flagged, cursor-based, user-facing count-free surface.

---

## Findings by topic

### 1. Authentication, tokens, sessions

- **[F]** Endpoint map (from `greader.php` `parse()`): base `https://<server>/api/greader.php`; paths `accounts/ClientLogin`, `reader/api/0/{stream/contents[,/items/ids,/items/contents], tag/list, subscription/{list,edit,export,import,quickadd}, unread-count, edit-tag, rename-tag, disable-tag, mark-all-as-read, token, user-info}`, plus `check/compatibility`. Empty path (no query) answers plain-text `OK` as a liveness check.
- **[F]** Login: `POST accounts/ClientLogin` with `Email` (the **FreshRSS username**, not an email address) and `Passwd` (the **API password**, a separate credential from the web login password; the user must also enable "Allow API access"). GET is accepted but deprecated/logged (server warns). Response is plain text: `SID=<auth>\nLSID=null\nAuth=<auth>\n` where `<auth> = <username>/sha1(systemSalt + username + apiPasswordHash)` (`LSID=null` exists for Vienna RSS). Failure: `401 Unauthorized` + body `Unauthorized!`.
- **[F]** All subsequent requests use header `Authorization: GoogleLogin auth=<username>/<token>`. FreshRSS resolves the header tolerantly: PHP's `HTTP_GOOGLELOGIN_AUTH` mangling, `REDIRECT_` variants, `getallheaders()` fallback, case-insensitive comparison (PR #9534, in 1.30.x).
- **[F]** **Tokens never expire and are deterministic**: the auth value is a pure function of `(system salt, username, apiPasswordHash)`. Source carries `//TODO: Implement real token that expires`. There is **no logout endpoint and no server-side session list**. The only revocation path is changing the API password (which changes the hash).
- **[F]** POST action token: `GET reader/api/0/token` returns a 57-character string (same sha1 padded with `Z`). State-changing endpoints (`edit-tag`, `rename-tag`, `disable-tag`, `mark-all-as-read`, `subscription/edit`) require form param `T`. Canonical Google behavior: token valid 30 min; failure returns 401 with `X-Reader-Google-Bad-Token: true` (`mihaip/wiki/ActionToken.wiki`). **FreshRSS deviation:** the header is `Google-Bad-Token: true` (no `X-Reader-` prefix), and FreshRSS additionally accepts an **empty token or the literal `x`** for compatibility with FeedMe and Reeder (`checkToken()`).
- **[F]** `check/compatibility` echoes `PASS` when the server stack can (a) run 64-bit/GMP PHP and (b) deliver the `Authorization` header to PHP — the documented way to diagnose reverse-proxy misconfiguration (encoded-slash `%2F` problems with Apache `AllowEncodedSlashes`, nginx `PATH_INFO`).
- **[F]** CORS: every request gets `Access-Control-Allow-Origin: *`, `Access-Control-Allow-Headers: Authorization`, `Access-Control-Allow-Methods: GET, POST`, `Access-Control-Max-Age: 600`; `OPTIONS` → `204` (PR #6659).
- **[F]** `user-info` (The Old Reader shape): `{userId, userName, userProfileId, userEmail}` — all four are the username / login mail; no Google-style numeric user id.
- **[F]** Auth failure modes: disabled API or disabled user → `401`; unknown username → `400`; API globally disabled → `503 Service Unavailable` (checked before auth); missing auth header → `401` with `Unauthorized!`.
- **[F]** There is no OAuth on FreshRSS's GReader endpoint. (Inoreader, supported by the same crate, uses OAuth with `Authorization: Bearer` + `AppId`/`AppKey` headers.)

**Contract-relevant reading:** a "session" here is not a session — it is a *derived deterministic credential*. Treat connect/sign-in as: verify credentials once (`ClientLogin`), cache the derived token, and re-validate lazily; model explicit sign-out as *local credential destruction only* (nothing to revoke server-side short of password reset).

### 2. Subscriptions, categories (folders), labels

- **[F]** `subscription/list?output=json`: `subscriptions[]`, each `{id: "feed/<numeric id>", title, categories:[{id:"user/-/label/<category name>", label}], url (feed URL), htmlUrl (site), iconUrl, "frss:priority"}`. Feeds with `priority <= PRIORITY_HIDDEN (-10)` (muted/archived) are **omitted**. No `sortid` (commented out in source). `frss:priority` maps to FreshRSS priorities `important(20)/main(10)/category(0)/feed(-5)`; hidden is never returned. Titles/URLs are HTML-entity-decoded; titles additionally passed through `escapeToUnicodeAlternative` (problem chars `& < > ' " ^ ? \ / , ;` replaced by fullwidth Unicode forms, per the GReader StreamId character rules).
- **[F]** Categories (folders) and user labels (tags) live in **one namespace** `user/-/label/<name>`. A feed has exactly **one** category in FreshRSS (comment in source: "we do not support repeated values since a feed can only be in one category") — unlike Google Reader's multi-folder model.
- **[F]** `subscription/edit` (`ac=subscribe|unsubscribe|edit`; `s` repeatable; `t` title; `a`/`r` single): 
  - Stream refs: `feed/<numeric id>` or `feed/<url>` (strips repeated `feed/` prefixes; URL lookup after HTML-encoding).
  - `subscribe` by **numeric id is silently skipped** (loop `continue` → answers `OK` without effect). `subscribe` to an **already-subscribed URL returns 400**. Failed feed detection adds the feed anyway unless the fetch throws. Feed kind (RSS/Atom vs JSON Feed) is guessed from a `json` token in the URL.
  - `unsubscribe` of an unknown feed → `400`. 
  - `edit` renames (`t`) and/or moves (`a`); `r=<label>` **moves the feed to the default category** (there is no true "remove from folder"); `r` repeated → only last counts (documented in PR #9999). Missing category in `a` is **auto-created** (respecting `max_categories` limit); empty/`add`-less `r` moves to default category.
  - As of edge (PRs #9928 2026-12-23, #9999 2026-12-27), both `user/-/label/<name>` and `user/<username>/label/<name>` are accepted in `a=` and (new) `r=`; but `stream/items/ids`, `rename-tag`, `disable-tag`, and `mark-all-as-read` still only know the `user/-/label/` form.
- **[F]** `subscription/quickadd` (The Old Reader extension): `{numResults:1, query, streamId:"feed/<id>", streamName}` on success; `{numResults:0, error:"…"}` on failure (feed URL/name HTML-decoded since #9870).
- **[F]** `subscription/export` → OPML (download attachment); `subscription/import` → POST raw OPML body, imported with `trusted_source: true`, then triggers feed actualization + HTTP-cache invalidation; answers plain `OK` or `400`.
- **[F]** `tag/list?output=json`: always includes `user/-/state/com.google/starred`, `user/-/state/com.google/reading-list`, `user/-/state/org.freshrss/main`, `user/-/state/org.freshrss/important` (broadcast commented out; hidden not listed); then each **category** as `{id:"user/-/label/<name>", type:"folder"}` (Inoreader convention) even when empty (PR #7020); then each **user label** as `{id:"user/-/label/<name>", type:"tag", unread_count:<n>}` (Inoreader convention; counts included!). No `sortid`.
- **[F]** Label management: `rename-tag` (`s`, `dest`, both `user/-/label/…`) renames a **category or a label**; duplicate destination name → `400` (PR #9838). `disable-tag` (`s` repeatable) deletes category (feeds move to default) or label; since #9881 (1.31.1) all repeated `s=` are processed; since #10008 (edge) associated saved user queries are cleaned too.
- **[F]** FreshRSS-specific state streams in item categories and mark-all-as-read: `org.freshrss/main` (feeds with priority ≥ 10), `org.freshrss/important` (≥ 20), `org.freshrss/hidden` (≤ −10, items only; the stream itself is excluded from listings). These originate from feed *priorities*, not labels; they are **not listed** in `tag/list` as manageable tags.
- **[U]** The research brief asked about "reserved labels" and their visibility in the FreshRSS UI. No reserved-label mechanism exists in the FreshRSS source I inspected (`Tag.php`, `TagDAO.php`, `Category.php` — no `reserved` symbols; nothing in the changelog). What is true: user labels **are visible and manageable in the FreshRSS web UI** (docs + UI behavior), while the `org.freshrss/*` state streams are *not* labels and are not shown as such. Treat "reserved label names survive UI operations" as **unverified**.

### 3. Streams: contents, item ids, pagination, ordering

- **[F]** `stream/contents/<streamId>` (GET; also BazQux-style `?s=<streamId>` handled). Accepted stream forms: `feed/<id-or-url>`; `user/-/state/com.google/reading-list` (all items of feeds with priority > hidden); `…/starred`; `user/-/state/org.freshrss/main`; `…/important`; `user/-/state/com.google/read` and `…/unread` (converted into include-filters); `user/-/label/<name>` (folder first, then tag lookup; slash-containing labels supported via query-form and rawurldecode since #9998/#9968, edge). Bare/unknown stream → whole reading list. Omitted path (some clients) → reading list.
- **[F]** Query params: `n` (default 20; FreshRSS imposes no documented cap), `r` (`d`/`n` → DESC, `o` → ASC; always by entry id), `c` continuation, `xt` exclude, `it` include-filter (only `read`, `unread`, `starred` recognized; starred combinations fixed in #9905, 1.31.1), `ot`/`nt` (seconds), `ck` **ignored**.
- **[F]** **`ot`/`nt` are entry-ID (insertion-time) bounds, not publication dates** — verified against SQL generation: `setMinDate` → `id >= '<ot>000000'` (µs); the GReader mapping additionally ORs a *modified*-date condition (`lastModified >= ot`, falling back to `lastSeen`) and `nt` ANDs `id <= '<nt>000000'` with `lastModified IS NULL OR <= nt` (EntryDAO `sqlBooleanSearch` lines 1065–1089; `greader.php streamContentsFilters`). Prior to #9885 (edge, 2026-12-22) the three conditions were wrongly OR-ed.
- **[F]** **Continuation = the decimal entry id of the last returned item**; the bound is inclusive, the server requests one extra row and **drops the first result only if it is still the continuation id** — otherwise the page is trimmed to `n` (fix #9727 in 1.31.1: previously the first item of every later page was silently lost when it had left the filter, e.g. marked read). Continuation is emitted whenever a full page was returned (`nbItems >= count && lastEntryId > 0`). Pagination is keyset on `id` (FreshRSS deliberately forbids offset pagination and non-id sorts over the API because they break sync guarantees — PR #7149 discussion).
- **[F]** Response (streamed JSON to bound memory, PR #6137): `{"id":"user/-/state/com.google/reading-list","updated":<server time sec>,"items":[…],"continuation":"<id>"}`. `stream/items/ids` returns `{"itemRefs":[{"id":"<decimal>"}],…,"continuation"}`; `includeAllDirectStreamIds` is accepted but **ignored**; empty result returns `itemRefs:[]` (a `[0]` hack exists only for `client=newsplus`).
- **[F]** `stream/items/contents` (POST, `i` repeated): accepts decimal ids and long-form `tag:google.com,2005:reader/item/<16-char hex>` (converted via `hex2dec(basename(...))`); a decimal id with a leading `0` is treated as long-form (per FeedHQ terminology note); unknown/deleted ids are **silently omitted**; `r=o` → ASC else DESC; response shape identical to stream contents (no continuation).
- **[F]** **No conditional requests**: no ETag/If-Modified-Since handling anywhere in `greader.php`; no HTTP caching for API responses; freshness must come from the client's own watermarks.
- **[F]** `read` items excluded via `xt=user/-/state/com.google/read`; the equivalent `it=user/-/state/com.google/unread` works too. There is no server-side full-text search parameter in the GReader endpoint (FreshRSS's BooleanSearch engine is not exposed here).

### 4. Item fields (what a client actually gets)

From `FreshRSS_Entry::toGReader('compat', …)` (Entry.php lines 1323–1420), the only serialization used by the GReader endpoints:

- **[F]** `id` = long form `tag:google.com,2005:reader/item/<zero-padded 16-hex>` of the numeric entry id; the internal decimal id is emitted as `frss:id` and then **unset** before output (clients never see the decimal here — but `stream/items/ids` returns decimals, and `timestampUsec` equals the id).
- **[F]** `crawlTimeMsec` (13 digits) and `timestampUsec` (= full entry id, µs) = **when FreshRSS received/inserted the item** (EasyRSS/Reeder compat). `published` = publication seconds; `updated` is **commented out** (never sent).
- **[F]** `title` (compat: Unicode-alternative escaped), `canonical:[{href}]`, `alternate:[{href}]` (type dropped in compat), `author` (joined `"; "` string) when non-empty.
- **[F]** **Content**: compat mode sends `summary:{content}` — the *diff/full* content truncated to `API_MAX_COMPAT_CONTENT_LENGTH = 500000` chars; the full-content `content:{content}` field only exists in `'freshrss'` mode (used for FreshRSS-internal export, **not** reachable via the GReader API). Clients therefore get at most 500 KB per item under the key `summary`.
- **[F]** `categories` always includes `user/-/state/com.google/reading-list`; plus the feed's category as `user/-/label/<name>`; plus `org.freshrss/main` and conditionally `important` (or `hidden`); plus `com.google/read` when read — **unread items carry no `unread` category in compat mode** (only the `'freshrss'` export mode adds it); plus `com.google/starred` when starred; plus user labels as `user/-/label/<name>`; plus **raw feed-provided entry tags as bare strings** (no prefix).
- **[F]** `origin:{streamId:"feed/<id>", htmlUrl, title}` (compat title escaped). No `feedUrl`, no `guid` in compat mode. `enclosure[]:{href, type|medium, length?}` (thumbnail/credit/description dropped; URLs decoded since #9911).

### 5. Stable article identity — the critical finding

- **[F]** The numeric entry id is **assigned at first crawl**: `feedController.php` line 729: `$id = uTimeString(); $entry->_id($id);` where `uTimeString()` = `<unix seconds><6-digit microseconds>` (`lib_rss.php` line 391). Entries are deduplicated per feed on **GUID** (`decideEntryGuid`, Feed.php lines 745–792): feed `<id>`/`<guid>` with per-feed `unicityCriteria` and automatic degradation to sha1-based fallbacks when GUIDs are blank/duplicated (>5%).
- **[F]** Consequences, all directly readable in the source:
  - The GReader item id is **stable across refreshes and content updates** (update-by-guid keeps the row and its id; `lastModified`/`lastUserModified` track changes).
  - It is **not stable across deletion + re-crawl**: remove the entry (retention `cleanOldEntries`, manual delete) and the same GUID returns with a **new id**. Old→new id linkage does not exist.
  - It is **server-instance-local**: not portable across FreshRSS instances, not derived from GUID, and the GUID itself is **not exposed** through the GReader compat serialization.
  - Ordering by id ≈ ordering by reception time, monotonic per server; publication dates are explicitly *not* trusted for ordering (PR #7149 rationale).
  - `ot`/`nt` and mark-all-as-read `ts` operate on this same id timeline (µs), which is *reception* time, not publication time.
- **[F]** Both GReader id forms exist (long unsigned hex 0-padded to 16 / short signed decimal — `mihaip/wiki/ItemId.wiki`); FreshRSS ids are µs timestamps so the short form is always positive; FreshRSS accepts either on input and normalizes.
- **[U]** Same-microsecond collision: two entries inserted within the same µs would share a PK; insertion goes through an `entrytmp` table with ignore-conflict semantics; I did not verify the collision behavior (retry/skip) — flag as unverified but low-probability.

**Implication for Otienne:** dismissal and reading-progress must be keyed on something durable. The GReader id is the only handle the protocol gives, and it is stable *as long as the entry exists on that server*. The contract must (a) treat item ids as opaque server-scoped strings, (b) define behavior when a stored id disappears (expired by retention), and (c) not build identity on GUID/link hashes (GUID unavailable via the API; links and hashes can change).

### 6. State semantics: what syncs, what doesn't

- **[F]** Server-synced item states: **read/unread** (single `is_read` bit — no separate `kept-unread` state; "unread" is just the absence of read), **starred** (`is_favorite`), and **user labels** (`_entrytag` table). That is the complete set.
- **[F]** `edit-tag` (`i` repeatable; `a`/`r` repeatable): `com.google/read` ↔ markRead, `com.google/starred` ↔ markFavorite; `com.google/broadcast`, `com.google/like`, `com.google/tracking-kept-unread` are **accepted and silently ignored** ("Not supported"); `user/-/label/<name>` adds/removes labels, **auto-creating** labels on add. Returns bare `OK`; unknown item ids do not fail the call.
- **[F]** Idempotency of mutations is enforced in SQL: `UPDATE … SET is_read=? WHERE is_read <> ? AND id IN (…)` — re-applying a state touches nothing (and does not bump `lastUserModified`). Marked items update `lastUserModified = time()` only when the state actually flips. Mark-all-as-read variants all take an upper bound `idMax` (`ts` form param) and are likewise `WHERE … id <= ? AND is_read <> ?`.
- **[F]** **mark-all-as-read `ts` units — code/comment mismatch:** the PHP comment says "Older than timestamp in nanoseconds" but the SQL compares the raw value against entry ids, which are **microseconds**; `greader_api` correctly sends µs (`as_microsecond()`). A client that literally sent nanoseconds would mark everything read. Google-origin docs are ambiguous (undoc.in archived; martindoms blog part 3). Otienne should pin µs in conformance tests.
- **[F]** Stream targets of mark-all-as-read: `feed/<id>`, `user/-/label/<name>` (folder **or** label), `reading-list` (all non-hidden), `starred`, `org.freshrss/main`, `org.freshrss/important`, `read` (marks read items "read" again — no-op), `unread`. Unknown stream → 400.
- **[F]** Feed-provided entry tags (from feed `<category>` elements) are displayed but **not user-mutable via the API**; they appear bare in item `categories`.
- **[F]** States *not* representable: dismissed/hidden-from-feed (FreshRSS "hidden" is a *feed* mute, not item-level), reading progress, saved position, "read later" queues, per-item notes. Nothing in the protocol carries them.

### 7. Counts (`unread-count`) — internal use allowed, never shown

- **[F]** `unread-count?output=json` returns per-feed, per-category(label), per-user-label counts plus the reading-list total and `max` (FreshRSS sends the **true total**, no Google-style 1000 cap), each with `newestItemTimestampUsec`. FreshRSS maintains `cache_nbUnreads` per feed and updates it transactionally on mark operations.
- **[F]** The FreshRSS UI itself relies on these counts (badge columns), and `tag/list` even embeds `unread_count` per label — a client cannot fetch *only* the newest-item timestamps without receiving counts.
- **[R]** Otienne's "no unread counts anywhere" rule is a user-facing rule: counts must never appear in a screen, state, label, title, or copy. Internal storage/cache/use is allowed where useful (for example caching server responses). Counts must not be required for list/sync correctness and must never become a user-visible field in the Backend contract.

### 8. Errors, status codes, and server-config quirks

- **[F]** Error rendering is uniform plain text with these statuses: `400 Bad Request!` (malformed params, unknown streams, re-subscribe, refused rename), `401 Unauthorized!` + `Google-Bad-Token: true` (auth/token), `500 Internal Server Error!` (DAO failure, e.g. `listIdsWhere` null), `501 Not Implemented!` (e.g. `output != json`), `503 Service Unavailable!` (API disabled). Success for mutations is bare `OK`; `token`/`ClientLogin` are plain text; listing endpoints are JSON (JSON_THROW_ON_ERROR | INVALID_UTF8_SUBSTITUTE | UNESCAPED_SLASHES | UNESCAPED_UNICODE).
- **[F]** Nothing distinguishes a JSON error payload — there is none; error *bodies* are not machine-readable (`{"errors":[…]}` is The Old Reader/BazQux style, handled defensively by `greader_api`).
- **[F]** Reverse-proxy sensitivity: `%2F`-encoded slashes in stream paths break on default Apache/nginx configs (docs prescribe `AllowEncodedSlashes On` / `fastcgi_split_path_info`); the `?s=` query form and non-encoded path form are the workarounds; `greader_api` deliberately leaves `/` unencoded for this reason.
- **[F]** Rate limiting: none built into FreshRSS (no 429 emission); `greader_api` maps 429 → `ApiLimit` for other servers.

### 9. Version differences and churn (all PR-verified)

| Area | Change | Version / date |
| --- | --- | --- |
| Pagination | Stop skipping non-continuation first rows (#9727) | 1.31.1, 2026-12-24 |
| Filters | `it`/`xt` starred combinations (#9905); `ot`+`nt` AND (#9885) | edge → 1.31.2, 2026-12-22 |
| Empty responses | `tag/list` returns labels even for empty entry lists (#9693) | 1.31.1 |
| Mutations | `disable-tag` processes all repeated `s=` (#9881); refused rename-tag → 400 (#9838); username label form in `edit-tag`/`subscription/edit` (#9928, #9999); slash-labels (#9968, #9998); disable-tag cleans user queries (#10008) | 1.31.1 / edge |
| Enclosures | enclosure URL decode (#9911) | 1.31.1 |
| Transport | Explicit content-types on all responses (#10022, 2026-12-28) | edge |
| Features | `org.freshrss/important` streams (#5782); negative feed ids allowed (#6010); CORS (#6659); multi-tag edit (#7060) | 1.24–1.25 era (2024) |
| Compat | PHP 8.2+ required (#9470) | 1.31.0, 2026-11-23 |

- **[F]** The API is under **active, rapid churn** (ten user-visible fixes in December 2026 alone). Any Otienne adapter must pin behaviors with conformance tests rather than trusting server versions.

### 10. What FreshRSS's GReader endpoint does not implement

**[F]** Confirmed absent from `parse()` routing (→ falls through to `400`): `reader/api/0/preference/*` (stream/list, auto/order), `reader/api/0/subscribed` (FeedHQ-only), `reader/api/0/stream/items/count` (FeedHQ-only), `friend/list`, OAuth endpoints, any search (`q`) parameter, `output=atom`/XML (`501`), repeated-folder subscription semantics, item-level "kept-unread", and any deletion/archival of individual items (entries are only removed by retention rules — there is **no delete-item API**).

---

## `greader_api` 0.8.0 audit (crate source inspection)

Crate: `greader_api 0.8.0` (GitLab `news-flash/greader_api`, published 2026-11-21; authors Felix Bühler, Jan Lukas Gernert; GPL-3.0-or-later; deps: reqwest 0.13 (no TLS default), serde, jiff, tokio/sync, url, percent-encoding).

### Public surface (from `src/lib.rs`, 994 lines)

- **[F]** Types: `GReaderApi` (clone-shares-auth via `Arc<Mutex<AuthData>>`), `AuthData::{Uninitialized, Google(GoogleAuth), Inoreader(InoreaderAuth)}`, `AuthInput`, `GoogleAuthInput{username, password}`, `GoogleAuth{username, password, auth_token: Option<String>, post_token: Option<PostToken>}`, `PostToken` (30-min client-side TTL), error enum `ApiError` (13 variants), models `User, Unread, Feeds/Feed/Category, QuickFeed, Stream/Item/Origin/Enclosure/Summary/Alternate, ItemRefs/ItemId, Taggings/Tagging, StreamPrefs/StreamPref, ItemsCount, StreamQuery, State, StreamType`, `GReaderError{errors: Vec<String>}`.
- **[F]** Methods: `new`, `login`, `get_auth_data`/`set_auth_data`, `user_info`, `unread_count`, `subscription_{list,create,edit,delete,quickadd}`, `import`/`export` (OPML; FreshRSS answers bare `OK` → `None` count), `subscribed` (FeedHQ), `stream_contents(StreamQuery)`, `items_ids(StreamQuery)`, `items_count` (FeedHQ; parses `<count>#<Month DD, YYYY>`), `items_contents`, `tag_list`, `tag_delete`, `tag_rename`, `tag_edit`, `mark_all_as_read(stream_id, older_than: Option<Timestamp>)` (sends `ts` in **µs**), `preference_stream_list`, `inoreader_refresh_token` (Inoreader).
- **[F]** Behaviors worth noting:
  - Auth retry: on `AccessDenied | TokenExpired | NotLoggedIn` it re-logins with the **stored username+password** (lock-protected so concurrent failures trigger one re-login) and retries once; POST requests additionally invalidate a rejected POST token, refetch, and retry once.
  - POST token cached 30 min client-side (`PostToken::POST_TOKEN_LIFETIME`), always sent as form param `T`; queries also carry `output=json`.
  - `StreamQuery` → `r=o` (reverse), `n`, `c`, `xt`, `it`, `ot`/`nt` (**seconds**, via `Timestamp::as_second()`), and `includeAllDirectStreamIds` for ids.
  - Stream-id path encoding: `STREAM_ID_ENCODE_SET` percent-encodes everything unsafe **except `/`** (comment: some servers reject encoded slashes) — deliberately FreshRSS-friendly.
  - Item deserialization tolerates FreshRSS quirks: `summary` merged into `content` when only `summary` present; numeric-or-string ints (`to_optional_i64`); `itemRefs` optional; unknown fields (`canonical`, `frss:*`, bare tag categories entries are kept as plain strings in `categories`) silently dropped.
  - `check_status`: 401/403 → `AccessDenied`, 400 → `BadRequest`, 429 → `ApiLimit`, else try GReader JSON error (`TokenExpired` if a message starts with "token expired"), else `UnexpectedStatus{status, body}`.
  - Tests exist (`src/tests.rs`, wiremock) covering FreshRSS-shaped payloads.

### Gaps relative to Otienne's needs

1. **Token-only expiry handling is moot; credential lifetime is unbounded. [F]** FreshRSS tokens never expire, so the crate's re-login path only triggers on 401 after e.g. a password reset or API disable. The crate cannot distinguish *wrong credentials* from *revoked/invalid token* (both → `AccessDenied`), and `503` (API disabled) surfaces as `UnexpectedStatus`. **[R]** Otienne's contract needs an explicit `AuthFailure::{BadCredentials, ApiDisabled, ServerConfig}` taxonomy and a cheap "verify" probe (`user-info` or `check/compatibility`).
2. **Credentials must be retained in memory forever. [F]** Because tokens don't expire but *can* be invalidated out-of-band, transparent recovery requires the raw API password. **[R]** The contract should treat (username, API password) as the persistent secret (in the OS keychain, per Otienne's auth doc), with tokens as disposable derived cache.
3. **Endpoints that 400/501 on FreshRSS are still exposed. [F]** `preference_stream_list`, `subscribed`, `items_count` would fail at runtime; `unread_count` works but is product-forbidden. **[R]** Capability flags must come from *server kind*, not from "method exists".
4. **Richer item fields are unreachable. [F]** `canonical`, feed `guid`, `frss:priority`, enclosure thumbnails/medium, and full (>500 KB) content cannot be obtained *because FreshRSS doesn't send them* — not a crate defect. **[R]** The contract must not require guid-level identity or full-content guarantees from GReader backends; content truncation at 500 KB/`summary` is the FreshRSS reality.
5. **No logout, no session invalidation, no multi-account token isolation.** **[F]** Protocol property. **[R]** Contract: sign-out is local; re-connect requires credentials.
6. **No retry/backoff/timeout policy, no conditional requests. [F]** Sync strategy must be client-driven with explicit refresh only (matches Otienne's "no automatic refresh" rule anyway).
7. **License: GPL-3.0-or-later. [F]** If Otienne vendored or linked this crate as a dependency, that constrains licensing of the combined work. **[R]** Either keep it as an optional, isolated integration dependency per the approved docs, or implement the (small, well-understood) wire layer natively in the `otienne-freshrss-adapter` crate; decide with the user.
8. **No expose of the raw response** for forward-compat fields (typed-only). **[R]** An Otienne-owned adapter should keep raw JSON around for `frss:*` evolution.

---

## Contract implications (recommendations for the Backend contract & storage)

**[R]** All points below are proposals, grounded in the [F] findings above.

1. **Model three credential tiers, not "a session".** (a) account record (server base URL + username), (b) API password (persistent secret, OS keychain, per Auth doc's session-ownership rules), (c) derived token pair (auth token + POST token; pure cache, rebuildable, never persisted as authority). Sign-in = `ClientLogin` + `token` + `user-info` verification; sign-out = local secret destruction; "session expired" as a *UI state* should not exist for FreshRSS — only "credentials rejected" and "API disabled".
2. **Capability flags (proposed set):** `item_states: {read, starred}` (always for GReader), `labels` (user labels incl. auto-create/rename/delete), `folders` (single-folder-per-feed semantics!), `feed_management` (subscribe/unsubscribe/rename/move/quickadd), `opml_import/export`, `mark_all_as_read` (with `older_than`), `unread_counts` (**must be false/unused in Otienne**), `preferences_api` (false for FreshRSS), `stream_kinds: {main, important}` (FreshRSS-specific), `per_item_delete` (absent), `search` (absent). Flags are per-backend, declared by the adapter, not probed at runtime.
3. **Identity & storage.** Local article PK = `(account_id, backend_item_id)` where `backend_item_id` is the opaque decimal id string (store the long form only for display parity). Store alongside: feed id, reception timestamp (derivable from id, but store it — ids are µs timestamps and `ot` needs seconds→µs padding `<sec>000000`), publication time, and a locally-generated stable UUID for cross-backend migration of *user state* (dismissal/progress must survive feed refetches and, ideally, backend migration — impossible via GReader ids alone).
4. **State mapping.** read ↔ `com.google/read`; starred ↔ `com.google/starred`; **dismissed and reading progress have no server state** — recommended mapping: Otienne-local only (private, per-user, syncable through Otienne's own preference channel when the Backend docs provide one), *not* through a pseudo-label, because labels are visible/deletable in the FreshRSS UI and would leak product state into another app's namespace. Flag this as an explicit design decision (OQ).
5. **Sync/refresh architecture.** Explicit refresh only. Incremental pull per stream: `stream/contents` (or `items/ids` + `items/contents` for batching) with `r=o` ascending + continuation for backfill, and `ot=<last_seen_sec>` watermarks (verified to compare against insertion-id µs, OR-ed with `lastModified`); deletion detection needs full re-listing or tolerance of ghost items (no tombstones in the protocol). Restore-as-you-left is purely local-cache-driven.
6. **Pagination rule.** Continuation is an item id; a page request must resend identical filter params; on filter-changing mutations mid-pagination (mark-as-read while walking an unread list), rely on the post-#9727 semantics (no lost rows) but re-verify per server version (conformance test).
7. **Counts policy.** Lists are windows/cursors and never expose counts to the UI. Internal count storage/use is allowed if useful, but counts are not required; never make new-item detection depend on `unread-count.newestItemTimestampUsec` (counts come bundled) when local max-id watermarks suffice.
8. **Error taxonomy.** Map: 401 → `AuthRejected` (Google-Bad-Token header optional), 400 → `Rejected` (unsupported op / bad ref), 501 → `UnsupportedOutput`, 503 → `ApiDisabled`, text-`OK` → success, JSON-with-`errors` → server message (The Old Reader style), non-2xx HTML → `ProxyConfigError` (fits FreshRSS's #1 support issue). All mutations idempotent by design; retries safe.
9. **Conformance material.** Because `contracts/` holds the OpenAPI-compatible wire contract: encode the GReader profile FreshRSS implements (paths, params, response shapes incl. `frss:priority`, `summary`-not-`content`, category-vs-label `type` discriminator, µs `ts`) as the FreshRSS adapter's conformance suite, with the version-pinned quirks from §9 as explicit cases.

---

## Edge cases / conformance-test ideas

1. Long-form ↔ short-form id round-trip (`tag:google.com,2005:reader/item/<hex>` in, decimal out; leading-zero decimal guarded).
2. Continuation stability when the continuation item leaves the filter mid-walk (post-#9727) and when it is *star*-unstarred mid-walk of a starred list.
3. `ot` semantics: verify items are filtered by **reception µs id** (`<sec>000000`) OR `lastModified`, not publication date; construct an item with publication date far in the past.
4. `mark-all-as-read` with `ts` in µs equals id-space; assert nothing newer than watermark is touched; assert idempotent second call affects 0 rows.
5. Re-subscribe existing feed URL → 400; subscribe by numeric id → silent `OK` no-op; unsubscribe unknown → 400.
6. Label with `/`, `+`, `&`, fullwidth-lookalikes (`＆`) in name: path-form listing, query-form `?s=`, and raw tag names in item categories (post-#9968/#9998).
7. `user/<username>/label/<name>` accepted in `edit-tag` `a=`/`r=` and `subscription/edit` `a=`/`r=`, rejected (silently, `OK`) in `rename-tag`/`disable-tag`/`mark-all-as-read` on ≤1.31.1.
8. `summary` truncation at exactly 500,000 chars; enclosure `type` fallback to `medium`/`image`.
9. Compat-mode read-state inference: unread items have no `unread` category; a bare feed-tag string in `categories` must not be confused with a label.
10. 401 carries `Google-Bad-Token: true` (not `X-Reader-Google-Bad-Token`) — clients keying on Google's header name behave differently.
11. Empty/`x` POST token accepted by FreshRSS (FeedMe/Reeder compat) — decide whether Otienne always sends a real token (recommended) regardless.
12. Hidden/muted feeds: absent from `subscription/list` and reading-list streams; their items must not resurface via `mark-all-as-read` on `reading-list`.
13. API-disabled server → 503 *before* auth (unauthenticated probe must not misreport as auth failure).
14. Deleted-then-recrawled entry: new id for same GUID — assert dismissal/progress keyed on old id does **not** silently transfer (or define explicit re-link heuristics as out of scope).
15. `stream/items/contents` with a mix of valid, deleted, and malformed ids: valid ones returned, no error.
16. OPML import with existing feeds/duplicates; response bare `OK` (no count) vs The Old Reader's `OK: <count>`.

---

## Open questions (for `docs/decisions.md` as OQs, per repo convention)

1. **Dismissal & reading-progress server mapping:** local-only vs reserved-label (e.g. `user/-/label/Otienne/dismissed`) — UI-visibility and deletion-by-user risks vs multi-device sync benefits. Needs the Auth/Backend docs' preference-sync answer. *(Recommendation: local-only for v0, revisit when preference sync exists.)*
2. **greader_api dependency vs native adapter:** GPL-3.0 licensing and the unusable-on-FreshRSS endpoints push toward a small native Rust client in `otienne-freshrss-adapter`; confirm direction with the user.
3. **Retention-driven identity churn:** should Otienne warn/query when a locally-known item id vanishes from the server (ghost cleanup policy)?
4. **`ts` unit pinning:** confirm µs with a live FreshRSS instance and, if the nanosecond comment is wrong, propose an upstream doc fix.
5. **Reserved-label UI exposure on FreshRSS:** unverified whether FreshRSS plans protected labels; watch upstream before relying on any label-based extended state.
6. **Watermark choice:** raw `ot` seconds vs storing full µs ids and issuing `ot = id_sec` (lossy) — decide precision policy for incremental sync.

---

## Sources

All URLs accessed 2026-12-29 unless noted.

**FreshRSS source (edge branch, `FRESHRSS_VERSION` 1.31.2-dev; `p/api/greader.php` last modified 2026-12-28 per commit #10022):**
- `p/api/greader.php` — <https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/greader.php> (auth, token, all endpoint routing, error rendering, continuation logic)
- `app/Models/Entry.php` — `toGReader()` (item fields, `API_MAX_COMPAT_CONTENT_LENGTH`), `hash()`, id accessors — <https://github.com/FreshRSS/FreshRSS/blob/edge/app/Models/Entry.php>
- `app/Models/EntryDAO.php` — `markRead/markFavorite/markReadEntries/Cat/Feed/Tag` (idempotent UPDATEs, µs `idMax`), `sqlListEntriesWhere`/`sqlBooleanSearch` (keyset continuation, `ot`→`id >= <sec>000000`, modified-date clauses) — <https://github.com/FreshRSS/FreshRSS/blob/edge/app/Models/EntryDAO.php>
- `app/Models/Feed.php` — `decideEntryGuid`/`loadGuids` (unicity criteria, degradation), `PRIORITY_*` constants — <https://github.com/FreshRSS/FreshRSS/blob/edge/app/Models/Feed.php>
- `app/Controllers/feedController.php` — entry id assignment `$id = uTimeString()` (line ~729) — <https://github.com/FreshRSS/FreshRSS/blob/edge/app/Controllers/feedController.php>
- `lib/lib_rss.php` — `uTimeString()` (µs), `escapeToUnicodeAlternative()` — <https://github.com/FreshRSS/FreshRSS/blob/edge/lib/lib_rss.php>
- `app/Models/Search.php` — min/max date vs modified-date setters — <https://github.com/FreshRSS/FreshRSS/blob/edge/app/Models/Search.php>
- `constants.php` — version — <https://github.com/FreshRSS/FreshRSS/blob/edge/constants.php>
- `CHANGELOG.md` — <https://github.com/FreshRSS/FreshRSS/blob/edge/CHANGELOG.md> (1.31.1 2026-12-24; API fix list)
- Commit history for `p/api/greader.php` (GitHub API, commits through 2026-12-28; PRs #9727, #9693, #9870, #9881, #9885, #9905, #9911, #9928, #9968, #9998, #9999, #10008, #10022, #9838, #7149, #7060, #7020, #7033, #6659, #6010, #5782, #7573, #9534, #9183)

**FreshRSS official docs:**
- Google Reader compatible API — <https://freshrss.github.io/FreshRSS/en/developers/06_GoogleReader_API.html> (curl examples, token sample, client list)
- Mobile access (API password model, server config diagnosis) — <https://freshrss.github.io/FreshRSS/en/users/06_Mobile_access.html>

**Google Reader API (historical canon):**
- Wiki mirror in `mihaip/google-reader-api` (repo archived 2018-10-31): `ItemId.wiki`, `StreamId.wiki`, `Authentication.wiki`, `ActionToken.wiki`, `ApiCommonInputs.wiki`, `ApiStreamContents.wiki`, `ApiStreamItemsIds.wiki`, `ApiStreamItemsContents.wiki`, `ApiEditTags.wiki`, `ApiSubscriptionEdit.wiki` — <https://github.com/mihaip/google-reader-api/tree/master/wiki>
- Further references cited by FreshRSS itself: pyrfeed wiki (<https://code.google.com/archive/p/pyrfeed/wikis/GoogleReaderAPI.wiki>), ranchero.com 2009 PDF, undoc.in (archive), Martin Doms blog parts 1–3 (archive).

**Other GReader servers (comparison):**
- The Old Reader API — <https://github.com/theoldreader/api> (`user-info`, `quickadd`, `rename-tag`, `disable-tag` provenance)
- FeedHQ API docs — <https://feedhq.readthedocs.io/en/latest/api/index.html> (`subscribed`, `stream/items/count` provenance)
- Inoreader developers — <https://www.inoreader.com/developers/> (OAuth model used by `greader_api`)
- BazQux API — <https://github.com/bazqux/bazqux-api> (`?s=` stream form)

**Rust crate (installed source inspected):**
- `greader_api 0.8.0`: `README.md`, `Cargo.toml.orig`, `src/lib.rs`, `src/error.rs`, `src/models/{mod,item,stream,stream_query,enums,unread,feed,tag,user,streamprefs,enclosure,items_count,post_token,flavor,error}.rs`, `src/deserialize.rs`, `src/tests.rs` — local registry copy; canonical repo <https://gitlab.com/news-flash/greader_api/>
- crates.io release dates — <https://crates.io/crates/greader_api> (0.8.0: 2026-11-21; 0.7.0: 2026-10-10)
- NewsFlash context (FreshRSS/Inoreader via `greader_api`; offline action queue; maintainer structure) — <https://gitlab.com/news-flash/news_flash_gtk> and <https://docs.rs/crate/news-flash/latest/source/docs/integrate_new_service.md>

**Unverified / flagged areas:** same-µs entry-id collision handling (`entrytmp` retry path); FreshRSS response to literal-nanosecond `ts`; behavior of FreshRSS `preference/*` beyond the 400 fallthrough; reserved-label evolution upstream; exact `lastSeen` vs `lastModified` fallback ordering in the `ot` OR-branch (SQL verified for `lastModified`; `lastSeen` used by FreshRSS's own search paths, not confirmed for the API mapping).
