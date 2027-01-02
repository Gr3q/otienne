# Backend

> **Status:** Approved: ownership, capabilities, and backend variants. Backend connection, authentication, and session lifecycle are handled by the [Auth](auth.md) doc. No APIs, protocols, data formats, or stack choices; those remain implementation and architecture decisions as Version 0 proceeds.

Evidence: [technical research](../research/README.md), [backend contract architecture](../research/backend-contract-architecture.md), [GReader and FreshRSS](../research/greader-and-freshrss.md), [GReader-compatible services](../research/greader-compatible-services.md), [Reader API survey](../research/reader-api-survey.md), [feed standards and identity](../research/feed-standards-and-identity.md), [local storage architecture](../research/local-storage-architecture.md), [HTTP wire contract](../research/http-wire-contract.md), and [backend, auth, and protocol research](../research/backend-and-auth.md). These are external findings and proposals, not approved design direction; implementation decisions and known limits live in implementation READMEs.

## Purpose

Every screen/flow/feature that reads or changes reader data uses the app's approved backend behavior, never a specific backend implementation, using the signed-in per-user session established through the [Auth](auth.md) doc. That behavior answers: *What can the app ask the backend to do or know, per user, without knowing the backend?* UX defines required capabilities; backend features never drive UX.

## Backend variants

| Backend | Status | Description | Users | Server-side preferences |
| --- | --- | --- | --- | --- |
| **GReader** | First/current | Generic GReader API backend; Version 0 exposes the FreshRSS over GReader representation (`FreshRSS (GReader)`) through FreshRSS's standard GReader API; other GReader-compatible representations added after testing. Provides feeds/articles/read/starred state; app-only states (progress, read later, dismissed) mapped behind adapter. Labels/tags unexposed. Connects via GReader adapter. | Reader accounts from start; Version 0 FreshRSS (GReader) API-password credentials through the [Auth](auth.md) doc; no web SSO | **Version 0:** local per user on device |
| **FreshRSS extension** | Version 0 (auth + pre-release v1 read-only API path) | FreshRSS-specific extension-only backend; Version 0 provides native FreshRSS Form/HTTP redirect auth, direct OIDC/SSO redirect, and extension-backed sessions through the `freshrss-extension` representation (`FreshRSS (extension)`) using the generic ClientAuth bridge extension, plus a pre-release v1 read-only CalmColumn extension API for paginated sources, view-filtered sparse article summaries, bounded delta sync, conditional reads, and explicit refresh consumed by `calmcolumn-freshrss-adapter`. Server-side state/writes, preferences, article content, export, and migration from GReader/plain FreshRSS remain deferred; the service requires both extensions. | FreshRSS users; native Form/HTTP redirect/none and direct OIDC auth through the [Auth](auth.md) doc | Planned server-side per user (not yet implemented) |
| **Fully local** | Version 0 | On-device backend exposed as `On this device`; no server required; feeds/articles/user state local; Version 0 has no Add source flow; reads sources already present on the backend. | Local users from start; username sign-in (provisional, no password); isolated per user on device | Local per user (no cross-device sync) |
| **Fully self-hosted** | Future | Standalone self-hosted service behind the same backend behavior. | Per-user accounts/state from start | Server-side per user |

**Every backend has users from the start**, exactly like GReader/FreshRSS servers; never assume single user/device/shared state.

### What changes per backend
Persistence location/method; preference/app-state sync; available capabilities. Backend connection and sign-in options follow the [Auth](auth.md) doc.

### What never changes per backend
All UX flows/screens/copy/count-free rules/state semantics and behavior; users first-class and records/operations scoped per user; no backend-specific identifiers/concepts/logic in UI (backends return opaque handles).

## Ownership

