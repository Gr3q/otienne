# Backend

> **Status:** Approved: ownership, capabilities, and backend variants. Backend connection, authentication, and session lifecycle are handled by the [Auth](auth.md) doc. No APIs, protocols, data formats, or stack choices; those remain implementation and architecture decisions as Version 0 proceeds.

Evidence: [technical research](../research/README.md), [backend contract architecture](../research/backend-contract-architecture.md), [GReader and FreshRSS](../research/greader-and-freshrss.md), [GReader-compatible services](../research/greader-compatible-services.md), [Reader API survey](../research/reader-api-survey.md), [feed standards and identity](../research/feed-standards-and-identity.md), [local storage architecture](../research/local-storage-architecture.md), [HTTP wire contract](../research/http-wire-contract.md), and [backend, auth, and protocol research](../research/backend-and-auth.md). These are external findings and proposals, not approved design direction; implementation decisions and known limits live in implementation READMEs.

## Purpose

Every screen/flow/feature that reads or changes reader data uses the app's approved backend behavior, never a specific backend implementation, using the signed-in per-user session established through the [Auth](auth.md) doc. That behavior answers: *What can the app ask the backend to do or know, per user, without knowing the backend?* UX defines required capabilities; backend features never drive UX.

## Backend variants

| Backend | Status | Description | Users | Preferences |
| --- | --- | --- | --- | --- |
| **GReader** | First/current | Generic GReader API backend; Version 0 exposes the FreshRSS over GReader representation (`FreshRSS (GReader)`) through FreshRSS's standard GReader API; other GReader-compatible representations added after testing. Provides feeds/articles/read/starred state; app-only states (progress, read later, dismissed) mapped behind adapter. Labels/tags unexposed. Connects via GReader adapter. | Reader accounts from start; Version 0 FreshRSS (GReader) API-password credentials through the [Auth](auth.md) doc; no web SSO | Client-local per user |
| **FreshRSS extension** | Version 0 (auth; adapter pending) | FreshRSS-specific extension-only backend; Version 0 provides native FreshRSS Form/HTTP redirect auth, direct OIDC/SSO redirect, and extension-backed sessions through the `freshrss-extension` representation (`FreshRSS (extension)`) using the generic ClientAuth bridge extension; the separate CalmColumn FreshRSS extension implementing the full CalmColumn HTTP backend (reader data and server-side state), Backend adapter, and migration from GReader/plain FreshRSS remain deferred; the service requires both extensions, though the CalmColumn extension is currently an installable metadata stub with its reader API not implemented yet. | FreshRSS users; native Form/HTTP redirect/none and direct OIDC auth through the [Auth](auth.md) doc | Client-local per user (Version 0); cross-device sync deferred target |
| **Fully local** | Version 0 | On-device backend exposed as `On this device`; no server required; feeds/articles/user state local; Version 0 has no Add source flow; reads sources already present on the backend. | Local users from start; username sign-in (provisional, no password); isolated per user on device | Client-local per user |
| **Fully self-hosted** | Future | Standalone self-hosted service behind the same backend behavior. | Per-user accounts/state from start | Client-local per user (Version 0); cross-device sync deferred target |

**Every backend has users from the start**, exactly like GReader/FreshRSS servers; never assume single user/device/shared state.

### What changes per backend
Persistence location/method and available capabilities. In Version 0 reader-app preferences stay client-local per user across backends; cross-device preference sync for the CalmColumn backend is a deferred target. Backend connection and sign-in options follow the [Auth](auth.md) doc.

### What never changes per backend
All UX flows/screens/copy/count-free rules/state semantics and behavior; users first-class and records/operations scoped per user; no backend-specific identifiers/concepts/logic in UI (backends return opaque handles).

## Ownership

### Backend owns
- **Users/identity:** accounts and per-user isolation; validates sessions established through the [Auth](auth.md) doc.
- **Durable reader data:** sources/subscriptions, articles, source settings, reading state (unread/in progress/read), progress/position, read later, starred, dismissed. Tags deferred. Reading state/progress/read later are article state, not presentation preferences.
- **Capability metadata:** supported reader-data features (Post-Version 0 full feed options/feed-derived filtering, future rules/subscription levels; OPML deferred; tags deferred).

### App owns
Presentation/navigation/gestures/animation/copy/accessibility; per-user preferences and view controls (gesture-hint, onboarding state, Show read, First X, Include in Feed, reading settings, future swipe mapping) stored locally per user in Version 0 (cross-device preference sync deferred target); per-user on-device cache/offline queue; optimistic updates/rollback. Backend connection selection and session state are handled through the [Auth](auth.md) doc.

### Never part of the backend
Reader-app view preferences or account UI state in the current backend contract (cross-device preference sync is a deferred target requiring a separate approved API); unread counts as required/displayed value (the design must not force UI to fetch/show them; hidden-item aggregates not exposed to copy); screens assuming SSO, one credential type, or other FreshRSS specifics; backend-specific auth details (handled by the [Auth](auth.md) doc).

