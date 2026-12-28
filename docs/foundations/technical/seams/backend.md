# Backend seam

> **Status:** This is the one approved technical seam to document during the design phase. It defines the boundary, ownership, capabilities, and backend variants. It does **not** choose APIs, protocols, data formats, libraries, or a stack. All those remain for the implementation/architecture phase.

## Purpose

The app **encapsulates and abstracts away the backend**. Every screen, flow, and feature in Calmfeed talks to the app's backend seam, never directly to a specific backend implementation. This keeps the UX consistent while allowing multiple backend implementations over time.

The seam answers one question for every feature:

> *What can the app ask the backend to do or know, per user, without knowing what kind of backend is behind it?*

Backend features do not drive the app's UX design; the app's UX requirements define the capabilities the seam must expose.

---

## Backend variants

The app must work with all of these backends through the same seam:

| Backend | Status | Description | Users | Server-side user preferences |
| --- | --- | --- | --- | --- |
| **FreshRSS** | First / current | FreshRSS provides feeds, articles, read/starred state etc.; app-only states such as reading progress, read later, and dismissed are mapped behind the adapter. Tags/labels are not surfaced in the initial design (OQ-44). The app connects through the FreshRSS adapter. | Users come from FreshRSS + SSO identity provider from the start. | **Epoch 0:** preferences stored locally per user on device (no extension required). **Epoch 1:** optional FreshRSS extension for server-side preference sync. |
| **Fully local backend** | Future | Runs entirely on the device; no server required. Feeds/articles/user state live locally. | Users exist from the start; each user has isolated state on the device. | Local per user on the device (no cross-device sync). |
| **Fully self-hosted backend** | Future | A standalone self-hosted service behind the same seam. | Users exist from the start; per-user accounts and state. | Server-side per user. |

**Foundational rule: every backend has users from the very start, just like FreshRSS.** The app must never assume a single global user, a single device, or shared state between users.

### What changes per backend

- Where and how data is persisted.
- Whether preferences and app-only state sync across devices.
- Which capabilities are available (see capability discovery).
- The authentication method (FreshRSS uses SSO; local/self-hosted user sign-in UX will be designed when those backends are in scope).

### What never changes per backend

- All user-facing UX flows, screens, copy, counts-free rules, state semantics, and the seam contract below.
- Users are always first-class; every record and operation is scoped to a user.
- The app never stores backend-specific identifiers, concepts, or logic in the UI layer; backends return opaque handles the app treats as identifiers.

---

## Ownership at the seam

### Backend owns

- **Users and identity** — accounts, sessions, per-user isolation, user-facing preferences and app state.
- **Durable reader data** — source feeds/subscriptions, articles, source settings, reading state (unread / in progress / read), reading progress/position, read-later (deferred) state, starred, and dismissed state. Tags are deferred (OQ-44).
- **Durable preferences where supported** — gesture-hint dismissed state (Epoch 0), Epoch 1 onboarding state, default Show read choices, First X per feed (global + per-source overrides), Include in Feed choices, reading typography/layout/accessibility presets, progress visibility, immersive mode, future swipe mappings, etc. Reading state, reading progress, and read-later are durable article state, not presentation preferences.
- **Capability metadata** — what this backend supports (SSO, server-side preference sync, full feed options, etc.; OPML import is deferred under OQ-23 and tags under OQ-44).

### App owns

- Presentation, navigation, gestures, animation, copy, accessibility.
- The per-user on-device cache and offline queue.
- Optimistic updates and rollback behavior.
- Local per-user persistence of preferences when server-side preferences are unavailable.

### Never at the seam

- Unread counts as a required or displayed value. The app never displays unread counts; the backend contract must not force the UI to fetch or show them.
- Backend-specific auth assumptions leaking into other backends.
- Direct coupling from a screen to FreshRSS (or any backend) specifics.

---

## Seam capabilities

These are the capability groups the UX requires. Names here are conceptual, not API definitions.

### Identity, users & session

- Determine the signed-in user or start sign-in/session flow.
- Read/update the current user's profile identity (display name/avatar as available).
- Detect session expiry and re-authenticate while preserving UI context.
- Sign out and clear per-user local caches/queues from the device.
- Support multiple users over time on one device with complete isolation.
- Backend capability: authentication method (FreshRSS: SSO; local/self-hosted: defined with those backends).
- All operations are scoped to the current user; no cross-user data access or leakage.

### First-run state & user state

