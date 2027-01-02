# Requirements & acceptance criteria

IDs referenced by flows/screen specs. Priorities: **P0** = Version 0; **P1** = deferred (Post-Version 0 for now); **P2** = future idea. See the [README roadmap](../README.md#roadmap); Post-Version 0 may move later. Screen/flow IDs: [screen-specs](experience/screen-specs.md), [use-cases](use-cases/README.md); VIS IDs: [design-system](foundations/visual/design-system.md).

---

## Sign-in & session

| ID | Priority | Requirement |
| --- | --- | --- |
| AUTH-01 | P0 | Access connects to the chosen service representation and, when required, a server address; representations map many-to-one to backend kinds and explicit behavior profiles (Version 0: FreshRSS over GReader, `freshrss-greader`, displayed `FreshRSS (GReader)`, mapped to GReader backend kind `greader` + FreshRSS profile; FreshRSS extension, `freshrss-extension`, displayed `FreshRSS (extension)`, mapped to backend kind `freshrss` and requiring both the FreshRSS ClientAuth bridge extension and the CalmColumn FreshRSS extension (pre-release v1 read-only API for paginated sources, view-filtered sparse summaries, bounded delta sync, conditional reads, and refresh; full server-side state/preferences deferred); and fully local `local`, displayed `On this device`, no server address, all data local; further GReader-compatible representations added only after implementing and testing their profiles because servers differ in base paths, auth/token rules, endpoint coverage, IDs, timestamps, and stream quirks). Connect starts unselected with a disabled "Select a service" placeholder; selecting a service shows plain-language data-location help for it (everything local, everything on the server, or some data necessarily local and exportable), and Continue requires a selected service and, when required, a non-empty server address. Backend-directed sign-in is **redirect** (browser handoff), **credentials** (ordered, backend- or representation-defined fields with labels/help; password, API password, token/API key, or app password, optional MFA/OTP), or **none**; multiple options per deployment are supported where offered. GReader Version 0 reader access uses **GReader API-password credentials** regardless of server web access-control mode; FreshRSS representation supplies FreshRSS help (enable API access and use the API password); GReader exposes no redirect or none option. FreshRSS extension auth follows FreshRSS's configured mode through the generic ClientAuth bridge extension: Form authentication and HTTP authentication use a browser redirect through FreshRSS's own login/web-SSO flow; OIDC/SSO (HTTP auth with OIDC configured) uses a direct redirect handoff to the identity provider with the app's registered redirect callback and extension-verified exchange (falling back to FreshRSS web redirect if OIDC configuration is unavailable); no authentication completes with the configured default FreshRSS user. FreshRSS Form credentials are entered on FreshRSS's browser page, not in the app. The extension exposes OAuth-style registered clients, allowed redirect URIs, PKCE, short-lived opaque access tokens with rotating refresh tokens, userinfo, and revocation, enforces FreshRSS access rules, and maps sign-in to enabled FreshRSS users. The FreshRSS (extension) service requires both the ClientAuth extension and the CalmColumn FreshRSS extension; the CalmColumn extension currently implements the pre-release v1 read-only API (paginated sources, view-filtered sparse summaries, bounded delta sync, conditional reads, and refresh) while full server-side state/preferences, article content, and migration remain deferred, and missing extensions produce early plain-language errors naming the extension to install and enable. Pending redirect handoffs resume from the callback deep link after an app restart when protected storage preserved the temporary attempt; stale, expired, or session-only attempts are discarded. Returning from an external sign-in failure—denied/error callback, failed exchange, or a callback after the pending attempt expired or was lost without in-app cancellation—shows plain-language sign-in-not-completed feedback with Try again/Change server, on launch or when the running app receives the callback; explicit in-app cancellation (Cancel, system Back, or leaving the waiting screen) returns quietly and silently ignores later stale callbacks, including after restart; callbacks arriving while a reader is already signed in are ignored. While waiting on a redirect handoff, the reader can reopen the same pending handoff in the browser without starting a new attempt or cancel back to the previous Connect/accounts state (or land on Feed if the exchange already completed); a resumed wait never reopens the browser automatically. Version 0 local sign-in uses one username field (provisional, no password): existing username signs in, new username creates a local user on device; multiple isolated local users are supported from the start, and saved local accounts switch offline by username. FreshRSS CalmColumn extension (full HTTP backend, reader data/preferences) and migration from GReader/plain FreshRSS remain deferred; future self-hosted user-switching UX designed when in scope. No app account creation/user administration/password change for network backends; credential entry is allowed. Local password protection/encryption and richer provisioning remain open (OQ-34). Auth/session behavior follows the approved [Auth](foundations/technical/design/auth.md) doc. |
| AUTH-02 | P0 | First visit with no backend connection: "Connect to your reader" (service selector starts unselected with disabled "Select a service" placeholder; until a service is selected, data-location help and server address stay hidden and Continue is disabled; selecting a service shows its data-location help and, when required, the server address; Continue requires a selected service and a non-empty trimmed server address when required; prefilled contextual returns keep the existing service and address) → backend sign-in method (redirect, credentials form, or no-auth skip) → Feed or originally requested page. Already connected and signed in → Feed directly. |
| AUTH-03 | P0 | Cancelled/denied/invalid credentials/unauthorised: plain explanation + next step (Try again/contact administrator/Change server), never raw error; invalid credentials preserve entered values (password stays masked), never echo password. |
| AUTH-14 | P0 | Android 17+ local network permission: check/request lazily when connecting or submitting a server-backed FreshRSS service (`FreshRSS (GReader)` or `FreshRSS (extension)`); never at launch or for `On this device`; check actual state each time, not a write-once flag; denial still attempts the connection; a network/unreachable failure while permission is missing offers **Allow local network** when Android can prompt again (granting retries) or **Open settings** (app details → Nearby devices) when it cannot, plus Try again/Change server. |
| AUTH-04 | P0 | Genuine session expiry (backend rejects/expires session): sign in again in place using the backend's auth method; preserve current page, open article, scroll, any unsaved form input where possible; silent re-authentication where saved credentials exist precedes prompting (AUTH-12). Network/timeout/inconclusive validation is offline, not expiry (AUTH-07, AUTH-11). |
| AUTH-05 | P0 | Sign out from Account behind confirmation explaining saved credentials/session and active connection are removed while local articles, settings, reader state, and queued changes stay on device isolated and hidden until the same user signs in again; return signed-out with a credential-less saved-account entry and other saved accounts unaffected; backend signs user out where supported (no-auth backends still clear session material). |
| AUTH-08 | P0 | Pending unsynced changes at sign-out: confirmation explicitly lists grouped by change type + affected article/preference names, no unread counts/numeric badges, scrollable if long; explains they stay on device and sync after signing in again; **Keep me signed in** or **Sign out anyway**; no queued change is discarded; no silent loss/forced block. |
| AUTH-06 | P0 | Shared-device signed-out state exposes no cached articles, app state, settings, or active connection; previous user's local data stays isolated and inaccessible until that user signs in again; next person can't see previous content and must sign in. |
| AUTH-07 | P0 | Offline launch with previously valid stored access restores the session locally and shows cached content + offline indicator; launch/online validation that cannot connect, times out, or is inconclusive is treated as offline and keeps cached content + offline indicator. Only genuine online rejection/expiry applies normal session-expired flow AUTH-04. Storage and saved-account edge rules follow [Auth](foundations/technical/design/auth.md#saved-accounts-and-account-actions). |
| AUTH-09 | P0 | Credential sign-in form: visible labels, password show/hide for secret fields, autofill/password-manager support, focus/error accessibility; backend provider supplies credential fields/labels/help and the selected service representation may tailor help; FreshRSS (GReader) shows username + API password; local backend shows a single username field (provisional, no password; existing username signs in, new username creates a local user); no separate sign-up, forgot/reset, or change password in app (network backends point to backend/admin); no-auth backend skips credential form. |
| AUTH-10 | P0 | Saved accounts: a device may keep multiple saved accounts using the same or different service representations, backend kinds, or servers; non-secret metadata (including selected service representation) is stored locally, credentials/session material stay in provider-managed protected storage where available (session-only fallback otherwise, which ends on restart and leaves saved accounts needing sign-in; local backend sessions are non-secret provider-owned on-device material that restores offline), never in app data/logs/wire/UI; one active account at a time; saved-accounts view and Account show identity, service representation plus actual backend (e.g. `FreshRSS (GReader)`, `FreshRSS (extension)`) and server metadata when applicable (`On this device` for local) with Sign in needed status when saved access is missing, with no private content/counts until that account's session is restored or authentication completes. Storage availability/pending-cleanup rules follow [Auth](foundations/technical/design/auth.md#protected-storage-and-stored-access). |
| AUTH-11 | P0 | Switch account from Account or saved-accounts view: a saved account with stored access restores its session locally and activates without re-entering credentials, validating/renewing online when available; if offline or validation cannot connect, times out, or is inconclusive, treat as offline—activate target with cached content + offline indicator and open no sign-in flow. Missing saved access, genuine backend rejection/expiry, or interactive sign-in/redirect/MFA opens that account's sign-in flow prefilled; previous account data stays hidden/isolated, offline switching deletes no data/credentials and affects no other account; signing in as a different user creates a new scope without exposing prior data. |
| AUTH-12 | P0 | Silent re-authentication: when a session is genuinely rejected/expired and saved credentials are available, attempt silent renewal via Auth provider first; network-related, timeout, or inconclusive validation/renewal failures are treated as offline (cached content + offline indicator, no prompt); prompt/redirect only when saved access is missing, genuinely rejected/expired, or interactive sign-in/redirect/MFA is required; preserve current context; credential-less signed-out accounts never silently re-authenticate. |
| AUTH-13 | P0 | Remove account: per-account Remove from saved-accounts view with destructive confirmation explaining its saved credentials, local articles/settings/reader state/queued changes, and connection are removed (other accounts unaffected; pending changes discarded only after explicit confirmation); clears provider-held credentials/session even for inactive accounts and deletes local data, connection/account entry, and local migration snapshots containing its metadata, attempts remote session end where supported, cannot be undone. |

**Acceptance criteria (AUTH-02, AUTH-04, AUTH-05, AUTH-07, AUTH-11, AUTH-12):**

- Unauthenticated open with no configured connection → Connect state (service selector starting unselected with disabled "Select a service" placeholder; data-location help and server address hidden until a service is selected; server address only when the service requires one; Continue disabled until a valid selection) → backend sign-in method; no Feed content before auth unless backend uses no-auth.
- Returning to Connect via Change server or a contextual reopen keeps the selected service and server address prefilled; a fresh Connect (no saved accounts or Add another account) starts unselected.
- Choosing `On this device` shows all-local data help, hides the server address, asks for a username, signs in to an existing local user or creates one for a new username, and lands on the Feed (with no sources yet in Version 0); multiple local usernames have isolated accounts/data and blank usernames show "Enter a username to continue."
- Choosing `FreshRSS (extension)` shows all-server data help and asks for the FreshRSS server address; the service requires both FreshRSS extensions (`xExtension-ClientAuth` and `xExtension-CalmColumn`, which currently implements the pre-release v1 read-only API (paginated sources, view-filtered sparse summaries, bounded delta sync, conditional reads, and refresh)), and the installed ClientAuth extension reports the server's auth mode: Form and HTTP redirect through FreshRSS's browser login/SSO flow, OIDC redirects directly to the identity provider, and no-auth lands directly on the empty Feed. A missing CalmColumn extension or missing FreshRSS sign-in/ClientAuth extension returns an early plain-language error naming the extension to install and enable; an unreachable server or misconfigured auth returns a plain-language error.
- Redirect, credentials, and no-auth backends each reach Feed without SSO-only or server-specific UI/copy.
- On Android 17+, connecting to a server-backed FreshRSS service checks/requests local network permission only when the connection starts or credentials are submitted (not at launch or for `On this device`), still attempts the connection after denial, and a network/unreachable failure while permission is missing offers Allow local network or Open settings with Try again/Change server.
- Invalid credentials → inline error, entered username and password kept (password masked), no password echo.
- Session expiry while reading article → re-auth via backend method keeps same article/scroll.
- Confirmed sign-out → cached cards/images/settings/state not visible in signed-out state and restored only after the same user signs in again; a different user cannot see them.
- Saved account switch with stored access reaches the target account without a credential prompt; a credential-less account opens its sign-in prefilled; removing one account leaves other saved accounts and their data intact.
- Offline launch or saved-account switch with stored access activates the saved account with cached content + offline indicator; validation that cannot connect, times out, or is inconclusive never opens sign-in or counts as expiry. Only missing stored access, genuine backend rejection/expiry, or interactive sign-in/redirect/MFA opens sign-in; previous account data stays hidden/isolated and offline switching deletes no credentials/data.

---

## Feed & card list

| ID | Priority | Requirement |
| --- | --- | --- |
| FEED-01 | P0 | No unread counts anywhere: navigation, headers, cards, Reader, browser/app icon, messages, accessibility names. No unread-count API value displayed. |
| FEED-02 | P0 | Feed shows non-dismissed articles from all subscribed sources, newest first, single calm list; no algorithmic ranking/personalised score/re-ordering by source. |
| FEED-03 | P0 | Each list page has **Show read** toggle: off hides finished/read, keeps unread/in-progress; on includes read dimmed + Read marker. Immediate, no reload; remembered per page. Dismissed never affected/never show outside Dismissed. Defaults: Feed & Source view off; Later/Favourites/Dismissed on. |
| FEED-04 | P0 | Card: source feed name (+optional icon), publication time (relative label updates each minute while visible and immediately when returning to the app from the device clock without fetching content), title, optional short excerpt, reading/read-later state, star button, overflow menu; never unread counts/numeric badge. In-progress shows quiet progress indicator; menus include Read later/Remove from Later, Star/Unstar, Dismiss/Restore, and reading actions by state (unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only). |
| FEED-05 | P0 | Unread/in-progress/read distinguishable without colour alone: unread full contrast normal weight; in-progress full contrast + quiet progress line and accessible "In progress" in the reading footer; read muted, legible, + subtle Read indicator/check. No percentages/timers/numeric progress. |
| FEED-06 | P0 | No saved Feed view: skeleton cards, not blocking spinner; an initial load with no local snapshot pulls once automatically to create it. Saved snapshot/view: restored immediately from the device, no fetch. |
| FEED-07 | P0 | Lists load progressively while scrolling; visible retry/error replaces silently failed list; empty states explain + offer relevant next action. |
| FEED-08 | P0 | Refresh explicit/manual only on Feed and Source view: visible top-bar Refresh ("Refresh articles"), pull-to-refresh at list top on touch/pen, `r` desktop, contextual empty-state Refresh. Later/Favourites/Dismissed no refresh. No auto-refresh of an existing saved feed on launch/resume/reconnect/background; an initial load with no local snapshot fetches once automatically (failure → error + Try again). Refreshing: existing cards stay, control busy, pull indicator where used, polite live "Refreshing…". Fetches/applies current controls; new cards at top fade/settle in over standard motion duration while existing cards shift down smoothly when new arrivals are fewer than a screenful; a screenful or more crossfade the list instead of moving at high speed; restored content does not animate; reduced motion instant. Scrolled down: keep position + text-only "New articles" (no number) scrolls top. Zero new: transient "Up to date"; errors "Couldn't refresh. Showing saved articles." + Try again. Partial source failures apply successful updates and show the same banner instead of "Up to date"; with no visible cards the error state's Try again retries the refresh. Transient action-result status allowed; ambient freshness cues/timestamps forbidden. |
| FEED-09 | P0 | Preserve scroll opening/returning article, switching tabs, toggling Show read where possible (read card anchored). |
| FEED-10 | P0 | Open/resume with a saved snapshot restores last Feed view exactly: same cards, order, filters, scroll, card states; no auto-refresh/insertion/removal/reordering or fetch; restored scroll shows a fixed 32px sliver of the previous card above the saved top card (about the last excerpt line) as position context, while top-of-list restores stay at the top; other-device state changes may reconcile quietly but never fetch/insert; no freshness cue. |
| FEED-11 | P0 | No automation over feed/attention: never refresh, notify, rank, hide, remove, reorder, mark, or alter content/attention on its own; changes only explicit reader action or deterministic consequence. The one-time initial snapshot pull when no saved snapshot exists is a deterministic initial-load consequence, not refresh automation; it never runs for an existing saved snapshot. Sync/pref sync, offline replay, OS System theme, scroll loading are infrastructure, never autonomous feed/attention decisions. Relative publication timestamps updating from the device clock are presentation only, not content refresh. |

**Acceptance criteria (FEED-01, FEED-03, FEED-07):**

- 10 unread + 4 read non-dismissed → no "10"/"14" anywhere.
- Show read off→on on Feed: read cards appear dimmed chronological, scroll preserved; off hides them, unread/in-progress stay. Later/Favourites/Dismissed default on.
- Load fails → error + Try again + previously cached cards if any.
- Leave/reopen → same cards/order/filters/scroll/states, no auto-refresh.
- No saved view initial load → skeleton cards, not blocking spinner; no local snapshot → one initial pull.

**Default Show read behavior:**

- Feed and Source view: **off** (hide finished/read; unread/in-progress stay).
- Later, Favourites, Dismissed: **on** (show all).
- Toggle visible top bar every list page; remembered per page.

---

## Card gestures & actions

| ID | Priority | Requirement |
| --- | --- | --- |
| GEST-01 | P0 | Touch horizontal swipes: left = Dismiss (Restore on Dismissed); right = Read later/Remove from Later; RTL mirrors visual direction, same logical slots. Star/Unstar not default swipe. |
| GEST-02 | P0 | Swipe starts only after horizontal clearly dominates vertical; card follows finger horizontal; vertical scroll wins if vertical; one card mid-swipe at a time. |
| GEST-03 | P0 | Swiping reveals monochrome underlay with icon + text label; release below threshold snaps back no change; past threshold commits with short calm animation + optional haptic. |
| GEST-04 | P0 | Every swipe action has non-gesture equivalent: overflow menu (Read later/Remove, Dismiss/Restore, Star/Unstar, reading actions by state: unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only), visible star button, desktop hover/focus action buttons + keyboard shortcuts. |
| GEST-05 | P0 | Reduced-motion preferences shorten/replace swipe movement with fade/instant while action stays clear. |
| GEST-06 | P1 | Swipe actions built on two configurable slots (leading/trailing or left/right) for future settings without changing card behavior. |
| GEST-07 | P0 | Feed/Source pull-to-refresh only: touch/pen downward drag from list top with progressive resistance and release threshold (~64px); scrolled lists and horizontal card swipes never trigger it; indicator reads Pull to refresh → Release to refresh → Refreshing…; top-bar Refresh remains the non-gesture alternative; reduced motion tracks the finger but settles instantly and stops spinner motion. |

**Acceptance criteria (GEST-02, GEST-03, GEST-07):**

- Vertical scroll starting on card → no swipe, normal scroll.
- Drag left past threshold/release → Dismiss commits, card collapses, Undo available.
- Drag left below threshold/release → springs back, nothing changes.
- Pull down at Feed top past threshold → refreshes; pull below threshold, horizontally, or while scrolled → no refresh.

---

## Dismissed state

| ID | Priority | Requirement |
| --- | --- | --- |
| DIS-01 | P0 | Dismiss marks article dismissed without changing reading state, progress, read-later, or starred; triggers: swipe left Feed/Later/Favourites/Source, overflow, Reader menu. |
| DIS-02 | P0 | Dismissed card removed from current active list with short animation + **Undo** snackbar ~6s; Undo restores previous position/state. |
| DIS-03 | P0 | Dismissed never in Feed/Later/Favourites/Source/any active list; only Dismissed page shows it. |
| DIS-04 | P0 | Durable: survives refresh, restart, reinstall/sign-in other device, publisher updates/re-publication; never resurfaces in active lists. |
| DIS-05 | P0 | Failure (offline/server error): card returns + clear message/retry; offline applies locally/queued, banner explains sync (no per-item marker), failed queued action rolls back + message/Try again. |
| DIS-06 | P0 | Dismiss from Reader closes to previous list, removes card there, same Undo snackbar; Undo restores card without reopening Reader. |
| DIS-07 | P0 | Dismissed page (Account menu → Dismissed articles) shows all dismissed cards (subject to Show read), newest dismissed first, same card layout/actions incl. progress/read state; can star/unstar and read-later/un-defer there. |
| DIS-08 | P0 | Restore removes dismissed state; returns Feed next explicit refresh if eligible (included/Show read/not deferred/within First X), Later if deferred, Favourites if starred, always Source view; prior state/progress/defer/star unchanged. |
| DIS-09 | P0 | Restore via Dismissed button/menu + contextual swipe; after restore short **Undo** re-dismisses. |
| DIS-10 | P1 | On Dismissed, left swipe slot contextually changes Dismiss → Restore. |

**Acceptance criteria (DIS-01, DIS-03, DIS-08):**

- Unread starred card dismissed from Feed → gone from Feed/Favourites, on Dismissed still unread/starred.
- Restore dismissed card → Feed if unread/in-progress (or Show read on when read) and not deferred, Later if deferred, Favourites if starred, all states preserved.
- Publisher edits dismissed article; refresh → still not in Feed.

---

## Favourites

| ID | Priority | Requirement |
| --- | --- | --- |
| FAV-01 | P0 | Visible star (plus overflow/Reader star) toggles starred; right swipe reserved for Read later/Remove; immediate visual feedback; failure rolls back icon + brief message. |
| FAV-02 | P0 | Favourites page: all starred non-dismissed, newest-first, same card shell/controls as Feed; Show read default on; in-progress/read/deferred preserve states/progress indicators. |
| FAV-03 | P0 | Unstar on Favourites removes card with Undo snackbar; unstar on Feed/other lists leaves card, updates star icon. |
| FAV-04 | P0 | Dismissing starred card hides from Favourites; starred/reading/progress/defer kept on Dismissed; restore returns to Favourites (and Later if deferred). |
| FAV-05 | P0 | Starred durable/shared across sessions/devices. |

---

## Reader

| ID | Priority | Requirement |
| --- | --- | --- |
| READ-01 | P0 | Tap card opens Article Reader. Unread stays unread at top until the first user-driven scroll (any actual scroll movement) → **in progress**; if whole article fits without scrolling → read. In-progress resumes at saved position with quiet indicator. Shows title, source, publication time, word count/reading time when available, content, Open original. |
| READ-02 | P0 | Header: Back, Read later/Remove bookmark, Star/Unstar, More (reading actions by state: unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only; Dismiss; Open original); original opens outside app. |
| READ-03 | P0 | Back returns same list/page state/scroll. In-progress card stays visibly with progress line; read card stays visibly (dimmed) until next explicit refresh even Show read off; never vanishes under reader's eye. |
| READ-04 | P0 | Reading actions available in Reader More + card overflow: unread offers Mark as read only; in progress offers Mark as read (finish) and Mark as unread (clear saved progress, reset unread); read offers Mark as unread only. Mark unread resets unread, restores unread style, included next explicit refresh even Show read off. |
| READ-05 | P0 | Content unavailable (offline/not cached): Reader opens with cached metadata/content, explains missing, offers Open original or Retry; reading state still updates. |
| READ-06 | P0 | Opening/closing from Later/Favourites/Dismissed/Source returns there preserving toggle/scroll. |
| READ-07 | P0 | Reading position remembered per article once in progress, durable/synced per user. First user-driven scroll starts tracking; end or content fitting marks read; manual reading actions by state always available (unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only). In-progress cards quiet thin line; Reader calm indicator + restore saved position. No percentages/timers/reminders/streaks/rankings/engagement. Store raw reading signals separately from detection heuristic (e.g., last opened/read timestamp, first opened, progress position/tracker + update time, current state, completion/override source) for recalibration; never analytics. |
| READ-08 | P0 | State/progress optimistic + offline queue with other actions. Offline cached reading follows the same reading-state rules as online (opening stays unread until first user-driven scroll; end/fit rules as applicable); failures roll back affected state + brief message. |
| READ-09 | P0 | Word count/estimated reading time quiet metadata in the card reading footer (compact, when content is available) + Reader metadata (compact card e.g. "6 min · 1.2k words", exact Reader). Informational only: no countdowns/time-left/streaks/goals/stats; omit when content missing/unavailable (e.g. link-only feeds). |
| READ-10 | P0 | **Reading settings** reachable Account S-09 → S-24 with live preview: presets Compact/Open/Relaxed, text size, line spacing, page width, reading typeface incl. accessibility option, Show reading progress (visual lines only; In progress/resume remain), Immersive reading, Reset reading settings. Persist per user/sync when prefs sync. |
| READ-11 | P0 | **Immersive reading**: Off or Tap page to show/hide controls (default tap); tap body toggles chrome; links/controls work; scroll never auto-hides; Escape/keyboard focus reveals; hidden controls accessible/announced; motion respects reduced motion. |
| READ-12 | P0 | Reader **Contents** (multiple headings): outline sheet lists headings; select scrolls/marks current section; no counts. Footnote/endnote links open readable note view or jump with clear return-to-position; Back returns article position. Both keyboard/screen-reader accessible. |

---

## Later & read later

| ID | Priority | Requirement |
| --- | --- | --- |
| LATER-01 | P0 | Read later explicit independent of reading state/progress/starred/dismissed; toggled via Reader bookmark, card overflow, right swipe; never changes other states. |
| LATER-02 | P0 | Deferring removes from main Feed only; remains Source view/Favourites where eligible; appears Later → **Read later**. Undefer returns Feed next explicit refresh if eligible (included/Show read/within First X), else Source/Favourites. |
| LATER-03 | P0 | **Later** bottom-nav destination (Feed/Later/Favourites); top bar title Later, Show read (default on), Feed controls, Account; no Refresh/Add feed. Two sections: **Read later** (explicitly deferred incl. unread/in-progress/read; newest saved first) + **In progress** (started-unfinished not explicitly deferred; most recently read first). No item in both; empty sections hidden; no counts. |
| LATER-04 | P0 | Remove from Later Undo snackbar preserves reading state/progress/star/dismiss; if dismissed remains Dismissed only; else follows Feed/Source/Favourites eligibility. |
| LATER-05 | P0 | In-progress not explicitly deferred appears Later → In progress and remains Feed/eligible lists normal position; finishing removes In progress; if explicitly deferred stays Read later until removed. |
| LATER-06 | P0 | Dismissed wins: never Later. Dismissing deferred/in-progress preserves states; restore returns Later if deferred, Feed if eligible/not deferred, Favourites if starred. |
| LATER-07 | P0 | Read-later durable per user, synced where state sync available, offline queue/rollback; never counts/notifications. |
| LATER-08 | P0 | Later/actions accessible: right-swipe equivalents in overflow + Reader bookmark; state changes/Undo announced; no gesture-only path. |

---

## Tags (deferred — not in initial design)

Tags/auto-tagging removed from Version 0. Earlier `TAG-01–07` withheld/not first-release; no tag chips/Tag views/Tags sheet/tag search/tag editing initial screens/flows. Revisit only under research-backed direction.

## Add feed (deferred to Post-Version 0)

> Entire Add feed quick+advanced, category picker, feed management moved **Post-Version 0**. Version 0 no Add feed entry/top-bar `+`/empty-state CTA. Designs retained `docs/use-cases/add-feed/`, `add-feed-advanced/`, S-10–S-15/M-12–M-15.

| ID | Priority | Requirement |
| --- | --- | --- |
| ADD-01 | P1 | Reachable Feed controls → Your sources → Add a feed and empty-state CTAs (Welcome/onboarding Add another own paths); no top-bar `+`; later feed management may add entry. |
| ADD-02 | P1 | First step asks website/feed address; type/paste; trim whitespace; accept no scheme; validate before search. |
| ADD-03 | P1 | Submit → "Looking for a feed…" → one found Preview; several chooser title/site/description/sample; none guidance/edit/retry; already subscribed duplicate message; network/blocked retry explanation. |
| ADD-04 | P1 | Preview detected feed title, website, feed address, description, few sample recent article titles; edit name before add. |
| ADD-05 | P1 | Quick path no category picker; review preview → Add feed; success Done/Add another. |
| ADD-06 | P1 | Prevent/explain duplicate subscriptions; failed add never duplicate/partial; form usable; cancel/back confirms discard if changed. |
| ADD-07 | P1 | Progressive **More options** exposes full FreshRSS add-feed capabilities grouped plainly: Details (title/addresses/category/visibility), Access & fetching (credentials/timeout/SSL/user agent/cookies/headers/feed type), Refresh & archiving (mute/interval/archive policy), Content (full-article selector/removals/combine/conditions), Rules & filters incl. feed-derived filtering CUR-12; tag prefs deferred. |
| ADD-08 | P1 | Advanced fields validate inline, explain consequences, Test/Preview where useful, Reset to defaults; editing existing feed reuses same form/sections. |
| ADD-09 | P1 | Add-feed state survives session re-auth (AUTH-04) + recoverable error. |
| ADD-10 | P1 | Feed management (list/edit/unsubscribe confirm/categories OQ-20) uses same details/advanced sections; destructive unsubscribe explicit confirmation. |

---

## Onboarding & first-list hint

> First-run onboarding (Welcome → first feed → First-feed success) deferred **Post-Version 0** with Add feed. Version 0 keeps one-time gesture hint + durable Help; accounts open directly Feed, no Welcome. Designs retained `docs/use-cases/onboarding/` + S-17/S-18/M-19/M-20.

| ID | Priority | Requirement |
| --- | --- | --- |
| ONB-01 | P1 | **Post-Version 0:** onboarding runs first authenticated session when no source feeds and not completed/skipped; existing sources skip to Feed; skipped/completed never auto-repeat. |
| ONB-02 | P1 | **Post-Version 0:** Welcome S-17 calm visual screen: short value headline/support, one primary **Add your first feed**, visible **Skip for now**; no principle strip/form fields/theme questionnaire/carousel/sign-up. |
| ONB-03 | P1 | **Post-Version 0:** Add your first feed reuses normal F-11; inline discovery/validation errors; back out/Skip always possible; successful first add shows S-18. |
| ONB-04 | P1 | **Post-Version 0:** S-18 confirms feed calmly + **Start reading** primary / **Add another feed** secondary; no gesture hint/tutorial/content-limit question; First X lives Feed controls. |
| ONB-05 | P1 | **Post-Version 0:** onboarding state (completion/skipped) account-level persistent/sync where server prefs; after skip land normal empty Feed; later first add normal success only (no full replay). |
| ONB-06 | P0 | First-populated-list gesture hint readable text, dismissible, announced without focus trap, never modal. Deferred Post-Version 0 onboarding screens meet same a11y bar (heading focus, labels, 44px, contrast, reduced motion). |
| ONB-07 | P1 | OPML import deferred Post-Version 0 if ever; no Import feeds action/OPML requirement. |
| ONB-08 | P1 | **Post-Version 0:** session expiry/connectivity drop during onboarding preserves step/entered input after re-auth/retry; Skip remains. |
| ONB-09 | P0 | Help durable in Account menu + `?` desktop with gesture guidance, refresh controls, shortcuts; one-time hint shown once first populated list, dismissible, recallable Help. |
| ONB-10 | P0 | Gesture-hint shown/dismissed state account-level persistent per user (local Version 0; sync-capable); once dismissed never reappears; appears only when cards first visible. |

**Acceptance criteria (ONB-06, ONB-09, ONB-10):**

- List cards visible/hint not dismissed → one dismissible inline hint top, announced, Help recalls.
- Dismiss hint → does not reappear later/another device with synced prefs.
- Version 0 no sources sign-in → empty Feed "No sources yet", no Welcome.
- Post-Version 0 onboarding later → first feed → Start reading confirmation; Skip for now never repeats automatically.

---

## Content controls & user choice

| ID | Priority | Requirement |
| --- | --- | --- |
| CUR-01 | P0 | Reader controls Feed composition via Dismiss/Restore, Read later/Remove, Star/Unstar, Show read, First X per feed, Include in Feed, Source view. Transparent/reversible except Dismiss (durable, restorable from Dismissed). |
| CUR-02 | P0 | **First X per feed**: global default **All/no limit** (presets First 1/3/5/10, Custom whole 1–100) caps each source's contribution to main Feed at newest X eligible non-dismissed articles after Dismissed/Read later/Show read filtering; Feed merges eligible from included sources newest-first. |
| CUR-03 | P0 | Capped articles not marked read/dismissed/deferred/altered; remain unread/in-progress and available Source view, Favourites if starred, Later if deferred, Feed controls. Limit main Feed only — not Later/Favourites/Dismissed/Source views. No omitted count. |
| CUR-04 | P0 | Per-source override: inherit global (`Use default (<value>)`) or All/specific 1–100; persists; Reset restores inheritance. |
| CUR-05 | P0 | First X window recomputed initial Feed load + explicit refresh only, not app open/resume, not immediately on dismiss/defer/finish (no backfill same session). Opening/in-progress doesn't remove card. Changing limit updates Feed when controls close with brief feedback/no counts. |
| CUR-06 | P0 | **Include in Feed** per source on default; off excludes source from main Feed only; doesn't unsubscribe/mute/mark read/hide from Favourites/Source/Feed controls. All sources off → empty Feed + **Open Feed controls**. |
| CUR-07 | P0 | **Feed controls** S-19 from sliders icon Feed/Later/Favourites top bars (Dismissed none; Source view own controls): Reading (Show read sync top bar; off hides finished, keeps unread/in-progress), Each feed (global First X selector + helper), Your sources (searchable list summaries; tap Source controls; no Add a feed row Version 0), Reset presentation settings. No sources → plain "No sources yet." with no Add row. Apply immediate; no unread/hidden counts. |
| CUR-08 | P0 | **Source controls** S-20 per source: Include in Feed toggle, Newest per feed selector (use default/All/presets/Custom), Open source view, plain helpers; no counts. |
| CUR-09 | P0 | **Source view** S-21 opened tap source name/favicon on card or Feed controls → source; non-dismissed source cards newest-first, **no First X cap**, Show read default off (unread/in-progress stay); same layout/actions as Feed; quiet note if excluded/limited with Change/Include; Back returns origin. |
| CUR-10 | P0 | Presentation controls (Show read, First X, Include, overrides) persist per reader/sync where server prefs available (FreshRSS extension server-side preferences adapter when implemented, or future self-hosted) else local Version 0. **Reset presentation settings** (confirmed) resets Include to on + limits/overrides All/default; never changes dismissed/read-later/starred/reading state/progress/gesture-hint/onboarding (Post-Version 0). |
| CUR-11 | P0 | No control shows unread/hidden/omitted counts or progress percentages; plain setting values ("First 5") allowed. Control-caused empty states plain-language + action; controls never delete content. Show read/First X/Include changes leave focus/scroll calm/accessible (sheets trap/return, radios/inputs keyboard, errors linked/announced). |
| CUR-12 | P1 | Post-Version 0 controls extend model: **feed-derived direct filtering** (extract feed item options — authors, feed categories/tags, recurring title phrases, link domains, length, cadence — into plain-language per-source rules with preview, no raw query syntax), faceted per-feed rule builder, transparent suggested rules, subscription levels (digest/batch, quiet, important-only), mute updates, unsubscribe. Rules explicit reader action only, previewable, visible, editable, reversible, apply explicit refresh only; nothing auto-dismissed without explicit config; filtered-out items never silently mark read/populate Dismissed; progress never hides/ranks/nudges. |
| CUR-13 | P1 | **Post-Version 0 preference migration:** extension becomes active → migrate local atomically if server empty; adopt server if local uncustomized; both customized/differ → one-time choice Use settings from this device / Use account settings with short summary. Failures keep local prefs/device note + Try again. Extension removal keeps last-synced local copy, reverts note; idempotent/per-user; no notifications/badges/counts. |

**Acceptance criteria (CUR-02, CUR-06, CUR-09):**

- Feed Source A 12 unread + limit First 5 (Show read off) → A contributes 5 newest eligible non-dismissed non-deferred unread/in-progress; other 7 unread in Source view.
- Source A Include off → no A Feed cards; A remains Feed controls, Source view, Favourites.
- Only source excluded → empty state no sources included + Open Feed controls, no counts.
- Global limit All→First 5 → Feed updates calmly with brief confirmation/no hidden count.

---

## Accessibility, platform & performance

| ID | Priority | Requirement |
| --- | --- | --- |
| A11Y-01 | P0 | Every swipe action has visible/focusable control/menu item; all interactive targets ≥44×44px. |
| A11Y-02 | P0 | Screen readers announce card state (unread/in progress/read/starred/read later), progress without numeric percentages, removals, Undo availability; custom card actions for Dismiss/Restore, Read later/Remove, Star/Unstar where supported. |
| A11Y-03 | P0 | Keyboard navigation logical order, visible focus; dialogs/sheets trap/return focus; Escape closes sheets/menus. |
| A11Y-04 | P0 | WCAG AA contrast; states/read-later/progress/actions not colour-only; text respects system scaling. |
| A11Y-05 | P0 | Reduced motion shortens/removes non-essential animation. |
| A11Y-06 | P0 | Refresh operable without gesture on Feed/Source via visible control + desktop `r`; status, zero-result, "New articles", errors in polite live region; pull-to-refresh at top is available on touch/pen and never the only path; long lists expose a labelled Back to top control after scrolling about three screens into a named, visibly focused list region. |
| A11Y-07 | P0 | Reading settings/live preview keyboard/screen-reader operable, labelled values/announced changes; presets/custom spacing support WCAG text-spacing/resize; outline/footnotes manage focus/return; immersive never traps/loses controls. |
| PLAT-01 | P0 | Installable desktop/mobile app with standalone window/offline shell; never unread counts in document title, app window title, app icon, badges, or anywhere. |
| PLAT-02 | P0 | Cached cards readable offline; cached offline reading follows the same reading-state rules as online; offline state/progress updates apply locally with no per-item pending marker; banner copy explains sync on reconnect; queued actions reconcile silently; failed action rolls back with plain explanation + Try again; repeated taps never duplicate; offline/rollback announced politely. |
| PLAT-03 | P0 | Mobile-first responsive + safe areas; desktop/tablet centred reading-width column with hover/focus actions + shortcuts; RTL mirrors direction preserving logical action slots. |
| PLAT-04 | P0 | Immediate optimistic feedback; failures roll back with explanation; loading skeletons/cached content; new-card arrival and existing-card shifts animate calmly over standard duration when new arrivals are fewer than a screenful, a screenful or more crossfade instead of fast position movement, restored content does not animate, reduced motion instant, and new-card indicators avoid layout jumps. |
| PLAT-05 | P0 | No notifications of any kind (push/local/OS/badge/email/in-app/alerts/settings); never unread-count/progress/reading-reminder notifications. |
| PLAT-06 | P0 | Privacy by design: no tracking/ads/engagement optimisation/behavioural profiling/progress recommendations; feeds/state/progress/prefs stay chosen backend. |

---

## Scope

### First release (MVP)

- Backend connection: service selector (`FreshRSS (GReader)` with mixed data-location help + API password, `FreshRSS (extension)` with all-server help + FreshRSS native Form/HTTP/OIDC/no-auth sign-in, and `On this device` local backend with all-local help + no server address), GReader API-password sign-in, FreshRSS ClientAuth extension native auth and direct OIDC redirect, local username-only sign-in (provisional, no password) with isolated local users and offline switching, multiple saved accounts with switching/removal, offline restore/validation, silent re-auth, and sign-out per the approved [Auth](foundations/technical/design/auth.md) doc; Auth contract ready for further GReader-compatible representations after testing and future backends; FreshRSS (extension) requires both extensions, with the CalmColumn FreshRSS extension (full HTTP backend) and migration deferred.
- Version 0 direct Feed for existing sources; no Add feed/onboarding (Post-Version 0); calm "No sources yet" empty state (Refresh/Feed controls); one-time gesture hint first populated list; durable Help in Account.
- Feed card list newest-first, no unread counts, Show read, three reading states (unread/in progress/read).
- Content controls: First X (global default + per-source overrides, default All), Include in Feed, Feed controls, Source controls, Source view.
- Gestures: left swipe dismiss; right swipe read later; visible star/menu + keyboard/assistive alternatives.
- Dismiss state synced/persistent; never appears Feed/Later/Favourites/Source.
- Later page Read later + In progress; quiet progress/resume.
- Dismissed page restore; Favourites page.
- Reader: unread until first user-driven scroll, resume, end/manual read/unread, metadata; word count/reading time; outline; footnote handling; immersive tap-to-toggle.
- Reading settings Account live preview: presets, text size, spacing, width, accessible font, progress visibility, immersive.
- Loading/empty/error/offline/session-expiry behaviors.
- Manual-only refresh; no notifications.
- Accessible gestures/keyboard.
- Installable desktop/mobile app shell, cached reading, offline action queueing.

### Later (designed now where the UI depends on it)

- Add feed quick path + first-run onboarding (Welcome → first feed → success) + entry points; designs retained deferred folders.
- Full add-feed/feed-settings behind More options; edit existing feeds/feed management/unsubscribe.
- Customisable swipe action mapping.
- Faceted rule-based content controls, feed-derived direct filtering plain-language preview rules, suggested rules, subscription levels, feed management/categories.
- Additional sources/content extraction options.
- Curated starter feed list (Post-Version 0 optional editorial list).
- Highlights/notes export; search within/across saved/Later/Favourites.
- OPML import Post-Version 0 if ever.
- Link-only feeds Post-Version 0 exploration only (no Version 0 special handling).
- Tags/auto-tagging Post-Version 0 research-first.
- Feed health/broken-feed, search/full-text extraction Post-Version 0 exploration.
- External Share article OS share/copy link (later scope).

### Out of scope

- Unread counts, inbox-zero mechanics, streak gamification.
- Algorithmic ranking, recommendations, engagement optimisation.
- Comments, social features, sharing feeds.
- Notifications/reminders of any kind.
- Automatic content refresh, background fetching, freshness cues.
- Account creation, password reset/change, and user administration in app for network backends (admins manage accounts in reader servers/IdP); credential sign-in entry is in scope. The FreshRSS ClientAuth extension maps sign-in to FreshRSS users under FreshRSS access rules; the separate CalmColumn FreshRSS extension implementing the full CalmColumn HTTP backend (reader data, server-side state/preferences) and migration from GReader/plain FreshRSS remain deferred. The FreshRSS (extension) service requires both extensions; the CalmColumn extension currently implements the pre-release v1 read-only API (paginated sources, view-filtered sparse summaries, bounded delta sync, conditional reads, and refresh) while full server-side state/preferences and migration remain deferred. The local backend's username step creates or selects an on-device local user (provisional, no password); local user provisioning/password/encryption UX remains open under OQ-34. Every backend has users from start; future self-hosted user-switching UX designed with that backend.

## Success criteria

Version 0 implementation succeeds when the flows are unambiguous enough to implement without inventing behavior. Product success is judged by:
- **Calmness:** no unread count anywhere; Feed feels menu not task list.
- **No interruptions:** no notifications; reopen same view; new content only on refresh.
- **Clarity of state:** users explain unread/in progress/read/read later/starred/dismissed after one use.
- **Trust in dismissal:** dismissed never active list; find/restore from Dismissed.
- **Calm read-later/progress:** long article saved/left mid-read resumes; Later/In progress no counts/pressure/notifications.
- **Sense of control:** explain/use Show read, First X, Include, Source view; capped items findable; no unexpected state changes.
- **Onboarding & Add feed (Post-Version 0):** first-time adds feed/reaches Feed quickly; Welcome/first-feed calm/premium; skip effortless; returning sources see no onboarding.
- **Gesture discoverability:** first-time users find dismiss/star without instruction; every gesture has visible control.
- **Low-friction triage:** clear noise one gesture/glance, immediate undo.
- **Add-feed confidence (Post-Version 0):** typical blog under minute understood; advanced/filtering reachable without clutter.
- **Speed perception:** lists instant with skeletons/cached; actions instant; nothing jumps reading.

## Assumptions

- Authentication/connection encapsulated behind the approved [Auth](foundations/technical/design/auth.md) doc and reader data/capabilities behind the approved [Backend](foundations/technical/design/backend.md) doc; Version 0 service selection offers the GReader backend through `FreshRSS (GReader)` with API-password credentials, the FreshRSS extension through `FreshRSS (extension)` with native FreshRSS Form/HTTP/direct OIDC/no-auth sign-in, and the fully local backend through `On this device` with provisional username-only local users; further GReader-compatible representations are added only after full-functionality testing; FreshRSS CalmColumn extension (full HTTP backend) and migration from GReader/plain FreshRSS remain deferred; future self-hosted follows the same approved behavior.
- Every backend has users from start; fully local supports multiple local users with isolation and creates/selects them through local usernames on device (Version 0 provisional username-only sign-in; no password); GReader identity/accounts external (reader server/IdP); app never creates accounts for network backends; future self-hosted user-switching/password UX remains open under OQ-34 and the approved Auth doc.
- Version 0 reads sources already on chosen backend; no Add feed/onboarding Version 0 (both Post-Version 0). No sources → calm "No sources yet" empty Feed.
- All state (reading state/progress, read later, starred, dismissed, content controls, gesture-hint state, Post-Version 0 onboarding choices) durable per user. Version 0 preferences local per user device (the CalmColumn FreshRSS extension currently implements the pre-release v1 read-only API while full server-side state/preferences remain deferred; the Connect all-server copy remains the completed-backend target); sync-capable; CalmColumn FreshRSS extension server-side preference sync deferred. Preferences sync where server-side prefs available. "Persisted/synced" describe user-visible behavior. Device-local reader data is exportable even while the explicit export flow is still future work.
- Backend and auth choices don't drive UX; UX defines backend and auth capabilities.
- Visual direction calm/nearly monochrome: warm low-chroma grays, content colour only images/favicons, at most sparse functional accents, light/dark/system themes, continuous motion respecting reduced motion ([design-system](foundations/visual/design-system.md)).
- All screens mobile-first; desktop/tablet adaptations.

## Requirement → flow → screen traceability

| Requirement group | Primary flows | Primary screens | Mocks |
| --- | --- | --- | --- |
| AUTH-01–14 | F-01, F-02, F-13 | S-01, S-02, S-09 | M-01, M-18, M-91, M-92, M-93, M-94, M-109, M-164, M-165, M-166, M-167, M-168; Remove account dialog in M-107 |
| FEED-01–11 | F-03, F-04, F-18 | S-03, S-04, S-05, S-21 | M-02, M-05, M-06, M-07, M-16, M-27 |
| GEST-01–07 | F-07, F-08 | S-03, cross-cutting | M-03, M-04 |
| DIS-01–10 | F-07, F-09 | S-05, S-06 | M-05, M-08 |
| FAV-01–05 | F-08, F-09 | S-04 | M-07 |
| READ-01–12 | F-05, F-06, F-22 | S-06, S-24 | M-09, M-25, M-29, M-31, M-32, M-33 |
| LATER-01–08 | F-21, F-05 | S-23, S-03, S-04, S-05, S-21 | M-28, M-29, M-30 |
| ADD-01–10 (Post-Version 0) | F-11, F-12 | S-10–S-14 | M-12–M-15 |
| ONB-01–05,07–08 (Post-Version 0) | F-17 | S-17, S-18, S-10 | M-19, M-20 |
| ONB-06, ONB-09–10 (Version 0 hint/Help) | Cross-cutting | S-03, S-09 | M-27 |
| CUR-01–13 | F-18, F-19 | S-19, S-20, S-21 | M-21, M-22, M-23 |
| A11Y / PLAT | Cross-cutting | All | Annotations in `mocks/README.md` |
| VIS-01–23 | Cross-cutting | All | All mocks light/dark (M-24–M-26 dark) |
