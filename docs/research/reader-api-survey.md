> **Status:** Research report (2026-12-29) — cited evidence and proposals, not approved design direction. See [README](README.md) for review decisions taken after these reports; where a proposal conflicts with those or the approved [Auth](../foundations/technical/design/auth.md) / [Backend](../foundations/technical/design/backend.md) docs, the latter win.

# Writable / self-hosted and hosted feed-reader API survey

**For:** Otienne Backend contract future-proofing (beyond FreshRSS/GReader)
**Date of research:** 2026-12-29. All URLs accessed 2026-12-29 unless noted.
**Method:** Official documentation and, where the docs point there, in-repo reference files fetched the same day. Archived (Wayback Machine) copies are used and labeled where the live site is gone or moved. Claims are restricted to what the cited documents state; uncertainty is flagged inline (`unverified`, `archived copy`). Closed products without public documentation (e.g. BazQux) are deliberately not deep-dived. FreshRSS's own APIs are covered by other research and only referenced for context.

---

## 1. Summary

Twelve writable reader APIs / API families were surveyed from primary sources: **Miniflux** (REST `/v1`, plus its Fever and Google Reader compatibility layers), **Tiny Tiny RSS**, **Nextcloud News**, **CommaFeed**, **Feedbin**, **Feedly**, **Inoreader**, **NewsBlur**, **The Old Reader**, the original **Fever API** spec, the **Google Reader-compatible lineage** as a de-facto standard, and brief notes on BazQux / read-later services.

Key observations (all sourced in §3):

