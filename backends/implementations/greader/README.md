# GReader backend

Google Reader API backend variant for Version 0, exposed through the FreshRSS over GReader service representation (`FreshRSS (GReader)`) and its `freshrss` behavior profile. FreshRSS connects through its standard GReader API; further GReader-compatible representations are added only after implementing and testing their explicit behavior profiles (cross-server GReader APIs differ in base paths, auth/token rules, endpoint subsets, IDs, timestamps, and stream quirks). No server-specific assumptions in the app.

- [`auth/`](auth/README.md) — GReader auth provider for the approved [Auth](../../../docs/foundations/technical/design/auth.md) doc; independent of the Backend adapter.
- [`runtime/`](runtime/README.md) — private session runtime shared by the auth provider and Backend adapter, wrapping `greader_api` without exposing credentials.
- [`adapter/`](adapter/README.md) — GReader Backend adapter implementing the feed read path for the approved [Backend](../../../docs/foundations/technical/design/backend.md) doc.

The auth provider is the Rust `calmcolumn-greader-auth` crate, the internal runtime is `calmcolumn-greader-runtime`, and the Backend adapter is `calmcolumn-greader-adapter`. FreshRSS-specific behavior, including native Form/HTTP auth, direct OIDC/redirect sign-in, and future server-side preferences, belongs to the extension-only FreshRSS backend; migration from GReader to FreshRSS extension is deferred. The Version 0 scope exposes only the FreshRSS-over-GReader profile (`freshrss-greader`); each additional GReader-compatible representation needs its own implemented and tested profile or a separate provider if the profile is too different.

## Research implementation notes

These notes record implementation decisions, known limits, and future work moved out of the external GReader/FreshRSS research reports. External findings and sources remain in [GReader and FreshRSS](../../../docs/foundations/technical/research/greader-and-freshrss.md), [GReader-compatible services](../../../docs/foundations/technical/research/greader-compatible-services.md), and [backend/auth research](../../../docs/foundations/technical/research/backend-and-auth.md).

### Client library notes (`greader_api`)

- `greader_api` 0.8.0 is used without a fork, isolated behind the runtime. It is GPL-3.0-or-later, like the workspace, which constrains any combined-work licensing; keep the integration isolated or implement a small native wire layer if that changes.
- Its API exposes endpoints that are no-ops or errors on FreshRSS (`preference_stream_list`, `subscribed`, `items_count`) and unread-count helpers that must never be called or surfaced.
- FreshRSS auth tokens never expire, so the crate's automatic re-login path only triggers on rejected tokens (for example password reset/API disable). The runtime stores a token-only client after login and suppresses automatic re-authentication so expiry surfaces as session expiry; the API password is retained only by the auth provider's protected storage/credentials path as needed for explicit silent renewal.
- Adapt the GReader auth/runtime/backend traits and Tauri bridge to async; keep the auth provider as the only component that logs in, validates, and clears sessions, and give the Backend adapter a data-only capability. Keep raw forward-compatible fields/JSON where the typed crate drops them, if future FreshRSS fields (`frss:*`, canonical links) are needed.

### Gaps and future work relative to GReader/FreshRSS