- Whether the user has any source feeds (used for Epoch 0's **"No sources yet"** empty state and future onboarding).
- Gesture-hint shown/dismissed state (account-level preference; Epoch 0).
- Onboarding state: `not_started`, `completed`, `skipped` (account-level; **deferred to Epoch 1** with Add feed, OQ-09 resolved).
- Signals used for empty states ("your feed is ready", no sources, waiting for first articles).

### Sources & feeds

- List user's source feeds with metadata needed by cards, Source controls, Source view, and Feed controls (name, favicon/site info, current settings summary). Sources exist on the backend before Epoch 0 reads them; Epoch 0 has no Add feed flow (OQ-09 resolved).
- **Epoch 1 — Add a source:** address discovery → candidate list → preview metadata/sample articles → add with advanced options; duplicate detection; full option coverage for advanced add. No category picker in the quick path.
- **Epoch 1 — Edit source options** and return full feed settings for the advanced flow; feed-derived filtering options come from the feed's own item data (CUR-12).
- Include-in-Feed flag per source; source-level overrides for First X; source-level settings as needed by the app.
- Fetch/mute/refresh status needed for future controls and UX states; article freshness/refresh operation.

### Articles, lists & state

- Fetch card/list content for:
  - **Feed** (with Include in Feed, Show read, Read later exclusion, First X per feed applied per product rules),
  - **Later** (two sections: Read later = deferred non-dismissed; In progress = in-progress non-dismissed and not deferred),
  - **Favourites** (starred, non-dismissed),
  - **Dismissed** (dismissed only, newest dismissed first),
  - **Source view** (non-dismissed from one source; no First X cap),
  - **Reader** (article content, metadata including word count/read-time inputs when content is available, saved reading position, outline headings, footnote targets, original link).
- Apply user state changes idempotently: mark read/unread, update reading progress, read later/un-defer, star/unstar, dismiss/restore. Reading state transitions are unread → in progress → read as specified in requirements.
- Store reading signals separately from the current detection heuristic (per article, per user): last opened/read time, progress position/tracker and update time, current reading state, completion/manual-override source. This lets start/finish detection be recalibrated (OQ-42) without losing reading state; data is for resume/ordering/detection only, never engagement analytics, recommendations, notifications, or behavioural profiling.
- Stable article identity across refreshes and updates; dismissal remains effective if a publisher updates or re-publishes the same article URL as the same item. Restoring/dismissing must not alter reading state, progress, read-later, or star state.
- Pagination/cursors, refresh/load-more behavior; newest-first ordering.
- **No unread counts are required for display.** Aggregates for hidden-item counts are not exposed to UI copy.

### User preferences & content controls

All preferences are per user. The seam exposes read/write with validation and reset semantics; the backend decides where they are stored:

- Gesture-hint dismissed state (Epoch 0) and Epoch 1 onboarding completion/skip state (First X is set in Feed controls).
- Show read per page: Feed, Later, Favourites, Dismissed, Source view.
- Reading preferences: reading preset, text size, line spacing, page width, reading typeface (including accessibility option), show progress indicator, immersive mode. These sync when server-side preferences are available; otherwise local per user.
- **First X per feed**: global default (All / preset / custom) + per-source overrides (`use default`, All, or number).
- **Include in Feed** per source.
- Future: custom swipe action mapping, other display preferences.
- **Capability flag:** whether preferences are stored server-side (sync across devices) or device-local per user.
  - FreshRSS **with optional extension**: server-side per user → sync across devices.
  - FreshRSS without extension (Epoch 0): local per user per device → no cross-device preference sync; app remains fully functional. Optional extension for server-side sync is Epoch 1 work.
  - Local backend: local per user on device.
  - Self-hosted backend: server-side per user.
- **Reset presentation settings**: resets Include in Feed and First X/overrides only; never reading state, progress, read later, star, dismissed, gesture-hint state, or Epoch 1 onboarding state.
- **Migration & reconciliation (Epoch 1 extension):** when a per-user server-side preference store first becomes available, migrate local preferences atomically if server has none; adopt server preferences if local is uncustomized; if both are customized and differ, present a one-time choice (device vs account) with a short summary; on failure keep local preferences, retain the device-local note, and offer Try again. Migration is idempotent/per-user; when the extension is removed keep the last-synced local copy and fall back to the device-local note; no notifications/badges/counts.
- Server-side preference writes should be safe for repeated updates/offline replay.

### Tags (deferred)

Tags are not part of the initial design (OQ-08 resolved; OQ-44). The initial seam does not require automatic tagging, tag storage, Tag views, or a Tags sheet. Any future tag/auto-tag capability will be designed only after a research-backed presentation and editing direction exists.

### Offline, cache & synchronization

- The app caches per user on device: lists/cards, article content/basic metadata, preferences where local, queued actions.
- State-changing actions (reading state, progress updates, read later/un-defer, star, dismiss/restore, preference updates) work optimistically and are queued when offline.
- Replaying queued actions must be idempotent; latest user intent wins for quick toggles; repeated taps never duplicate state changes.
- On failure, the app rolls back the affected UI state and reports it; the backend always remains the source of truth for synced state.
- Local backend: device storage is the source of truth; cross-device sync is not implied.
- Per-user caches/queues are isolated and cleared on sign-out.

### Capability discovery & graceful degradation

- The backend exposes what it supports so the app can adapt:
  - auth method / session behavior,
  - server-side user preferences available (or device-local fallback),
  - Epoch 1 full feed options/advanced add support and feed-derived filtering options,
  - future capabilities (rules, subscription levels).
- When a capability is unavailable, the app hides the dependent affordance or explains it in plain language; core reading/dismiss/read-later/star/show-read/first-X/source-view/gesture-hint remain usable in Epoch 0 (onboarding capability returns with Epoch 1).
- No capability check should reintroduce unread counts or backend-specific UI.
- Privacy: the app must not send feeds, reading state, progress, or preferences to third-party tracking, analytics, or profiling services. All state stays within the chosen backend and the app's own per-user cache.

### Refresh & change propagation

- The app refreshes lists/articles only when the reader explicitly refreshes (Refresh control, pull-to-refresh, keyboard shortcut, or a contextual Refresh action shown on Feed or Source view); there is no automatic content fetch on launch, resume, reconnect, or in the background. There is no notification capability and no freshness cue; transient refresh-result status is allowed.
- After an explicit refresh, the backend returns updated data without requiring a page reload; the UI preserves scroll and calm update behavior ("New articles" pill, no counts).
- User state changes (reading state, progress, read later, star, dismiss, preferences) may reconcile quietly per the seam; syncing state never fetches or inserts new articles. Syncing progress must not create notifications, rankings, or recommendations.
- Backend operations can return partial success where meaningful (e.g., Epoch 1 import/feed add and feed-derived filter previews); errors are structured enough for plain-language UI.

---

## FreshRSS specifics (first backend)

- **Users & auth:** FreshRSS users + organisation SSO identity provider. Session expiry and sign-out follow existing app flows (F-01/F-02/F-13).
- **Core data:** feeds, articles, reading state (mapped where backend supports it), reading progress, read later, starred, and source settings (labels/tags are deferred under OQ-44) come from or are represented behind the FreshRSS adapter. Word count/read-time metadata is derived from article content; no words are invented when content is unavailable. App-only state mapping is an implementation detail decided later; the seam guarantees the specified behavior.
- **Optional extension:** Epoch 0 works without it and stores preferences locally per user on the device; Account/Settings shows the quiet *"Preferences are saved on this device."* note. Epoch 1 adds the optional FreshRSS extension to store preferences server-side per user; when active, preferences behave as account-level and sync across devices with no noisy badge and no local-device note. Local→server migration, conflict choice, failure fallback, and extension-removal behavior follow the migration path in OQ-33.
- **App-only state mapping:** how app-specific durable state (for example, dismissed state, read-later, reading progress, and three-state reading) is represented in FreshRSS is an implementation detail decided later, behind the adapter. The seam guarantees the behavior in [Seam capabilities](#seam-capabilities); FreshRSS must satisfy it for the features in scope.
- **FreshRSS implementation details do not leak:** no screen may assume FreshRSS-specific labels, categories, unread counters, or IDs; all semantics stay in the adapter.

---

## Future backend notes

### Fully local backend

- All data, users, preferences, and state stay on the device; no network required.
- Users exist from day one with per-user isolation; the local user-switching/sign-in UX will be designed with that backend (not part of the FreshRSS-first UI beyond seam readiness).
- No cross-device preference sync; app works offline by default.

### Fully self-hosted backend

- Own server, per-user accounts from the start; preferences and all state server-side per user.
- Implements the same seam contract; app UX should behave identically to FreshRSS with server-side preferences.
- Auth method and server management are decided later; do not assume FreshRSS-specific APIs in the app.

---

## Implications for the current UX docs

- Docs that say state or preferences persist "across sessions and devices" mean: per-user and durable; cross-device sync applies when the backend supports server-side preferences/state for that item (FreshRSS with optional extension, or future self-hosted backend). Without server-side preferences, preferences remain local per user on the device (OQ-33).
- Feed controls, First X per feed, Include in Feed, Show read, Later, reading progress, Source view, and the gesture hint all operate on this seam and stay backend-agnostic; Epoch 1 Add feed, onboarding, and feed-derived filtering use the same seam.
- User accounts are foundational: every future backend has users from the start, so app flows always work per signed-in user.
- No other technical seams are documented yet; the user will define them after design approval.

---

## Open questions for the backend seam

Tracked in [Decisions and open questions](../../../decisions.md):

- **OQ-33** — When FreshRSS is used without the optional preference-storage extension, how should the app communicate that preferences (and possibly app-only state) are kept on this device only? (Current proposal: keep working silently; in Account/Settings show a subtle "Preferences are saved on this device" line.)
- **OQ-34** — Sign-in/user-switching UX for the future fully local and fully self-hosted backends will be designed when those backends are in scope; all retain users from the start.