## Backend capabilities

All operations are scoped to the signed-in user established through the [Auth](auth.md) doc.

### First-run state & user state
Whether user has any sources (Version 0 "No sources yet"; future Post-Version 0 onboarding) and empty-state signals ("your feed is ready", no sources, waiting for first articles). Gesture-hint and onboarding state are client-local preferences.

### Sources & feeds
List source feeds with metadata needed by cards/Source controls/Source view/Feed controls (name, favicon/site, settings summary). Version 0 reads sources present on backend; **no Add feed flow Version 0**. Post-Version 0: add source (address discovery → candidates → preview metadata/sample articles → add with advanced options; duplicate detection; full option coverage; no category picker quick path); edit options/feed management; feed-derived filtering options from feed item data (CUR-12). Source-level settings; fetch/mute/refresh status; article freshness/refresh operation. Include in Feed and per-source First X are client view controls applied to source/article queries.

### Articles, lists & state
Backend reader queries support filters, sorting, and per-source caps; the app applies its view controls (Include in Feed, Show read, First X per source) when composing these lists:
- **Feed:** Include in Feed, Show read, Read later exclusion, First X per source rules.
- **Later:** Read later = deferred non-dismissed; In progress = in-progress non-dismissed not deferred.
- **Favourites:** starred non-dismissed.
- **Dismissed:** dismissed only, newest dismissed first.
- **Source view:** non-dismissed from one source, no First X cap.
- **Reader:** content, metadata incl. word count/read-time inputs when available, saved position, outline headings, footnote targets, original link.

Apply mark read/unread, update progress, read later/un-defer, star/unstar, dismiss/restore idempotently. Reading transitions unread → in progress → read.

**Reading signals stored separately from detection heuristic (per article/user):** last opened/read time, first opened timestamp, progress position/tracker + update time, current reading state, completion/manual-override source. Used only for resume, ordering (In progress most recently read first), detection; never engagement analytics/recommendations/notifications/profiling; enables OQ-42 recalibration.

Stable article identity across refreshes/updates; dismissal survives publisher edit/re-publication of same item; restore/dismiss never changes reading/progress/read later/star. Pagination/cursors/load-more with explicit sorting (published newest-first by default). No unread counts required/displayed.

### Reader-app preferences & content controls
Reader-app preferences are per user and owned by the app on device, not backend reader data:
- Version 0 gesture-hint dismissed state; Post-Version 0 onboarding completion/skip; First X settings in Feed controls.
- Show read per page: Feed, Later, Favourites, Dismissed, Source view.
- Reading preferences: preset, text size, line spacing, page width, reading typeface (incl. accessibility), show progress, immersive mode.
- First X per feed: global default (All/preset/custom) + per-source override (use default/All/number).
- Include in Feed per source.
- Future: swipe mapping/display prefs.
- **Reset presentation settings (app action):** resets Include in Feed + First X/overrides only; never reading state, progress, read later, star, dismissed, gesture hint, Post-Version 0 onboarding.

Reader-data queries expose generic filters, sorting, and per-source caps so the app can apply view controls without storing them on the backend. No backend preference storage is part of the current backend contract or Version 0. Cross-device preference sync for the CalmColumn backend is a deferred target; introducing it requires a separate approved product/API design (for example a per-user `/preferences/{app-id}` resource where the app owns validation, versioning, and migration of its own JSON payload), and it must not be folded into core reader data. The Connect all-server data-location copy remains the target while Account shows the quiet Version 0 device note.

### Tags (deferred)
Not part of initial design; the backend requires no automatic tagging/storage/Tag views/Tags sheet until research-backed model approved.