### Backend owns
- **Users/identity:** accounts, per-user isolation, user-facing preferences/app state; validates sessions established through the [Auth](auth.md) doc.
- **Durable reader data:** sources/subscriptions, articles, source settings, reading state (unread/in progress/read), progress/position, read later, starred, dismissed. Tags deferred. Reading state/progress/read later are article state, not presentation preferences.
- **Durable preferences where supported** (detailed below): gesture-hint dismissed state, Post-Version 0 onboarding state, Show read per page, First X (global + per-source overrides), Include in Feed, reading typography/layout/accessibility presets, progress visibility, immersive mode, and future swipe mapping.
- **Capability metadata:** supported features (server-side pref sync, Post-Version 0 full feed options/feed-derived filtering, future rules/subscription levels; OPML deferred; tags deferred).

### App owns
Presentation/navigation/gestures/animation/copy/accessibility; per-user on-device cache/offline queue; optimistic updates/rollback; local per-user preference persistence when server-side unavailable. Backend connection selection and session state are handled through the [Auth](auth.md) doc.

### Never part of the backend
Unread counts as required/displayed value (the design must not force UI to fetch/show them; hidden-item aggregates not exposed to copy); screens assuming SSO, one credential type, or other FreshRSS specifics; backend-specific auth details (handled by the [Auth](auth.md) doc).

## Backend capabilities

All operations are scoped to the signed-in user established through the [Auth](auth.md) doc.

### First-run state & user state
Whether user has any sources (Version 0 "No sources yet"; future Post-Version 0 onboarding); gesture-hint shown/dismissed (Version 0 account pref); Post-Version 0 onboarding state (`not_started`/`completed`/`skipped`); empty-state signals ("your feed is ready", no sources, waiting for first articles).

### Sources & feeds
List source feeds with metadata needed by cards/Source controls/Source view/Feed controls (name, favicon/site, settings summary). Version 0 reads sources present on backend; **no Add feed flow Version 0**. Post-Version 0: add source (address discovery → candidates → preview metadata/sample articles → add with advanced options; duplicate detection; full option coverage; no category picker quick path); edit options/feed management; feed-derived filtering options from feed item data (CUR-12). Include-in-Feed flag, per-source First X override, source-level settings; fetch/mute/refresh status; article freshness/refresh operation.

### Articles, lists & state
Fetch lists:
- **Feed:** Include in Feed, Show read, Read later exclusion, First X per source rules.
- **Later:** Read later = deferred non-dismissed; In progress = in-progress non-dismissed not deferred.
- **Favourites:** starred non-dismissed.
- **Dismissed:** dismissed only, newest dismissed first.
- **Source view:** non-dismissed from one source, no First X cap.
- **Reader:** content, metadata incl. word count/read-time inputs when available, saved position, outline headings, footnote targets, original link.

Apply mark read/unread, update progress, read later/un-defer, star/unstar, dismiss/restore idempotently. Reading transitions unread → in progress → read.

**Reading signals stored separately from detection heuristic (per article/user):** last opened/read time, first opened timestamp, progress position/tracker + update time, current reading state, completion/manual-override source. Used only for resume, ordering (In progress most recently read first), detection; never engagement analytics/recommendations/notifications/profiling; enables OQ-42 recalibration.

Stable article identity across refreshes/updates; dismissal survives publisher edit/re-publication of same item; restore/dismiss never changes reading/progress/read later/star. Pagination/cursors/load-more, newest-first. No unread counts required/displayed.