1. **Token-only expiry handling is moot; credential lifetime is unbounded.** FreshRSS tokens never expire, so the crate's re-login path only triggers on 401 after a password reset or API disable. The crate cannot distinguish wrong credentials from a revoked/invalid token (both → `AccessDenied`), and `503` (API disabled) surfaces as `UnexpectedStatus`. Future work needs an explicit `AuthFailure::{BadCredentials, ApiDisabled, ServerConfig}` taxonomy and a cheap verify probe (`user-info` or `check/compatibility`).
2. **Credentials must be retained for explicit recovery.** Because tokens don't expire but can be invalidated out-of-band, transparent recovery requires the raw API password; treat `(username, API password)` as persistent protected secret with tokens as disposable derived cache.
3. **Endpoints that 400/501 on FreshRSS are still exposed.** `preference_stream_list`, `subscribed`, and `items_count` fail at runtime; `unread_count` works but is product-forbidden. Capability flags must come from server kind/profile, not method existence.
4. **Richer item fields are unreachable.** `canonical`, feed `guid`, `frss:priority`, enclosure thumbnails/medium, and full (>500 KB) content cannot be obtained because FreshRSS doesn't send them — not a crate defect. The contract must not require guid-level identity or full-content guarantees from GReader backends; content truncation at 500 KB/`summary` is the FreshRSS reality.
5. **No logout, session invalidation, or multi-account token isolation.** Protocol property: sign-out is local; re-connect requires credentials.
6. **No retry/backoff/timeout policy or conditional requests.** Sync is client-driven with explicit refresh only.
7. **No raw response exposure for forward-compatible fields** (typed-only). An CalmColumn-owned adapter should keep raw JSON around for `frss:*` evolution if needed.

### Contract and storage recommendations

