# Backend seam

> **Status:** One approved technical seam: boundary, ownership, capabilities, and backend variants. No APIs, protocols, data formats, or stack choices; those remain implementation and architecture decisions as Version 0 proceeds.

## Purpose

Every screen/flow/feature talks to the app's backend seam, never a specific backend implementation. The seam answers: *What can the app ask the backend to do or know, per user, without knowing the backend?* UX defines required capabilities; backend features never drive UX.

## Backend variants

| Backend | Status | Description | Users | Server-side preferences |
| --- | --- | --- | --- | --- |
| **FreshRSS** | First/current | Provides feeds/articles/read/starred state; app-only states (progress, read later, dismissed) mapped behind adapter. Labels/tags unexposed. Connects via FreshRSS adapter. | FreshRSS users from start; all FreshRSS access-control modes + API password | **Version 0:** local per user on device (no extension). **Post-Version 0:** optional FreshRSS extension for server-side sync |
| **Fully local** | Future | On-device; no server required; feeds/articles/user state local. | Users from start; isolated per user on device | Local per user (no cross-device sync) |
| **Fully self-hosted** | Future | Standalone self-hosted service behind same seam. | Per-user accounts/state from start | Server-side per user |

**Every backend has users from the start**, exactly like FreshRSS; never assume single user/device/shared state.

### What changes per backend
Persistence location/method; preference/app-state sync; available capabilities; backend connection (backend type + server address) and authentication method (redirect, credentials, or none; local/self-hosted user switching UX designed when in scope).

### What never changes per backend
All UX flows/screens/copy/count-free rules/state semantics/seam contract; users first-class and records/operations scoped per user; no backend-specific identifiers/concepts/logic in UI (backends return opaque handles).

## Ownership at the seam

### Backend owns
- **Users/identity:** accounts, sessions, per-user isolation, user-facing preferences/app state.
- **Durable reader data:** sources/subscriptions, articles, source settings, reading state (unread/in progress/read), progress/position, read later, starred, dismissed. Tags deferred.
- **Durable preferences where supported:** Version 0 gesture-hint dismissed state; Post-Version 0 onboarding state; Show read per page; First X (global + per-source overrides); Include in Feed; reading typography/layout/accessibility presets; progress visibility; immersive mode; future swipe mapping. Reading state/progress/read later are article state, not presentation prefs.
- **Capability metadata:** supported features (authentication method and credential labels/help, server-side pref sync, Post-Version 0 full feed options/feed-derived filtering, future rules/subscription levels; OPML deferred; tags deferred).

### App owns
Presentation/navigation/gestures/animation/copy/accessibility; backend connection selection and local stored connection/session state; per-user on-device cache/offline queue; optimistic updates/rollback; local per-user preference persistence when server-side unavailable.

### Never at the seam
Unread counts as required/displayed value (contract must not force UI to fetch/show them; hidden-item aggregates not exposed to copy); backend-specific auth reaching other backends; screens assuming SSO, one credential type, or other FreshRSS specifics.

## Seam capabilities

### Backend connection & authentication
Backend type and server address selected on first use; backend reports its sign-in method: **redirect** (SSO/OIDC/reverse proxy), **credentials** (username/password/API password with backend-supplied labels and plain-language help), or **none** (no sign-in step). Session expiry reuses the same method; sign-out ends the backend session where supported; multiple users or servers over time on one device stay isolated.

### Identity, users & session
Signed-in user + session flow; profile identity/avatar; detect expiry/re-auth preserving UI context via the backend's auth method; sign out/clear per-user local caches/queues and connection state; multiple users over time on one device fully isolated.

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
- Capability flag: server-side sync vs device-local (FreshRSS extension Post-Version 0 vs local Version 0; local backend local; self-hosted server).
- **Reset presentation settings:** resets Include in Feed + First X/overrides only; never reading state, progress, read later, star, dismissed, gesture hint, Post-Version 0 onboarding.
- **Post-Version 0 migration/reconciliation:** when per-user server preference store first available: server empty → migrate local atomically, keep local cache, remove device-local note; server has prefs + local uncustomized → adopt server; both customized/differ → one-time calm choice **Use settings from this device** / **Use account settings** with short difference summary; failure/offline → keep local prefs, keep device-local note, quiet explanation + **Try again**; idempotent/per-user; extension removal → keep last-synced local copy per user, revert note, local edits stay local; extension active again → reconcile same rules; sign-out clears per-user local cache/prefs, sign-in pulls server prefs; no notifications/badges/counts.
- Server-side writes safe for repeated updates/offline replay.