### User preferences & content controls
All per user; read/write/validate/reset semantics; backend decides storage:
- Version 0 gesture-hint dismissed state; Post-Version 0 onboarding completion/skip; First X set in Feed controls.
- Show read per page: Feed, Later, Favourites, Dismissed, Source view.
- Reading preferences: preset, text size, line spacing, page width, reading typeface (incl. accessibility), show progress, immersive mode; sync when server prefs available else local.
- First X per feed: global default (All/preset/custom) + per-source override (use default/All/number).
- Include in Feed per source.
- Future: swipe mapping/display prefs.
- Capability flag: server-side sync vs device-local (FreshRSS extension backend once the CalmColumn FreshRSS extension implements server-side preferences; local Version 0; self-hosted server).
- **Reset presentation settings:** resets Include in Feed + First X/overrides only; never reading state, progress, read later, star, dismissed, gesture hint, Post-Version 0 onboarding.
- **Post-Version 0 migration/reconciliation:** when per-user server preference store first available: server empty → migrate local atomically, keep local cache, remove device-local note; server has prefs + local uncustomized → adopt server; both customized/differ → one-time calm choice **Use settings from this device** / **Use account settings** with short difference summary; failure/offline → keep local prefs, keep device-local note, quiet explanation + **Try again**; idempotent/per-user; extension removal → keep last-synced local copy per user, revert note, local edits stay local; extension active again → reconcile same rules; sign-out keeps per-user local data/prefs isolated and hidden; sign-in pulls/reconciles server prefs per these rules; no notifications/badges/counts.
- Server-side writes safe for repeated updates/offline replay.

### Tags (deferred)
Not part of initial design; the backend requires no automatic tagging/storage/Tag views/Tags sheet until research-backed model approved.