### Offline, cache & synchronization
Cache per user: lists/cards, article content/basic metadata, local prefs, queued actions. State changes (reading/progress/read later/star/dismiss) optimistic + queued offline; replay idempotent; latest intent wins for quick toggles; no duplicates. Reader-app preferences persist locally per user in Version 0; cross-device preference sync is deferred. Failure rolls back affected UI/reports; backend remains source of truth for synced state. Local backend storage is source of truth. Per-user caches/queues are isolated and follow the sign-out/removal rules in [Auth](auth.md#saved-accounts-and-account-actions).

### Capability discovery & graceful degradation
Backend exposes reader-data capabilities: Post-Version 0 full feed options/advanced add/feed-derived filtering, future capabilities (rules/subscription levels); connection and sign-in options follow the [Auth](auth.md) doc. Unavailable capability: hide dependent affordance or explain plainly; core Version 0 reading/dismiss/read-later/star/show-read/First X/source-view/gesture-hint stay usable (onboarding returns Post-Version 0). No capability check reintroduces counts/backend-specific UI. Privacy: never send feeds/reading state/progress/preferences to third-party tracking/analytics/profiling; reader data stays in the chosen backend/cache and reader-app preferences stay in app-local storage in Version 0 (cross-device preference sync deferred).

### Refresh & change propagation
Refresh only when reader explicitly triggers (Refresh control/pull/`r`/contextual Refresh on Feed/Source view); no auto fetch on launch/resume/reconnect/background; no notifications/freshness cue; transient refresh status allowed. After refresh backend returns updated data without reload; UI preserves scroll/calm updates ("New articles" pill, no counts). User state changes may reconcile quietly; sync never fetches/inserts articles; progress sync never creates notifications/rankings/recommendations. Backend operations return partial success where meaningful (Post-Version 0 import/feed add/filter preview), structured errors for plain-language UI.

## GReader specifics (first Version 0 backend)
- **Connection & auth:** handled through the [Auth](auth.md) doc. Version 0 exposes the FreshRSS over GReader service representation (`freshrss-greader`, displayed `FreshRSS (GReader)`) mapped by app/core to the GReader backend and FreshRSS behavior profile; the provider receives the resolved profile/target, not the reader-facing service id. Reader access uses GReader API-password credentials with profile-supplied GReader fields and representation-tailored FreshRSS help through FreshRSS's standard GReader API. Other GReader-compatible representations are added only after testing their profile behavior (GReader-compatible servers differ in base path, auth/token rules, endpoint subsets, IDs, timestamp units, and stream quirks). The selected representation is non-secret saved-account metadata and appears with the server on saved-account cards and Account. No redirect, SSO, or `none` option is exposed through GReader in Version 0; FreshRSS-specific Form credentials, HTTP redirect, and direct OIDC/SSO are provided by the extension representation (see [Auth — GReader](auth.md#greader-version-0) and [FreshRSS extension](auth.md#freshrss-extension-version-0)).
- **Data location:** sources, articles, read/starred state, and content stay on the reader server; reading progress, read later, dismissed state, reading signals, preferences, cache, and offline queue stay locally per user and remain exportable (explicit export is required even while its UI is not yet built). Connection selection states where the selected service keeps data.
- **Core data & app-only state mapping:** feeds/articles/reading state (mapped where supported), progress, read later, starred, source settings (labels/tags deferred) sit behind the adapter; app-only state mapping (dismissed, read later, progress, three-state reading representation in GReader) is implementation detail behind the Backend adapter and the approved behavior is guaranteed. Word count/read-time derived from content only; never invent when unavailable.
- **FreshRSS extension backend:** The service requires both the ClientAuth extension and the CalmColumn FreshRSS extension; the CalmColumn extension is currently an installable metadata stub with its reader API not implemented yet, so Version 0 currently supports only sign-in through the ClientAuth extension with no reader data through this representation yet, preferences stay local per user on device, and Account shows quiet *"Preferences are saved on this device."* The service representation (`freshrss-extension`, displayed `FreshRSS (extension)`) uses the generic FreshRSS ClientAuth bridge extension for native FreshRSS browser-redirect auth and direct OIDC/redirect sessions through the [Auth](auth.md) doc; the separate CalmColumn FreshRSS extension reader API (full CalmColumn HTTP backend: reader data and server-side state), Backend adapter, and migration from GReader/plain FreshRSS remain deferred. The Connect help keeps the all-server data-location copy for the completed backend; Account shows the quiet device note as the Version 0 storage exception, and cross-device preference sync remains a separate deferred target requiring approved design. When the CalmColumn extension ships its reader API, Version 0 reader-app preferences remain client-local per user until that design ships. Any server-side endpoint an extension adds for CalmColumn follows the [Auth](auth.md) doc and keeps FreshRSS auth details inside the FreshRSS provider.
- **No GReader/FreshRSS leakage:** no screen assumes GReader/FreshRSS-specific labels/categories/unread counters/IDs; semantics stay in adapter.

## Fully local backend (Version 0)
All data/users/prefs/state stay on device; network not required. Version 0 exposes it as service representation `local` (`On this device`) with multiple local users from the start, isolated per user, selected by username through the [Auth](auth.md) doc (provisional: no password). The local adapter is authoritative for sources, articles, and reader state; reader-app preferences stay client-local per user and isolated, with no cross-device sync, and the backend works offline by default. Version 0 reads sources already present on the backend; Add source remains Post-Version 0.

## Future backend notes

### Fully self-hosted backend
Own server; per-user accounts/state from start. Reader-app preferences are client-local per user in Version 0; cross-device preference sync is a deferred target requiring a separate approved design. Same approved behavior and [Auth](auth.md) doc; server selection like GReader; no GReader/FreshRSS API assumptions in app.

## Implications for the current UX docs
- "Across sessions/devices" = per-user durable; cross-device sync applies to reader state when backend supports server-side state. Reader-app preferences stay client-local per user in Version 0; cross-device preference sync is a deferred target requiring a separate approved design.
- Feed controls, First X, Include in Feed, Show read, Later, reading progress, Source view, gesture hint operate backend-agnostically; Post-Version 0 Add feed/onboarding/feed-derived filtering follow the same approved backend behavior.
- Accounts foundational: every future backend has users from start; flows per signed-in user.
- Authentication and connection are documented in the [Auth](auth.md) doc; new technical direction is added only when accepted.