- **Model three credential tiers, not "a session":** (a) account record (server base URL + username), (b) API password (persistent secret, OS keychain/protected storage per the approved Auth doc), (c) derived token pair (auth token + POST token; pure cache, rebuildable, never persisted as authority). Sign-in = `ClientLogin` + `token` + `user-info` verification; sign-out = local secret destruction; "session expired" as a UI state should not exist for FreshRSS — only "credentials rejected" and "API disabled".
- **Capability flags (proposed set):** `item_states: {read, starred}` (always for GReader), `labels` (user labels incl. auto-create/rename/delete), `folders` (single-folder-per-feed semantics), `feed_management` (subscribe/unsubscribe/rename/move/quickadd), `opml_import/export`, `mark_all_as_read` (with `older_than`), `unread_counts` (**must be false/unused in CalmColumn**), `preferences_api` (false for FreshRSS), `stream_kinds: {main, important}` (FreshRSS-specific), `per_item_delete` (absent), `search` (absent). Flags are per-backend, declared by the adapter, not probed at runtime.
- **Identity and storage:** local article PK = `(account_id, backend_item_id)` where `backend_item_id` is the opaque decimal id string (store long form only for display parity). Store alongside: feed id, reception timestamp (derivable from id, but store it — ids are µs timestamps and `ot` needs seconds→µs padding `<sec>000000`), publication time, and a locally generated stable UUID for cross-backend migration of user state (dismissal/progress must survive feed refetches and, ideally, backend migration — impossible via GReader ids alone).
- **State mapping:** read ↔ `com.google/read`; starred ↔ `com.google/starred`; dismissed and reading progress have no server state — recommended mapping is CalmColumn-local only (private, per-user, syncable through CalmColumn's own preference channel when Backend docs provide one), not through a pseudo-label, because labels are visible/deletable in the FreshRSS UI and would leak product state into another app's namespace. Flag as an explicit design decision (OQ).
- **Sync/refresh architecture:** explicit refresh only. Incremental pull per stream: `stream/contents` (or `items/ids` + `items/contents` for batching) with `r=o` ascending + continuation for backfill, and `ot=<last_seen_sec>` watermarks (verified to compare against insertion-id µs, OR-ed with `lastModified`); deletion detection needs full re-listing or tolerance of ghost items (no tombstones in the protocol). Restore-as-you-left is local-cache-driven.
- **Pagination rule:** continuation is an item id; a page request must resend identical filter params; on filter-changing mutations mid-pagination (mark-as-read while walking an unread list), rely on post-#9727 semantics (no lost rows) but re-verify per server version (conformance test).
- **Counts policy:** lists are windows/cursors and never expose counts to the UI. Internal count storage/use is allowed if useful, but counts are not required; never make new-item detection depend on `unread-count.newestItemTimestampUsec` when local max-id watermarks suffice.
- **Error taxonomy:** map 401 → `AuthRejected` (`Google-Bad-Token` header optional), 400 → `Rejected` (unsupported op/bad ref), 501 → `UnsupportedOutput`, 503 → `ApiDisabled`, text-`OK` → success, JSON-with-`errors` → server message (The Old Reader style), non-2xx HTML → `ProxyConfigError` (fits FreshRSS's #1 support issue). All mutations are idempotent by design; retries safe.
- **Conformance material:** encode the GReader profile FreshRSS implements (paths, params, response shapes incl. `frss:priority`, `summary`-not-`content`, category-vs-label `type` discriminator, µs `ts`) as the FreshRSS adapter's conformance suite, with the version-pinned quirks as explicit cases.

### Edge cases and conformance-test ideas

1. Long-form ↔ short-form id round-trip (`tag:google.com,2005:reader/item/<hex>` in, decimal out; leading-zero decimal guarded).
2. Continuation stability when the continuation item leaves the filter mid-walk (post-#9727) and when it is star-unstarred mid-walk of a starred list.
3. `ot` semantics: verify items are filtered by reception µs id (`<sec>000000`) OR `lastModified`, not publication date; construct an item with a publication date far in the past.
4. `mark-all-as-read` with `ts` in µs equals id-space; assert nothing newer than watermark is touched; assert idempotent second call affects 0 rows.
5. Re-subscribe existing feed URL → 400; subscribe by numeric id → silent `OK` no-op; unsubscribe unknown → 400.
6. Label with `/`, `+`, `&`, fullwidth-lookalikes (`＆`) in name: path-form listing, query-form `?s=`, and raw tag names in item categories (post-#9968/#9998).
7. `user/<username>/label/<name>` accepted in `edit-tag` `a=`/`r=` and `subscription/edit` `a=`/`r=`, rejected (silently, `OK`) in `rename-tag`/`disable-tag`/`mark-all-as-read` on ≤1.31.1.
8. `summary` truncation at exactly 500,000 chars; enclosure `type` fallback to `medium`/`image`.
9. Compat-mode read-state inference: unread items have no `unread` category; a bare feed-tag string in `categories` must not be confused with a label.
10. 401 carries `Google-Bad-Token: true` (not `X-Reader-Google-Bad-Token`) — clients keying on Google's header name behave differently.
11. Empty/`x` POST token accepted by FreshRSS (FeedMe/Reeder compat) — decide whether CalmColumn always sends a real token (recommended) regardless.
12. Hidden/muted feeds: absent from `subscription/list` and reading-list streams; their items must not resurface via `mark-all-as-read` on `reading-list`.
13. API-disabled server → 503 before auth (unauthenticated probe must not misreport as auth failure).
14. Deleted-then-recrawled entry: new id for same GUID — assert dismissal/progress keyed on old id does not silently transfer (or define explicit re-link heuristics as out of scope).
15. `stream/items/contents` with a mix of valid, deleted, and malformed ids: valid ones returned, no error.
16. OPML import with existing feeds/duplicates; response bare `OK` (no count) vs The Old Reader's `OK: <count>`.

### Open questions

1. **Dismissal and reading-progress server mapping:** local-only vs reserved-label (e.g. `user/-/label/CalmColumn/dismissed`) — UI-visibility and deletion-by-user risks vs multi-device sync benefits. Recommendation: local-only for v0, revisit when preference sync exists.
2. **`greader_api` dependency vs native adapter:** GPL-3.0 licensing and unusable-on-FreshRSS endpoints push toward a small native Rust client in an adapter; confirm direction.
3. **Retention-driven identity churn:** should CalmColumn warn/query when a locally-known item id vanishes from the server (ghost cleanup policy)?
4. **`ts` unit pinning:** confirm µs with a live FreshRSS instance and, if the nanosecond comment is wrong, propose an upstream doc fix.
5. **Reserved-label UI exposure on FreshRSS:** unverified whether FreshRSS plans protected labels; watch upstream before relying on any label-based extended state.
6. **Watermark choice:** raw `ot` seconds vs storing full µs ids and issuing `ot = id_sec` (lossy) — decide precision policy for incremental sync.