1. **A stable common core exists**: per-user accounts; subscription lists (feed URL, site URL, title, icon); folders/categories (except Feedbin, which has flat tags); entries with stable per-user identity, HTML content, author, published/updated/created dates; read/unread and starred/saved as first-class server state; mark-one and mark-many-as-read mutations; and some form of pagination. This core is essentially the Google Reader state taxonomy (`read`, `starred`, plus labels) plus CRUD, and every surveyed API can express it.
2. **Everything Otienne uniquely needs is absent or partial server-side**: no surveyed API stores per-article reading progress or scroll position (closest analogs: Feedbin's read-history list and Miniflux's per-enclosure playback position); **dismissed/hidden** exists only as NewsBlur's "hidden stories" and TT-RSS's archive; **read later** exists only as adjacent concepts (Feedbin Pages, Feedly tags/boards, Miniflux third-party "save" integrations). Read/unread and starred are the only article states every API shares.
3. **Unread counts are pervasive but unreliable as a foundation**: Feedbin has no unread-count endpoint at all (only an unread-ID set), and Feedly caps per-feed unread counts at 1,000 and silently auto-marks entries older than 31 days as read. This supports keeping counts out of the user-facing product: counts cannot be a required contract foundation. Internal storage/use is allowed when useful, but counts must never be shown to the reader.
4. **Mark-many-as-read always carries an anti-overmarking guard** (Nextcloud `newestItemId`, Fever/TOR/Miniflux-GReader `before`/`ts`, Feedly `lastReadEntryId`/`asOf`, CommaFeed `insertedBefore`). A canonical "mark many read with cutoff" operation is therefore a well-evidenced, idempotency-friendly contract primitive.
5. **Delta sync is timestamp- or cursor-based, never HTTP-conditional**: every API exposes "what changed since X" (updated-since listings, read-operation feeds, ID-set diffs) rather than ETag/If-Modified-Since on API reads (conditional headers are used internally for *feed fetching*, e.g. Miniflux stores `etag_header`/`last_modified_header` per feed).
6. **Auth splits into three families**: password/Basic (Miniflux, Nextcloud, Feedbin, CommaFeed, TT-RSS session login, Fever `md5(email:password)`, GReader ClientLogin), OAuth2 (Feedly, Inoreader, NewsBlur), and per-user API tokens (Miniflux `X-Auth-Token`, CommaFeed API-key management, Inoreader OAuth tokens with `read`/`read write` scopes). Session lifecycles range from stateless Basic to TT-RSS's stateful `sid` sessions.
7. **Server-side preferences exist in a minority**: Miniflux (user settings object), CommaFeed (`GET/POST /rest/user/settings`), Inoreader (`preference/list`, `preference/stream/set`, plus a `save-user-pref` endpoint visible in its rate-limit table), Feedly (Preferences API section exists; details unverified). TT-RSS's API is read-only for prefs (`getPref`). Nextcloud News, Feedbin, Fever: none.
8. **Silent state destruction is a real hazard class**: Feedly's 31-day auto-read, Miniflux's `flush-history` (deletes read, non-starred entries but tombstones them so refreshes don't re-add), Nextcloud's cleanup that "removes old read articles which are not starred". A future-proof contract must treat retention/auto-state-change policies as declared capabilities, not assumptions.

Implications for the Otienne Backend contract are in §4 (clearly separated proposals), open questions in §5.

---

## 2. Per-API findings

Format per API: base protocol & auth · session/pagination/sync · domain model · mutations & idempotency · quirks & limitations. Sources listed per API; full URL list in §6.

### 2.1 Miniflux (REST `/v1`; Fever + Google Reader compatibility)

**Sources:** miniflux.app/docs/api.html (points to the in-repo reference); `miniflux/v2` `internal/api/README.md`, `internal/fever/README.md`, `internal/googlereader/README.md` (main branch, fetched 2026-12-29; docs note the reference is "maintained with the source code" and releases up to 2.3.6 don't include it — the example build info in the doc shows version 2.3.6, Go 1.27.4).

**Protocol & auth.** Native REST+JSON under `BASE_URL/v1/`; enabled by default (`DISABLE_API=1` disables). Two auth methods: per-application API keys in `X-Auth-Token` (preferred; token shown once, server stores SHA-256 digest) and HTTP Basic. `X-Auth-Token` is checked first; Basic is refused when local auth is disabled and for browser-originated non-GET/HEAD requests (CSRF hardening); browser clients must use API keys. CORS is open (`Access-Control-Allow-Origin: *`). Errors: JSON `{"error_message": ...}` with 400/401/403/404/415/500 semantics.

**Session/pagination/sync.** Stateless per-request auth; each request updates `last_login_at` (and key `last_used_at`). Entry listings share filters: `status` (read/unread, repeatable), `starred`, `feed_id`, `category_id`, `tags`, full-text `search` (PostgreSQL `websearch_to_tsquery`), `globally_visible`, ID cursors `before_entry_id`/`after_entry_id`, timestamp filters `published_before/after` and `changed_before/after`, plus `order`/`direction`/`limit`/`offset`. `id` is always the final sort key "so pagination is stable". `GET /v1/entries/ids` returns bare IDs (default/max 10,000) "meant for synchronization clients"; strict validation on that endpoint vs lenient on the others. `total` accompanies list responses.

**Domain model.** Multi-user; admin-only user management; "a resource owned by another user is treated as if it did not exist". Objects: **User** (rich settings object: theme, language, timezone, sorting, entries_per_page, reading speeds `default_reading_speed`/`cjk_reading_speed`, media playback rate, `mark_read_on_view`, filter rules, stylesheet/custom JS …), **Category** (`hide_globally`), **Feed** (feed/site URL, title, description, `checked_at`/`next_check_at`, stored `etag_header` + `last_modified_header`, parsing error count/message, per-feed scraper/rewrite/blocklist/keeplist rules, credentials, `crawler`, `disabled`, notification integrations), **Entry** (`status: read|unread`, `starred`, `hash` = "the deduplication key of the entry within its feed", title, url, comments_url, author, HTML `content`, `published_at`/`created_at`/`changed_at`, `reading_time` (minutes), `tags`, `share_code`, embedded feed+category+icon), **Enclosure** (url, mime, size, **`media_progression`** = playback position in seconds), **Icon** (base64 data URL).

**Mutations & idempotency.** `PUT /v1/entries` bulk-sets `status`/`starred` by ID list (foreign IDs silently ignored); single-entry bookmark/star *toggle* endpoints; per-feed/category mark-all-as-read limited to entries "published before the request"; feed/category refresh (sync or queued, 202); subscribe (`POST /v1/feeds`, downloads+parses before answering, dedupe error), update, delete (cascades entries); `POST /v1/discover` subscription discovery; entry edit (title/content) recalculates reading time; `POST /v1/feeds/{id}/entries/import` creates entries in existing feeds with client-chosen `external_id` dedup key and explicit `status`/`starred` (idempotent 201/200 semantics); share-code publishing; `POST /v1/entries/{id}/save` pushes to third-party services (Wallabag, Pinboard, Linkding; capability probe `GET /v1/integrations/status`); `PUT /v1/enclosures/{id}` stores media playback position; OPML import (per-item created/existing/skipped result) and export (categories as outlines, settings in a Miniflux namespace).

**Quirks.** `PUT/DELETE /v1/flush-history` deletes read entries that are "neither starred nor shared", in the background; deleted entries are tombstoned so refreshes cannot re-add them ("entry is tombstoned" error on re-import). Timestamps are RFC 3339 but "their UTC offset is not consistent from one field to the next". Category deletion cascades feeds+entries with no guard. No labels/categories on entries (feed-level `tags` exist as data); no dismissed/hidden concept beyond per-feed filter rules; no article reading position (only enclosure playback position).

**Fever compatibility** (`internal/fever/README.md`): single endpoint `/fever/`; auth = `api_key` = `md5(username:password)` configured per user in the integrations page; responses always `{api_version:3, auth:1, last_refreshed_on_time}`; read selectors `groups|feeds|favicons|unread_item_ids|saved_item_ids|items`; items capped at 50, paged by `since_id` (id>) / `max_id` (id<) / `with_ids`; writes only `mark=item|feed|group` (`as=read|unread|saved|unsaved` — Miniflux extension; historical Fever has no per-item unread); mark feed/group uses `before` timestamp. Auth failure returns HTTP 200 with `auth:0`; invalid writes return the base response unchanged. Deviations from the historical spec are explicitly listed (no XML, no Sparks/Kindling super groups, `last_refreshed_on_time` = response time).

**Google Reader compatibility** (`internal/googlereader/README.md`): "a compatibility subset intended for existing Google Reader clients". Per-user integration credentials (unique GR username; bcrypt-stored password). `POST /accounts/ClientLogin` → token; GETs authenticate via `Authorization: GoogleLogin auth=<token>`, POSTs via `T=<token>` form value (deliberately asymmetric). Endpoints: `user-info`, `tag/list` (starred + labels only), `subscription/list|quickadd|edit`, `rename-tag`, `disable-tag`, `edit-tag` (read/unread via `read` and `kept-unread` streams; starred; `broadcast`/`like` "recognized but ignored"), `stream/items/ids` (`n` ≤ 10000, `c` continuation = **numeric offset**, `ot`/`nt` timestamps, `xt` exclude), `stream/items/contents`, `mark-all-as-read` (`ts` in seconds or — if ≥16 digits — microseconds), catch-all returns `[]`/200 for unknown endpoints. Documented inconsistencies: read APIs emit `feed/<numeric_id>` but `ac=subscribe` expects `feed/<absolute_url>`; item IDs accepted in four formats, emitted in two.

### 2.2 Tiny Tiny RSS

**Source:** tt-rss.org/docs/API-Reference.html (fetched 2026-12-29).

**Protocol & auth.** Single endpoint `/api/`; all calls are JSON objects POSTed with `Content-Type: application/json`; stateful: `login {user, password}` → `session_id` (`sid`) that every subsequent call carries. Responses wrapped as `{seq, status: 0|1, content}`. The API "can be enabled or disabled per-user in Preferences" (`error: "API_DISABLED"`); plugins can add methods via `PluginHost#add_api_method()`. `logout`/`isLoggedIn` manage the session. Numbers "can also be passed (and are sometimes returned) as quoted string literals"; quirky boolean parsing documented.

**Pagination/sync.** `getHeadlines`: `limit` (capped 60 pre-API-6, 200 after), `skip` (offset), `since_id` (id > cursor; since 1.5.6), `order_by` (`date_reverse`, `feed_dates`), `view_mode` (`all_articles|unread|adaptive|marked|updated`), `search`/`search_mode` (API level 2+), `include_attachments`, `sanitize`, `include_nested`. `getCounters` (output_mode `f|l|c|t`) returns unread counts for feeds/labels/categories/tags plus global counters. `getUnread` returns a global integer.

**Domain model.** Multi-user (single-user mode still requires login). Feeds carry category id; `getCategories` (+nested mode, unread counts); `getFeedTree` (full category/feed tree; counters omitted for performance). Special feed IDs: `-1` starred, `-2` published, `-3` fresh, `-4` all, `0` archived; label feeds have IDs < -10. Articles: id, title, content (`show_content`), excerpt, attachments (since 1.4.3), labels (server-side, colored: `getLabels` returns fg/bg colors + per-article `checked`; `setArticleLabel` assigns/removes). `getConfig` exposes icons paths, daemon status, feed count. `getPref` reads a preference value.

**Mutations.** `updateArticle {article_ids, mode 0|1|2, field 0|1|2|3}` where field = starred / published / unread / article-note, mode = set-false / set-true / toggle; returns `{"status":"OK","updated":N}`. `catchupFeed` (feed or category; `mode all|1day|1week|2week`). `subscribeToFeed` / `unsubscribeFeed` (API level 5+; subscribe accepts per-feed credentials and update interval; returns status code 0 if already subscribed "and does not change its interval"). `shareToPublished` creates an article in the Published feed. `updateFeed` synchronously refreshes one feed.

**Quirks.** No API for creating/renaming/deleting categories; no API to *write* preferences (`getPref` only); no OPML import/export via API; feed rename/feed options not exposed (only subscribe/unsubscribe); unread counts central to the model (`adaptive` view mode); labels are server-side article state; archived (0) is a distinct keep-forever state; extension point (plugin API methods) is first-class.

### 2.3 Nextcloud News

**Sources:** nextcloud/news repo `docs/developer.md` (links the API declarations), `docs/development/api/api-v1-2.md`, `api-v1-3.md` (master, fetched 2026-12-29). Developer doc: "There are two API declarations, so far only V1 has been fully implemented. Work on V2 has started with low priority."

**Protocol & auth.** REST+JSON under `/index.php/apps/news/api/v1-2/` (and `v1-3/`); stateless HTTP Basic (`base64(USER:PASSWORD)`); CORS supported (News 1.401+); documented stability contract: field removal/type change/semantic change bump the API level; added fields must be ignored by clients.

**Sync recipes (documented explicitly).** Initial sync = `GET /folders`, `GET /feeds`, unread items `GET /items?type=3&getRead=false&batchSize=-1`, starred `GET /items?type=2&getRead=true&batchSize=-1`. Ongoing sync = push mark read/unread/star multiple, then pull `GET /items/updated?lastModified=...&type=3` ("this may also return already existing items whose read or starred status has been changed"), plus folders/feeds lists.

**Domain model.** Folders (`{id,name}`; delete cascades contained feeds), Feeds (`{id,url,title,faviconLink,added,folderId,unreadCount,nextUpdateTime,ordering,pinned,updateErrorCount,lastUpdateError,…}` + global `starredCount`, `newestItemId`), Items: `id`, `guid`, `guidHash`, url, title, author, `pubDate`, `updatedDate`, `body`, `enclosureMime/Link`, `mediaThumbnail/mediaDescription`, `feedId`, `unread`, `starred`, `filtered`, `rtl`, `lastModified`, **`fingerprint`** ("MD5 hash over title, URL, body and enclosure link. Same fingerprint means same item and it's advised to locally mark the other one read as well and filter out duplicates"), `contentHash`. Item types: Feed 0 / Folder 1 / Starred 2 / All 3 / (web-only 4,5) / Unread 6. Admin updater endpoints (`/cleanup/before-update`, `/feeds/all`, `/feeds/update`, `/cleanup/after-update` — "removes old read articles which are not starred") and `/status` warnings (`improperlyConfiguredCron`, `incorrectDbCharset`). Deprecated `/user` metadata endpoint.

**Mutations & idempotency.** Mark read/unread single + multiple (`{"items":[ids]}`); **star addressing changed between API levels**: v1-2 stars by `{feedId, guidHash}` pairs, v1-3 by plain `itemIds`. Mark-all-read (all/feed/folder) takes **`newestItemId`**: "mark all items read lower than or equal that id — this is meant to prevent marking items as read which the client/user does not yet know of". Feed CRUD + move/rename; folder CRUD + rename. Unclear-param behavior documented precisely (HTTP 409/422/404).

**Quirks.** Server-side pruning of old read, unstarred articles (via updater cleanup) — retention is configuration-dependent; sanitization caveats ("title, author, url, enclosureMime… are not sanitized"); **no OPML endpoints in the API docs** (0 occurrences of "OPML" across the three API declarations — OPML exists in the app UI, unverified for API); unread counts embedded in feed/category payloads (count-centric); `ordering`/`pinned` are per-feed display settings stored server-side.

### 2.4 CommaFeed

**Sources:** Athou/commafeed `README.md` (master); live OpenAPI spec `https://www.commafeed.com/openapi.json` ("CommaFeed API", fetched 2026-12-29). README: "REST API; Fever and Google Reader API for native mobile apps; OPML import/export; OpenID Connect support; can automatically mark articles as read based on user-defined rules; push notifications".

**Protocol & auth.** REST+JSON under `/rest`; OpenAPI declares `basicAuth` (role `USER`) as the security scheme; credentials also persist as an encrypted cookie for the web app (README); OIDC delegation supported (users created on first login; admin role from provider claims). Public hosted instance (commafeed.com) plus self-host (Quarkus; H2/PostgreSQL/MySQL/MariaDB). API-key generate/revoke endpoints exist under `/rest/user/profile/apiKey/*` (header usage not documented in the spec — `unverified`).

**Domain model** (from OpenAPI schemas). **Entry**: `id` (string, ≤128 chars), `guid`, `title`, `content`, `rtl`, `author`, `date`, `insertedDate`, `feedId/feedName/feedUrl/feedLink/iconUrl`, `url`, `read`, `starred`, **`markable`**, **`tags`** (entry-level tags), `categories`, `enclosureUrl`/`enclosureType`, media description/thumbnail fields. **Subscription**: `id`, `name`, `feedUrl/feedLink/iconUrl`, `errorCount`, `message` (last fetch error), `lastRefresh`, `unread`, `pushNotificationsEnabled`. **Category** + `CategoryModificationRequest`; **UnreadCount** `{feedId, unreadCount, newestItemTime}`. **Settings** (per-user, server-side): `language`, `readingMode` (all/unread), `readingOrder` (asc/desc), `showRead`, `scrollMarks` ("in expanded view, scrolling through entries marks them as read"), `customCss`, `customJs`, `scrollMode`, `scrollSpeed`, `entriesToKeepOnTopWhenScrolling`, sharing settings, push-notification settings.

**Endpoints** (path list): category get/add/delete/modify/mark/unreadCount/entries/entriesAsFeed/collapse; feed get/entries/entriesAsFeed/subscribe (GET preview + POST commit)/unsubscribe/modify/mark/fetch/favicon/refreshAll/import/export; entry mark/markMultiple/star/tag (+ `GET /rest/entry/tags`); user settings/profile/initialSetup/register/passwordReset/deleteAccount/apiKey; admin user/metrics; `server/get`, `server/proxy`.

**Mutations & idempotency.** `MarkRequest` is the richest surveyed mark primitive: `id` = entry id / category id / `'all'` / `'starred'`, `read` boolean, plus guards: `olderThan`, **`insertedBefore`** ("pass the timestamp you got from the entry list to avoid marking entries that may have been fetched in the mean time and never displayed"), `keywords`, `excludedSubscriptions`, `tag`; batched via `markMultiple`. `StarRequest {id, starred}` — explicit set, not toggle (idempotent by construction).

**Quirks.** Server-side per-user settings including a mark-on-scroll behavior (`scrollMarks`) — presentation and state coupled as a *user choice*; entry `markable` flag (server says whether an entry may be marked — used to protect already-read entries in some views; semantics beyond the schema description unverified); unread counts pervasive; feed-error surfacing (`errorCount`, `message`) is part of the subscription model.

### 2.5 Feedbin

**Source:** github.com/feedbin/feedbin-api `content/*.md` (master, fetched 2026-12-29). Feedbin is a paid hosted service with an open-source Rails server.

**Protocol & auth.** REST+JSON at `api.feedbin.com`; HTTP Basic (`/v2/authentication.json` returns 200/401 as a credential check). Stateless; no OAuth documented. PATCH alternatives via POST exist for proxy-restricted clients.

**Domain model.** **Entries**: `id` (integer), `feed_id`, `title`, `url`, `extracted_content_url` (Feedbin's Mercury-Parser full-content service; HMAC-signed URLs), `author`, `content` (HTML, links rewritten to absolute; "sanitizing/escaping content is up to you"), `summary`, `published` (UTC), `created_at`; nullable title/author/content documented with an Atom example. Listing params: `page`/`per_page`, **`since`** (created-after ISO 8601), `ids` (≤100), `read`, `starred`, `mode=extended`, `include_original`, `include_enclosure`, `include_content_diff`. **Extended mode** adds `original` (pre-update entry JSON incl. the feed's original `entry_id` string), `images`, `enclosure` (`enclosure_url/type/length`, `itunes_duration`, `itunes_image`), Twitter-specific fields, `json_feed` metadata. **Subscriptions** `{id, created_at, feed_id, title, feed_url, site_url}` + `mode=extended` (`json_feed` metadata). **Taggings** `{id, feed_id, name}` (flat feed labels); tag rename/delete by name. **Icons** (host→URL map, 32×32). Entry counts: only `post_frequency` (entries/day series) — **no unread-count endpoint**.

**State as ID sets.** Unread, starred, updated, and recently-read are ID-set resources: `GET` returns arrays of entry_ids; `POST` adds; `DELETE` removes (≤1,000 ids per request; POST-alternative delete endpoints). Deleted-from-set = state change (mark read = delete from unread set). `updated_entries` lists entries modified after publication; entries keep `original` and can render an HTML `content_diff`. **`recently_read_entries`**: "a history of what the user has recently read… created if a user is on a post for 10 seconds on Feedbin, but you can use any metric that makes sense"; `GET` returns entry_ids "in the order these should be displayed"; `POST` creates records.

**Extra capabilities.** **Saved searches** CRUD (`name`, `query` e.g. `javascript is:unread`). **Actions** (rules): `{title, action_type: standard|notifier|mute, actions: [mark_read|star|send_push_notification|send_ios_notification], query, feed_ids, tag_ids}`, CRUD except delete ("Delete them at Settings → Actions" — API can't delete). **Pages**: `POST /v2/pages.json {url, title}` creates a full entry from a web page URL ("save webpages to read later"), returns the entry; deletable. **Imports**: OPML upload with per-feed status (`pending|complete|failed`) and import-status polling. No OPML export endpoint in the API docs (`unverified` whether one exists elsewhere).

**Quirks.** State model is set-of-IDs rather than counters; no folders (flat tags only); no server-side reader preferences; no progress/position beyond the recently-read history; content sanitization delegated to clients; full-content extraction is a separate signed service; actions can push notifications (a capability Otienne's design forbids locally — relevant only as an adapter-awareness note).

### 2.6 Feedly

**Sources:** developer.feedly.com is now redirected to an enterprise help center; the v3 API reference was captured from the Wayback Machine (developer.feedly.com, captures Dec 2021; fetched 2026-12-29 via web.archive.org). Pages used: home/nav, `/v3/auth/`, `/v3/streams/`, `/v3/markers/`, `/v3/subscriptions/`, `/v3/tags/`. `/v3/entries/`, `/v3/preferences/`, `/v3/opml/`, `/v3/boards/`, `/v3/collections/`, `/v3/annotations/`, `/v3/muteFilters/` exist in the nav but were not fetched (`details unverified`).

**Protocol & auth.** JSON+REST at `cloud.feedly.com/v3`; OAuth2 authorization-code flow (`GET /v3/auth/auth` → code; `POST /v3/auth/token` with `authorization_code` or `refresh_token`; Bearer access tokens with `expires_in` (~3,920s in example); refresh tokens valid until revoked; `POST /v3/auth/logout` invalidates the token family). Standard scope: only `https://cloud.feedly.com/subscriptions`. Developer (personal) access tokens and enterprise tokens are separate mechanisms (nav; details unverified). Access is gated: Enterprise API add-on, Pro for productivity integrations, review process for third-party reader apps.

**Pagination/sync.** Streams are the core read abstraction: a stream id can be `feed/<url>`, `user/<id>/category/<label>`, `user/<id>/tag/<label>`, or global resources (e.g. `global.all`, `global.saved`). `GET /v3/streams/contents` and `/v3/streams/ids` paginate via an opaque **`continuation`** string that "guarantees that no entry will be duplicated"; absence = end of stream. Sorting: feeds/categories by `crawled` (explicitly *not* published), tag streams by `actionTimestamp`; `ranked=newest|oldest|engagement`. Count caps: 1,000 (feeds/categories) / 500 (tags); ids 10,000/2,500. Delta sync: `GET /v3/markers/reads?newerThan=` returns `{entries:[ids], feeds:[{id, asOf}], unread:[ids], updated}` ("to sync local cache"); `GET /v3/markers/tags?newerThan=` returns recently tagged entry ids per tag.

**Domain model.** **Entry** (observed in stream responses): opaque string `id`, `unread`, `categories[]`, `tags[]`, `title`, `published`/`updated`/`crawled`, `alternate[]` (canonical link), `content`/`summary`, `author`, `origin {streamId,title,htmlUrl}`, `engagement`. **Subscription**: `{id: "feed/<url>", title, categories[], sortid, added, updated, website, visualUrl}`; page marked "This API is obsolete. Consider using the collections API instead." Categories are per-user with reserved globals (`global.all`, `global.must`, `global.uncategorized`, …). **Tags** on entries: `user/<id>/tag/<label>`; reserved `global.saved` (= starred/read-later "saved") and `global.read`; tag ids cannot contain `,<>?&/\^`. **Markers** = read-state subsystem. Unread counts: `GET /v3/markers/counts` returns per-feed/per-category counts + `global.all`; **counts capped at 1,000 per feed** ("the server will stop counting").

**Mutations & idempotency.** Single `POST /v3/markers` with `action`: `markAsRead` (entries / feeds / categories / tags, with `lastReadEntryId` or timestamp `asOf` — "alternative with timestamp (less accurate)"), `keepUnread` (**entries older than 31 days cannot be kept unread**), `undoMarkAsRead` (one-step revert to previous marker), `markAsSaved`/`markAsUnsaved` (alternative to `POST /v3/tags`). Tagging: `PUT /v3/tags/:t1,:t2 {entryId|entryIds}`; untag/delete documented as **no undo**. Subscriptions: POST creates *or overwrites* ("This call will overwrite the subscription, not merge"), `.mput`/`.mdelete` batch forms.

**Quirks (severity high for sync design).** **Entries older than 31 days are automatically marked as read**; `unreadOnly=true` queries are clamped to the past 31 days; `keepUnread` refuses >31 days. Count-based unread semantics are therefore lossy by design. Read-state coupling: marking read at feed/category level is marker-based (implicit range semantics) rather than per-ID. Engagement ranking exists as a first-class sort (`ranked=engagement`) — the anti-thesis of calm ordering, but optional. Preferences/OPML/boards/annotations endpoints exist in the nav (details unverified). No dismissed/hidden concept (mute filters are keyword/feed-level, Pro-gated).

### 2.7 Inoreader

**Sources:** inoreader.com/developers/ portal: index, `/developers/oauth`, `/developers/stream-contents`, `/developers/item-ids`, `/developers/rate-limiting` (fetched 2026-12-29). Other subpages (subscription-list, tag-list, mark-all-as-read, preference-*, edit-subscription, article-ids, sortids, stream-ids) are indexed by the portal; not all fetched — endpoint existence cited from the index/zone table, `details unverified` where so.

**Protocol & auth.** Google-Reader-shaped REST (`/reader/api/0/...`, form parameters, JSON) + `/reader/atom`. OAuth2: authorization endpoint `/oauth2/auth` with scopes `read` or `read write`; token + refresh at `/oauth2/token`; Bearer header. Zone model: Zone-2 (write) calls with a read-only token get `403` + `WWW-Authenticate: Bearer error="insufficient_scope"`. A legacy ClientLogin page is referenced by the OAuth page (`/developers/auth`; details not re-fetched).

**Pagination/sync.** `stream/items/ids`: `n` (default 20, max 1,000), `r=o` oldest-first, **`ot` start timestamp — "if `r=o` and the time is older than one month ago, one month ago will be used instead"** (read-lookback clamp), `xt` exclude-target (e.g. `user/-/state/com.google/read`), `it` include-target (starred/like), `c` continuation string ("If the `continuation` string is missing, then you are at the end"), per-item `directStreamIds` + `timestampUsec` (microsecond precision "needed"). `stream/contents`: same params; `n` max 100; returns full items with `id` (long form `tag:google.com,2005:reader/item/<hex16>`), `categories` (system states `reading-list`, `read`, `starred`, `broadcast`, `like` + folder labels), `title`, `published`, `updated`, `canonical`, `summary.content` (HTML), `author`, `origin`, optional `annotations` and Inoreader-Intelligence `summaries`. Portal guidance: use item-ids "for such purposes [read-state sync] … because it is a lot lighter".

**Domain model.** Subscriptions (list/add/edit), folders-as-tags (`tag/list`, `rename-tag`, `delete-tag`, `edit-tag` = mark endpoints), unread counts, preferences (`preference/list`, `preference/stream/set`) — server-side reader preferences; the zone table additionally lists `save-user-pref` and `mark-all-as-read-undo` and `active_search/create|delete` (details unverified). Article ID formats and "Sort IDs" are documented concepts (dedicated pages exist; not fetched).

**Rate limiting.** Daily quotas split into Zone 1 (reads) / Zone 2 (writes); documented defaults for Pro: **100 requests/day per zone** (Team/enterprise add-ons; increases only for public apps or custom plans). Response headers expose limits/usage/reset (`X-Reader-Zone1-Limit`, `X-Reader-Zone2-Usage`, `X-Reader-Limits-Reset-After`). This is by far the tightest surveyed quota.

**Quirks.** GReader lineage with microsecond timestamp requirements; monthly clamp on oldest-first reads; daily quotas make background sync designs hostile; entry tags/labels are server-side (`user/<id>/label/<name>` auto-applied from folders unless `includeAllDirectStreamIds=false`); no OPML API documented in the portal index (an OPML *checker tool* exists as marketing); annotations and AI summaries are server-side per-user entry metadata.

### 2.8 NewsBlur

**Source:** newsblur.com/api (full single-page API documentation, fetched 2026-12-29). NewsBlur is hosted with open-source server code.

**Protocol & auth.** REST endpoints returning JSON. Auth: session cookie `newsblur_sessionid` from `POST /api/login {username, password}` — or OAuth2 (`/oauth/authorize`, `/oauth/token`, Bearer) with self-serve app registration (Premium Pro to *create* an app; any plan to connect). `POST /api/signup`, `POST /api/logout`.

**Domain model.** Feeds with **three unread counts** (positive/neutral/negative — the "intelligence" classifiers' effect), per-feed trainers/classifiers (`GET /reader/feeds_trainer`, `GET /classifier/:id`, `POST /classifier/save` with `like_/dislike_[tag|title|author|feed]` scores). Stories identified by **`story_hash`** (`<feed_id>:<hex>`, e.g. `123:a1d62b`) — stable across feeds' story ids; story content includes original text extraction endpoints (`/rss_feeds/original_text`). Folders: hierarchical, a feed may live in multiple folders (`in_folder` disambiguation in move calls). **Hidden stories** exist: `river_stories?include_hidden=true` ("provided you have a 'Show Hidden Stories' button"). Saved/starred stories support **`user_tags` and `highlights`** (text highlights) on star. Social layer (blurblogs, share/unshare, comments, follows) is extensive.

**Read/sync surface.** `GET /reader/unread_story_hashes` (all unread hashes; `include_timestamps` for date order); `GET /reader/read_stories` (paged read history with `has_more`); `GET /reader/starred_story_hashes`; `GET /reader/river_stories` (feeds list, `page`, `order`, `read_filter=unread|all`, date filters, `query` (premium), `infrequent`, `limit`, `include_hidden`); `GET /reader/feed/:id` per-feed stories. Marks: `POST /reader/mark_story_hashes_as_read` (hash list; docs advise batching "up to 5 stories or once every 10 seconds"), `mark_story_hash_as_unread`, `mark_story_hash_as_starred/unstarred` (+tags/highlights), `mark_feed_as_read` (`feed_id` list, `cutoff_timestamp` + `direction=older|newer`), `mark_all_as_read` (`days` back). Feed management: `add_url`, `add_folder`, `move_feed_to_folder`, `move_folder_to_folder`, `rename_feed`, `delete_feed`, `rename_folder`, `delete_folder`, `save_feed_order`, `save_search`/`delete_search`. OPML: `GET /import/opml_export`, `POST /import/opml_upload`.

**Quirks.** Folder membership is many-to-many (unlike most surveyed models); intelligence counts (+/-/neutral) are a count-centric, opinionated model; search is premium-gated; pagination is page-number based (with `has_more`) rather than continuation tokens; no per-article progress beyond read/unread + read history; deprecated mark endpoints coexist with newer hash-based ones.

### 2.9 The Old Reader

**Source:** github.com/theoldreader/api `README.md` (fetched 2026-12-29).

**Protocol & auth.** "Current API tries to mimic the unofficial Google Reader API." JSON only (`output=json`); ClientLogin at `/accounts/ClientLogin` (token via password set in settings — OAuth sign-in users cannot get API tokens otherwise); `Authorization: GoogleLogin auth=<token>`; `/reader/api/0/token` compatibility endpoint.

**Domain model.** BSON ObjectIds for users/items/subscriptions (`feed/<ObjectId>`); standard GReader streams: reading-list, read, starred, **like**, **broadcast**, broadcast-friends(-comments); folders as `user/-/label/<name>`. Subscriptions: list (+`url`/`htmlUrl`/`iconUrl`), OPML export (`/reader/subscriptions/export`), `quickadd` (**free tier limited to 100 subscriptions** — enforced via error message), `subscription/edit` (title/folder move), `rename-tag`, `disable-tag` (moves feeds to default folder). `unread-count` for reading-list, folders, subscriptions, friends. `preference/list` and `preference/stream/list` "added for compatibility". Social: friends, follow/unfollow, comments, shared-item streams. Atom output (`/reader/atom/...`) for streams/states/folders.

**Mutations.** `edit-tag` (`i` item ids; `a=`/`r=` state streams: read, starred, like, broadcast (+annotation); unread = remove read), `mark-all-as-read` (`s` stream, `ts` in **nanoseconds** — `1371645508000000`; "does not work for starred/liked/shared/commented items").

**Quirks.** Starred/liked/shared items are excluded from bulk mark-read (protective coupling of states); free subscription cap; preferences endpoints exist but are compatibility stubs ("Added for compatibility"); no item-content write-backs beyond states/annotations.

### 2.10 Fever API (original spec; ecosystem of reimplementations)

**Source:** feedafever.com/api via Wayback Machine (capture of the original "API Public Beta" page; site fetched 2026-12-29 — live host unreachable; the archived page carries Shaun Inman's 2016 "I have officially suspended sales and support of Fever" notice; copyright line 2008–2021).

**Protocol & auth.** Single endpoint `http://yourdomain.com/fever/?api`; every request POSTs `api_key = md5(email + ':' + password)`; JSON responses (`api=xml` optional XML); every authenticated response carries `api_version`, `auth` (0/1), `last_refreshed_on_time` (Unix ts of most recently *refreshed* feed).

**Read/sync.** Designed "for maintaining a local cache of the data in a remote Fever installation": `groups` (+`feeds_groups` mapping via comma-separated `feed_ids` strings), `feeds` (+`is_spark`), `favicons` (base64 data URLs), `items` (`id, feed_id, title, author, html, url, is_saved, is_read, created_on_time`; **`total_items`**), and Hot links (`links` — popularity/temporal "temperature" view; ephemeral, "should not be cached in the same relational manner"). Item paging: fixed **50 items** per request via `since_id` (newest direction) / `max_id` (oldest direction) / `with_ids` (≤50). Sync state: `unread_item_ids` and `saved_item_ids` comma-separated lists; "one of these members will be returned as appropriate when marking…".

**Writes.** Only marks: `mark=item&as=read|saved|unsaved&id=…` (**no per-item `as=unread`** — instead `unread_recently_read=1` un-reads recently read items as a batch); `mark=feed|group&as=read&id=…&before=<unix ts of the client's most recent items request>`; super groups: `id=0` Kindling (all non-spark), `id=-1` Sparks. **"The public beta of the API does not provide a way to add, edit or delete feeds or groups"** — subscription management was promised for "a subsequent update" that never shipped.

**Quirks.** Read-only sync design (client mirrors server; server is authoritative for marks only); md5-of-credentials auth; no OPML, no preferences, no labels; the spec's stability promise ("Existing features… will not be removed or modified") made it the easiest compatibility target — FreshRSS, TT-RSS plugins, CommaFeed and Miniflux all implement it (observed in those projects' docs above).

### 2.11 Google Reader-compatible lineage (cross-cutting standard)

**Sources:** Miniflux `internal/googlereader/README.md`; The Old Reader API README; Inoreader developer portal (all above). FreshRSS's GReader API is the Version-0 Otienne backend and is documented separately elsewhere.

Shared grammar observed across Miniflux-GR, The Old Reader, and Inoreader: `ClientLogin` token auth (`GoogleLogin auth=` header / `T=` form field); stream IDs `user/-/state/com.google/{reading-list,read,starred,kept-unread,broadcast,like,broadcast-friends}`, `user/-/label/<name>`, `feed/<id-or-url>`; item IDs in long (`tag:google.com,2005:reader/item/<hex16>`), short-hex, and decimal forms; `stream/items/ids|contents` with `n`, `r=o`, `ot`/`nt`, `xt` (exclude), `it` (include), `c` continuation; `edit-tag` with `a=`/`r=` state adds/removes (this is how read/unread/star are set); `mark-all-as-read` with a timestamp bound; `subscription/quickadd|edit|unsubscribe`; `unread-count`; `tag/list`; `preference/*` stubs. Semantics worth noting: **`kept-unread`** is a distinct state stream (reunread-from-read marker) — the closest surveyed concept to "reopened/in progress"; continuation tokens are sometimes opaque, sometimes raw offsets (Miniflux documents its `c` as a numeric offset).

### 2.12 Brief notes on others

- **BazQux** — hosted; supports Google Reader-style API endpoints used by third-party clients, but no public official API documentation was found (closed/undocumented; not deep-dived per scope). `unverified`.
- **wallabag** (self-hosted read-later) and Instapaper expose write APIs for saved-article state; out of scope for feed reading but relevant if Otienne ever federates read-later externally. Not surveyed in depth here.
- **FreshRSS** — Version 0 target; its GReader web API (+ Fever/GReader compat) is covered by separate research; not repeated here.

---

## 3. Cross-API capability matrix

Legend: ✅ first-class · 🟡 partial/limited (see notes) · ❌ absent. "Counts" = unread counts exposed by API.

| Capability | Miniflux | TT-RSS | NC News | CommaFeed | Feedbin | Feedly | Inoreader | NewsBlur | Old Reader | Fever |
|---|---|---|---|---|---|---|---|---|---|---|
| Protocol style | REST/JSON | op-RPC/JSON, session | REST/JSON | REST/JSON | REST/JSON | REST/JSON | GReader-form REST | REST/JSON | GReader-form REST | form-param, single endpoint |
| Auth | API token + Basic | session `sid` login | Basic | Basic (+cookie/OIDC) | Basic | OAuth2 | OAuth2 | cookie or OAuth2 | ClientLogin token | `md5(user:pass)` |
| Multi-user isolation | ✅ (+admin) | ✅ | ✅ (NC users) | ✅ (+admin) | ✅ (1 account) | ✅ (+team scopes) | ✅ | ✅ (+social) | ✅ | 🟡 per-install |
| Subscriptions CRUD | ✅ (+discover) | 🟡 subscribe/unsub only | ✅ full | ✅ full | ✅ (+300 discovery) | ✅ (+overwrite warn) | ✅ add/edit | ✅ full (+folders) | ✅ (+100 cap) | ❌ |
| Folders/categories | ✅ flat | ✅ nested/tree | ✅ folders | ✅ categories | ❌ flat tags | ✅ categories | ✅ folders-as-labels | ✅ hierarch., multi-membership | ✅ labels | ✅ groups |
| Entries: html/author/dates | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ (html) |
| Stable entry identity | ✅ id + content `hash` | ✅ int id (+labels ids<−10) | ✅ guid+guidHash+fingerprint | ✅ string id + guid | ✅ id (+original entry_id) | ✅ opaque string id | ✅ long/short GReader forms | ✅ `story_hash` | ✅ ObjectId | ✅ int id |
| Updated-entry tracking | ✅ `changed_at` filters | 🟡 (updated view mode) | ✅ `/items/updated` | ✅ | ✅ `updated_entries`+diffs | ✅ `updated` field | ✅ | 🟡 | 🟡 | ❌ |
| Enclosures/attachments | ✅ (+playback pos.) | ✅ attachments | ✅ (+media thumb/desc) | ✅ | ✅ (+itunes meta) | 🟡 (seen in GR-format items; entries page unfetched) | 🟡 (not verified) | 🟡 | 🟡 (not documented in README) | ❌ |
| Read/unread | ✅ | ✅ | ✅ | ✅ | ✅ (ID set) | ✅ (+31-day auto-read!) | ✅ | ✅ | ✅ | ✅ (+batch-unread only) |
| Starred/saved | ✅ | ✅ (+published) | ✅ | ✅ | ✅ (ID set) | ✅ (=global.saved tag/markers) | ✅ | ✅ (+tags/highlights) | ✅ | ✅ `is_saved` |
| Unread counts | ✅ (optional `counts=true`) | ✅ pervasive | ✅ embedded | ✅ (+newestItemTime) | ❌ (ID set only) | ✅ capped 1000/feed | ✅ | ✅ (3 per feed) | ✅ | ✅ full ID list |
| Per-entry labels/tags | ❌ (feed tags only) | ✅ colored labels | ❌ | ✅ entry tags | ❌ (feed tags only) | ✅ tags | ✅ labels | 🟡 on saved stories | ✅ like/broadcast | ❌ |
| Annotations/highlights | ❌ | 🟡 article note | ❌ | ❌ | ❌ (annotations endpoint exists in v3-era docs, unverified here) | 🟡 annotations endpoint (unverified) | ✅ annotations | ✅ highlights | 🟡 broadcast note | ❌ |
| Read later | 🟡 push to 3rd-party | 🟡 published/star only | ❌ | ❌ | ✅ Pages (URL→entry) | ✅ tags/boards | 🟡 tags (unverified semantics) | 🟡 starred≈saved | ❌ | ❌ |
| Dismissed/hidden | ❌ | 🟡 archived feed | ❌ | ❌ | ❌ | ❌ (mute filters ≠ per-article) | ❌ | ✅ hidden stories (+include_hidden) | ❌ | ❌ |
| Reading progress / position | 🟡 audio playback pos. only | ❌ | ❌ | ❌ | 🟡 recently-read history | ❌ | ❌ | 🟡 read history | ❌ | ❌ |
| Server-side prefs | ✅ user settings object | 🟡 getPref read-only | ❌ | ✅ settings get/set | ❌ | 🟡 Preferences section (unverified) | ✅ preference/* (+save-user-pref) | 🟡 profile only | 🟡 compat stub | ❌ |
| Server-side search | ✅ (Postgres FTS) | ✅ search param | ❌ | ❌ (keywords in marks only) | ✅ +saved searches | ✅ search endpoints (unverified) | ✅ active_search (unverified) | ✅ (premium) | ❌ | ❌ |
| Rules / filters / classifiers | ✅ per-feed rule fields | ✅ server filters (not API-managed) | ❌ | ✅ auto-mark rules (feature; API mgmt unverified) | ✅ Actions CRUD (no delete) | 🟡 muteFilters (unverified) | ❌ (power features UI-side) | ✅ classifiers API | ❌ | ❌ |
| Saved searches | ❌ | ❌ | ❌ | ❌ | ✅ | 🟡 (unverified) | 🟡 (unverified) | ✅ | ❌ | ❌ |
| Mark-many cutoff guard | ✅ published-before-now | ✅ catchupFeed modes | ✅ newestItemId | ✅ insertedBefore/olderThan | n/a (ID sets) | ✅ lastReadEntryId/asOf | ✅ (GReader ts; unverified page) | ✅ cutoff+direction / days | ✅ ts (ns) | ✅ before |
| Delta-sync feed | ✅ changed_before/after | 🟡 since_id | ✅ lastModified | ✅ (ids by time params) | ✅ since | ✅ markers/reads newerThan | ✅ ot + continuation | ✅ unread hashes+timestamps | 🟡 ot/nt | 🟡 since_id/max_id |
| Refresh trigger | ✅ feed/category/all | ✅ updateFeed (+force) | ✅ admin updater API | ✅ refreshAll | ❌ (server-managed) | ❌ (server-managed) | ❌ | ✅ refresh_feeds (poll ≤1/min) | ❌ | 🟡 last_refreshed_on_time |
| OPML via API | ✅ import+export | ❌ | ❌ (API docs silent) | ✅ import/export paths (format of export unverified) | ✅ import (+status) | 🟡 OPML section (unverified) | ❌ | ✅ import+export | ✅ export | ❌ |
| Full-content extraction | ✅ fetch-content endpoint | ❌ | ❌ | ❌ | ✅ extracted_content_url service | ❌ (server-side) | ❌ | ✅ original_text | ❌ | ❌ |
| Rate limits documented | ❌ (self-host) | ❌ | ❌ | ❌ | ❌ | ✅ enterprise quotas (pricing page; unverified) | ✅ zones, daily, headers | ✅ guideline (1 poll/min) | ❌ | ❌ |
| Extension points | ✅ integrations/webhooks (read-only in API) | ✅ plugin API methods | ✅ NC app ecosystem + updater API | ✅ ships Fever+GReader compat | ✅ signing-key services | ✅ enterprise webhooks (unverified) | ❌ | ✅ MCP/CLI ecosystem | ❌ | ✅ as compat target |

### Common core (observed in ~all APIs)

Users w/ per-user isolation · subscription list w/ feed+site URL, title, icon · folders/categories (Feedbin excepted) · entries with stable per-user IDs, HTML content, author, timestamps · read/unread · starred/saved · per-item marks · mark-many-as-read with a cutoff bound · pagination (offset/limit **or** continuation) · error signaling suitable for UI mapping.

### Optional / divergent

Unread counts (Feedbin absent; Feedly capped) · folders (Feedbin) · entry-level tags (about half) · annotations (three) · server prefs (four-ish) · search & saved searches (four) · rules/actions/classifiers (four) · OPML (about half) · refresh triggers (five) · full-content services (three) · read history (two) · dismissed/hidden (one) · per-article progress (zero) · social (two).

---

## 4. Backend contract implications

**Everything in this section is a proposal** grounded in the observed facts above, not an approved design. Where a proposal touches approved Otienne behavior, it only suggests *contract mechanics* that would preserve that behavior.

**P1. Article identity must be composite and server-id-independent.** Every surveyed backend issues per-user, per-backend IDs of wildly different shape (64-bit ints, ObjectIds, opaque strings, `feedId:hash`, guidHash pairs) and several change representation between endpoints (Miniflux-GR feed URLs vs numeric IDs; NC v1-2→v1-3 star addressing). The canonical model should define an article as *(source identity, publisher identity (guid), content fingerprint)* with the backend's native ID as an opaque handle — matching the approved rule that "backends return opaque handles" — so adapters can implement dedup and re-identification (NC fingerprint guidance, Miniflux `hash`, Feedbin `original.entry_id`) instead of the app hard-coding any scheme.

**P2. Canonical article state = unread/read + starred; everything else is an adapter-mapped extension.** The matrix shows read/unread + starred are universal; kept-unread (GReader), archived (TT-RSS), hidden (NewsBlur) hint at in-progress/dismiss analogs but none is portable. Otienne's approved "app-only state mapping is implementation detail behind the Backend adapter" is the only design that survives all ten backends. The contract should still *name* the states (three-state reading, read later, dismissed, progress) and let adapters declare which are server-synced vs device-local per user.

**P3. Make "mark many read with cutoff" the canonical bulk mutation.** All ten APIs either require or support a cutoff guard (`newestItemId`, `before`, `lastReadEntryId`, `insertedBefore`, `ts`, `days`). Canonical form: `markRead(scope, cutoff)` where scope ∈ {source, group, all} and cutoff is the client's newest known article — this is idempotent under replay and directly translatable to every adapter (Feedbin: expand to ID set via unread hashes + timestamp order).

**P4. Model sync as capability-flagged delta queries, not as one mechanism.** Observed delta primitives: updated-since item lists (NC, Feedbin), state-op logs (Feedly `markers/reads`), ID-set diffs (Feedbin unread/starred sets, Fever unread_item_ids), ID cursors (TT-RSS `since_id`, Miniflux `after_entry_id`/`changed_after`). Contract proposal: per-scope change cursor + "list article IDs by state" operation + declared capability when true delta logs are unavailable (fallback = re-list). Never rely on HTTP conditional requests for API sync (they appear only in server-internal feed fetching, e.g. Miniflux's stored `etag_header`).

**P5. Pagination: opaque continuation + guaranteed-stable order.** Feedly's continuation "guarantees no duplicates"; Miniflux guarantees `id` as final sort key; GReader-family `c` is sometimes a raw offset. Contract: opaque cursor + documented total ordering with an immutable tiebreaker; adapters degrade offset-based backends into cursors.

**P6. Unread counts must be optional, internally usable, and never authoritative or user-visible.** Feedbin lacks them; Feedly caps at 1,000 and auto-reads >31 days. Internal caching/use is allowed if useful, but if the app never *requires* counts, every surveyed backend is supportable; if UI depended on them, Feedbin would be impossible and Feedly would show wrong data.

**P7. Retention and auto-state-change policies are capabilities.** Feedly 31-day auto-read; Nextcloud cleanup of old read/unstarred items; Miniflux flush-history (with tombstones). Contract proposal: a declared `retention`/`autoStateChanges` capability so the app can (a) warn calmly, (b) keep dismissed/progress locally when the backend would prune them, and (c) never lose state silently. Conversely, Otienne's own future self-hosted backend should adopt Miniflux's tombstone idea for anything deletable that must not resurrect on refresh (matches the approved "dismissal survives publisher edit/re-publication").

**P8. Preferences: declare sync availability per item-group.** Surveyed support ranges from rich settings objects (Miniflux, CommaFeed) to read-only (TT-RSS `getPref`) to none (Feedbin, NC API, Fever). The approved Backend doc's "capability flag: server-side sync vs device-local" maps cleanly; propose the contract also distinguishes *presentation* prefs from *reading-state* (article) state, since some backends conflate them (CommaFeed `scrollMarks`).

**P9. Auth/session stays behind the Auth doc; contract exposes only credential-kind + refresh metadata.** Families observed: Basic/password (incl. Fever's md5 and GR ClientLogin token exchange), OAuth2 w/ refresh (Feedly, Inoreader, NewsBlur), per-user API tokens (Miniflux, CommaFeed), stateful sessions (TT-RSS `sid`). Quota/scopes are adapter concerns (Inoreader's 100/day Zone-2 quota and scope-split argue for adapter-owned backoff + capability-gated writes).

**P10. Refresh must be an explicit, adapter-translatable operation.** Miniflux (feed/category/all, sync or queued 202), TT-RSS `updateFeed`, NC admin updater, CommaFeed `refreshAll`, NewsBlur `refresh_feeds` (≤1/min guideline) all support explicit refresh; hosted backends (Feedly, Feedbin, Inoreader) manage fetching server-side and expose none. Contract: `requestRefresh(scope)` optional capability + server-managed fallback — consistent with the approved "no automatic content refresh" rule (the app only ever refreshes on explicit reader action regardless).

**P11. OPML as optional import/export capability** (present in ~half the surveyed APIs, with wildly different fidelity — Miniflux exports per-feed settings namespaces, Feedbin reports per-item import status). Post-Version 0 add-feed flows should treat OPML as bulk transport only, never as the canonical subscription model.

**P12. Avoid importing surveyed misfeatures into the canonical model:** no engagement ranking as a list mode (Feedly `ranked=engagement`); no guilt-mechanic counts (all count-centric APIs); no notification-capable rules (Feedbin notifier actions) even though rules as *reader-declared filters* (Feedbin Actions, NewsBlur classifiers, Miniflux per-feed rules) are a reasonable future capability flag — matching the approved "future rules" capability mention.

---

## 5. Open questions

- **OQ-A.** Should the future fully self-hosted Otienne backend store reading progress/dismissed as first-class server state (no surveyed API does; only history analogs exist), or mirror the adapter-mapping approach used for GReader? (Affects whether adapters to Otienne-backend can be symmetrical with GReader adapters.)
- **OQ-B.** Canonical entry identity: which composite is primary — (feed, guid-hash) as in NC/CommaFeed, or content fingerprint as in NC `fingerprint`/Miniflux `hash`? Publisher edits and re-publications (Feedbin `updated_entries`, Miniflux `changed_at`) argue for keeping both.
- **OQ-C.** If a target backend has entry-level tags (Feedly, Inoreader, CommaFeed, NewsBlur-saved), should read-later/dismissed ever be *mapped onto* reserved tags for cross-device sync, or does that violate "state is durable… not browser-only/app-only" less than risking server-coupled semantics? (Feedly documents untag/delete as irreversible; Fever/TT-RSS show tags can be server-opinionated.)
- **OQ-D.** Does the contract need an explicit "kept-unread"-like transition (GReader's distinct re-unread marker) to implement unread→in-progress→unread reversals cleanly on GReader-family adapters?
- **OQ-E.** Verification debt for a future adapter spike: Feedly `/v3/entries`, `/v3/preferences`, `/v3/opml`, `/v3/boards`; Inoreader preference/mark-all-as-read/edit-subscription pages; CommaFeed export format and API-key header; NC API v2 status; TT-RSS `shareToPublished` sanitization semantics.

---

## 6. Sources

All accessed 2026-12-29. Raw documents cached during research under `/tmp/opencode/rssapi-cache/`.

**Miniflux**
- API reference (website, points to in-repo reference): https://miniflux.app/docs/api.html
- REST API reference: https://raw.githubusercontent.com/miniflux/v2/main/internal/api/README.md (main branch; website notes releases ≤ 2.3.6 lack it)
- Fever compatibility: https://raw.githubusercontent.com/miniflux/v2/main/internal/fever/README.md
- Google Reader compatibility: https://raw.githubusercontent.com/miniflux/v2/main/internal/googlereader/README.md

**Tiny Tiny RSS**
- API Reference: https://tt-rss.org/docs/API-Reference.html

**Nextcloud News**
- Developer docs index: https://raw.githubusercontent.com/nextcloud/news/master/docs/developer.md
- External API v1-2: https://raw.githubusercontent.com/nextcloud/news/master/docs/development/api/api-v1-2.md
- External API v1-3: https://raw.githubusercontent.com/nextcloud/news/master/docs/development/api/api-v1-3.md
- External API v2 (declaration): https://raw.githubusercontent.com/nextcloud/news/master/docs/development/api/api-v2.md
- Clients list: https://raw.githubusercontent.com/nextcloud/news/master/docs/clients.md

**CommaFeed**
- README: https://raw.githubusercontent.com/Athou/commafeed/master/README.md
- OpenAPI 3 spec (live service): https://www.commafeed.com/openapi.json

**Feedbin**
- API documentation: https://raw.githubusercontent.com/feedbin/feedbin-api/master/content.md → individual pages under https://raw.githubusercontent.com/feedbin/feedbin-api/master/content/ (actions, authentication, entries, entry-counts, extract-full-content, feeds, icons, imports, pages, recently-read-entries, saved-searches, starred-entries, subscriptions, supporting-twitter, taggings, tags, unread-entries, updated-entries)

**Feedly** (archived — live docs moved to an enterprise help center at developers.feedly.com)
- Site + nav: https://web.archive.org/web/20220112232106/https://developer.feedly.com/
- Authentication: https://web.archive.org/web/20211206055429/https://developer.feedly.com/v3/auth/
- Streams: https://web.archive.org/web/20220112232105/https://developer.feedly.com/v3/streams/
- Markers: https://web.archive.org/web/20211206055419/https://developer.feedly.com/v3/markers/
- Subscriptions: https://web.archive.org/web/20211206055442/https://developer.feedly.com/v3/subscriptions/
- Tags: https://web.archive.org/web/20211206055503/https://developer.feedly.com/v3/tags/

**Inoreader**
- Developer portal index: https://www.inoreader.com/developers/
- OAuth 2.0: https://www.inoreader.com/developers/oauth
- Stream contents: https://www.inoreader.com/developers/stream-contents
- Item IDs: https://www.inoreader.com/developers/item-ids
- Rate limiting: https://www.inoreader.com/developers/rate-limiting

**NewsBlur**
- API documentation (single page): https://newsblur.com/api

**The Old Reader**
- API documentation: https://raw.githubusercontent.com/theoldreader/api/master/README.md

**Fever**
- Original spec via Wayback Machine: https://web.archive.org/web/2020id_/https://feedafever.com/api (live host feedafever.com unreachable 2026-12-29; page includes the product-discontinuation notice)