### Tags (deferred)
Not part of initial design; seam requires no automatic tagging/storage/Tag views/Tags sheet until research-backed model approved.

### Offline, cache & synchronization
Cache per user: lists/cards, article content/basic metadata, local prefs, queued actions. State changes (reading/progress/read later/star/dismiss/prefs) optimistic + queued offline; replay idempotent; latest intent wins for quick toggles; no duplicates. Failure rolls back affected UI/reports; backend remains source of truth for synced state. Local backend storage is source of truth. Per-user caches/queues isolated/cleared on sign-out.

### Capability discovery & graceful degradation
Expose backend connection/auth method (redirect, credentials with labels/help, none), server-side prefs availability, Post-Version 0 full feed options/advanced add/feed-derived filtering, future capabilities (rules/subscription levels). Unavailable capability: hide dependent affordance or explain plainly; core Version 0 reading/dismiss/read-later/star/show-read/First X/source-view/gesture-hint stay usable (onboarding returns Post-Version 0). No capability check reintroduces counts/backend-specific UI. Privacy: never send feeds/reading state/progress/preferences to third-party tracking/analytics/profiling; all state stays in chosen backend/app cache.

### Refresh & change propagation
Refresh only when reader explicitly triggers (Refresh control/pull/`r`/contextual Refresh on Feed/Source view); no auto fetch on launch/resume/reconnect/background; no notifications/freshness cue; transient refresh status allowed. After refresh backend returns updated data without reload; UI preserves scroll/calm updates ("New articles" pill, no counts). User state changes may reconcile quietly; sync never fetches/inserts articles; progress sync never creates notifications/rankings/recommendations. Backend operations return partial success where meaningful (Post-Version 0 import/feed add/filter preview), structured errors for plain-language UI.

## FreshRSS specifics (first backend)
- **Connection & auth:** connect to the FreshRSS server address and support every FreshRSS access-control mode — Form authentication (credentials; FreshRSS API access uses the API password from Profile, with backend-supplied help copy), HTTP Authentication including reverse-proxy SSO/OIDC (redirect or credentials as configured), and No Authentication (none) — behind the same seam contract. Session expiry/sign-out via F-01/F-02/F-13; sign-out ends the FreshRSS session where supported.
- **Core data:** feeds/articles/reading state (mapped where supported), progress, read later, starred, source settings (labels/tags deferred) behind adapter. Word count/read-time derived from content only; never invent when unavailable. App-only state mapping is implementation detail behind seam; seam guarantees specified behavior.
- **Optional extension:** Version 0 works without it; preferences local per user on device; Account shows quiet *"Preferences are saved on this device."* Post-Version 0 adds optional extension for server-side per-user prefs; when active preferences account-level/sync with no noisy badge/device-local note. Migration/conflict/fallback/removal follow path above.
- **App-only state mapping:** dismissed, read later, progress, three-state reading representation in FreshRSS is implementation detail behind adapter; seam guarantees behavior.
- **No FreshRSS leakage:** no screen assumes FreshRSS-specific labels/categories/unread counters/IDs; semantics stay in adapter.

## Future backend notes

### Fully local backend
All data/users/prefs/state on device; network not required. Users from day one with isolation; local user switching/sign-in UX designed with that backend (not FreshRSS-first UI beyond seam readiness), using the same backend connection/auth contract (e.g. none or local credentials). No cross-device pref sync; works offline by default.

### Fully self-hosted backend
Own server; per-user accounts from start; prefs/state server-side per user. Same seam contract; UX identical to FreshRSS with server prefs. Server selection like FreshRSS; auth method may be redirect, credentials, or none; no FreshRSS API assumptions in app.

## Implications for the current UX docs
- "Across sessions/devices" = per-user durable; cross-device sync applies when backend supports server-side prefs/state for that item (FreshRSS optional extension or future self-hosted). Without server prefs, local per user on device.
- Feed controls, First X, Include in Feed, Show read, Later, reading progress, Source view, gesture hint operate on seam backend-agnostically; Post-Version 0 Add feed/onboarding/feed-derived filtering use same seam.
- Accounts foundational: every future backend has users from start; flows per signed-in user.
- No other technical seams documented yet; new seams are added only when accepted.

## Open questions for the backend seam
Open questions tracked in [decisions](../../../decisions.md):
- **OQ-34:** user-switching/sign-in UX for future fully local/self-hosted backends designed when those backends are in scope; users from start; the backend connection/auth contract applies to all backends.