### Offline, cache & synchronization
Cache per user: lists/cards, article content/basic metadata, local prefs, queued actions. State changes (reading/progress/read later/star/dismiss/prefs) optimistic + queued offline; replay idempotent; latest intent wins for quick toggles; no duplicates. Failure rolls back affected UI/reports; backend remains source of truth for synced state. Local backend storage is source of truth. Per-user caches/queues are isolated and follow the sign-out/removal rules in [Auth](auth.md#saved-accounts-and-account-actions).

### Capability discovery & graceful degradation
Backend exposes server-side prefs availability, Post-Version 0 full feed options/advanced add/feed-derived filtering, future capabilities (rules/subscription levels); connection and sign-in options follow the [Auth](auth.md) doc. Unavailable capability: hide dependent affordance or explain plainly; core Version 0 reading/dismiss/read-later/star/show-read/First X/source-view/gesture-hint stay usable (onboarding returns Post-Version 0). No capability check reintroduces counts/backend-specific UI. Privacy: never send feeds/reading state/progress/preferences to third-party tracking/analytics/profiling; all state stays in chosen backend/app cache.

### Refresh & change propagation
Refresh only when reader explicitly triggers (Refresh control/pull/`r`/contextual Refresh on Feed/Source view); no auto fetch on launch/resume/reconnect/background when a saved snapshot exists; an initial Feed load with no local snapshot fetches once automatically to create it (failure shows error + Try again); no notifications/freshness cue; transient refresh status allowed. After refresh backend returns updated data without reload; UI preserves scroll/calm updates ("New articles" pill, no counts). User state changes may reconcile quietly; sync never fetches/inserts articles; progress sync never creates notifications/rankings/recommendations. Backend operations return partial success where meaningful (Post-Version 0 import/feed add/filter preview), structured errors for plain-language UI.

## GReader specifics (first Version 0 backend)
- **Connection & auth:** handled through the [Auth](auth.md) doc. Version 0 exposes the FreshRSS over GReader service representation (`freshrss-greader`, displayed `FreshRSS (GReader)`) mapped by app/core to the GReader backend and FreshRSS behavior profile; the provider receives the resolved profile/target, not the reader-facing service id. Reader access uses GReader API-password credentials with profile-supplied GReader fields and representation-tailored FreshRSS help through FreshRSS's standard GReader API. Other GReader-compatible representations are added only after testing their profile behavior (GReader-compatible servers differ in base path, auth/token rules, endpoint subsets, IDs, timestamp units, and stream quirks). The selected representation is non-secret saved-account metadata and appears with the server on saved-account cards and Account. No redirect, SSO, or `none` option is exposed through GReader in Version 0; FreshRSS-specific Form credentials, HTTP redirect, and direct OIDC/SSO are provided by the extension representation (see [Auth — GReader](auth.md#greader-version-0) and [FreshRSS extension](auth.md#freshrss-extension-version-0)).
- **Data location:** sources, articles, read/starred state, and content stay on the reader server; reading progress, read later, dismissed state, reading signals, preferences, cache, and offline queue stay locally per user and remain exportable (explicit export is required even while its UI is not yet built). Connection selection states where the selected service keeps data.
- **Core data & app-only state mapping:** feeds/articles/reading state (mapped where supported), progress, read later, starred, source settings (labels/tags deferred) sit behind the adapter; app-only state mapping (dismissed, read later, progress, three-state reading representation in GReader) is implementation detail behind the Backend adapter and the approved behavior is guaranteed. Word count/read-time derived from content only; never invent when unavailable.
- **FreshRSS extension backend:** The service requires both the ClientAuth extension and the CalmColumn FreshRSS extension. The CalmColumn extension exposes a pre-release v1 read-only CalmColumn HTTP backend subset for service/capabilities discovery, paginated subscriptions, view-filtered sparse article summaries, bounded delta sync, conditional reads, and explicit refresh or a first-load initial snapshot (the extension completes refresh synchronously with `200`; the wire contract also defines asynchronous `202` job status for other servers), consumed by `calmcolumn-freshrss-adapter`; article content, reader state writes, server-side preferences, export, and migration from GReader/plain FreshRSS remain deferred, so preferences stay local per user on device and Account shows quiet *"Preferences are saved on this device."* The service representation (`freshrss-extension`, displayed `FreshRSS (extension)`) uses the generic FreshRSS ClientAuth bridge extension for native FreshRSS browser-redirect auth and direct OIDC/redirect sessions through the [Auth](auth.md) doc. The Connect help keeps the all-server data-location copy for the completed backend while this Version 0 storage exception is documented internally. When the remaining CalmColumn extension operations ship, server-side preferences are account-level/synced with no noisy badge/device-local note and follow the preference migration path above. Any server-side endpoint an extension adds for CalmColumn follows the pre-release v1 HTTP wire contract, the [Auth](auth.md) doc, and keeps FreshRSS auth details inside the FreshRSS auth provider.
- **No GReader/FreshRSS leakage:** no screen assumes GReader/FreshRSS-specific labels/categories/unread counters/IDs; semantics stay in adapter.

## Fully local backend (Version 0)
All data/users/prefs/state stay on device; network is used only for the first Feed snapshot fetch or explicit local feed refresh, while saved snapshots restore offline. Version 0 exposes it as service representation `local` (`On this device`) with multiple local users from the start, isolated per user, selected by username through the [Auth](auth.md) doc (provisional: no password). The current read path covers sources and Feed article summaries fetched from source feed URLs through the shared self-hosted feed core, plus the initial snapshot ensure and explicit local refresh; remaining reader data and state operations are not built yet. The local adapter is backend-authoritative for sources, articles, reader state, and preferences; data is per-user and isolated, with no cross-device preference sync. Version 0 reads sources already present on the backend (debug builds seed a bundled source fixture); Add source remains Post-Version 0.

## Future backend notes

### Fully self-hosted backend
Own server; per-user accounts from start; prefs/state server-side per user. Same approved behavior and [Auth](auth.md) doc; UX identical to GReader with server prefs. Server selection like GReader; no GReader/FreshRSS API assumptions in app.

## Implications for the current UX docs
- "Across sessions/devices" = per-user durable; cross-device sync applies when backend supports server-side prefs/state for that item (FreshRSS extension backend once server-side preferences are implemented, or future self-hosted). Without server prefs, local per user on device.
- Feed controls, First X, Include in Feed, Show read, Later, reading progress, Source view, gesture hint operate backend-agnostically; Post-Version 0 Add feed/onboarding/feed-derived filtering follow the same approved backend behavior.
- Accounts foundational: every future backend has users from start; flows per signed-in user.
- Authentication and connection are documented in the [Auth](auth.md) doc; new technical direction is added only when accepted.
