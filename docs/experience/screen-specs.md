# Screen specifications & information architecture

Visual mocks: [mock directory](../../mocks/index.html) — use-case pages own M-xx frames; journey pages hold step storyboards M-35–M-90. Shared local styles: `mocks/mock.css`. Interaction details: [interaction-spec.md](interaction-spec.md); visual: [design-system.md](../foundations/visual/design-system.md); controls: [content-controls.md](content-controls.md); onboarding: [onboarding.md](onboarding.md); research: [experience research](research/README.md).

---

## Information architecture

```mermaid
flowchart LR
    Start[App launch] --> Conn{Backend connected?}
    Conn -- no --> Connect[S-01 Connect to reader]
    Conn -- yes --> Signed{Signed in?}
    Connect --> SignIn[S-01 Backend sign-in:<br/>redirect · credentials · none]
    Signed -- no --> SignIn
    Signed -- yes --> S03[S-03 Feed]
    SignIn -- yes --> S03
    SignIn -- error --> S01B[S-01 Sign-in error state]

    S03 <--> S23[S-23 Later]
    S03 <--> S04[S-04 Favourites]
    S23 --> S06[S-06 Reader]
    S03 --> S06[S-06 Reader]
    S04 --> S06
    S05 --> S06
    S03 --> S09[S-09 Account menu / Sign out]
    S09 --> S05[S-05 Dismissed]
    S03 --> S19[S-19 Feed controls]
    S19 --> S20[S-20 Source controls]
    S03 --> S21[S-21 Source view]
    S04 --> S21
    S05 --> S21
    S06 --> S21
    S19 --> S21
    S21 --> S20
    Any[Any screen] -.-> S02[S-02 Session expired dialog]
```

**Primary navigation:** Feed · Later · Favourites (three-item bottom nav mobile; left/top nav desktop). **Dismissed** is a secondary page opened from Account → **Dismissed articles**.
**Global actions in list top bar:** Show read · Feed controls · Refresh (Feed/Source only) · Account; Read later bookmark and Star in Reader.
**Version 0 has no Add feed/onboarding screens.** S-10–S-15, S-17–S-18 retained below as **Post-Version 0 deferred** (mocks M-12–M-15/M-19–M-20 deferred).
**Reader and Source** are pushed screens; Back preserves origin state (deferred Add feed/onboarding too). **Dismissed** is a pushed secondary page with compact Back; bottom nav shows origin tab selected.

---

## Shared components

### List page shell (S-03, S-23, S-04, S-05, S-21)

```
┌──────────────────────────────────────────┐
│ 9:41                                  •  │
│ ┌──────────────────────────────────────┐ │
│ │ [Back] Feed [↻] [◉ Show read] [⚙] [○]│ │
│ └──────────────────────────────────────┘ │
│                                          │
│  ┌────────────────────────────────────┐  │
│  │ Source · 2h ago              [☆] ⋯ │  │
│  │ Article title up to 3 lines        │  │
│  │ Optional 2-line excerpt...         │  │
│  │ ▬▬▬▬▬▬▬▭▭▭▭▭                      │  │
│  │ In progress · 6 min · 1.2k words   │  │
│  └────────────────────────────────────┘  │
│  ...                                     │
│ ┌──────────────────────────────────────┐ │
│ │ Feed    Later    Favourites    Dismissed│ │
│ └──────────────────────────────────────┘ │
└──────────────────────────────────────────┘
```

- **Top bar:** page title; Back+source in Source view; Show read; Refresh (Feed/Source only); Feed controls (sliders; Feed/Later/Favourites); Account avatar. No Add feed button/`+` Version 0.
- **Card content:** shared card; source/time; reading metadata iff available in the reading footer; title max 3 lines; optional 2-line excerpt; star; overflow: Read later, Star/Unstar, Dismiss, reading actions by state (unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only).
- **Snackbar** above nav: message + Undo; live region.
- **New articles pill** below top bar only after explicit refresh while scrolled; text only/no number.
- **Pull-to-refresh** at Feed/Source list top on touch/pen: indicator behind dragging content reads Pull to refresh → Release to refresh → Refreshing…; top-bar Refresh remains visible.
- **Back to top** floating labelled button lower right after scrolling about three screens; stationary, hides near top, moves above an active snackbar, focuses the named list region visibly.
- **Refresh arrival motion** fewer than a screenful of new cards fade/settle in while existing cards shift smoothly over the standard motion duration; a screenful or more crossfade the list; reduced motion instant.
- **Offline/refresh banner** below top bar; offline automatic + sync promise; refresh-failure has Try again and also appears when some sources fail while successful updates apply.
- **Refresh status** transient ("Refreshing…", "Up to date") below top bar/live region; no counts/timestamps; partial source failure shows the refresh-failure banner instead of "Up to date".
- **Empty/error/loading states** replace list; top bar/nav stay.
- **Swipe underlay** icon+label via translation; see interaction spec.

### Buttons & labels
Icon-only buttons labelled/tooltips; primary filled (Sign in, Refresh, Try again), secondary subtle/outlined; destructive dialogs labelled explicitly ("Sign out", "Unsubscribe").

---

## S-01 — Connect to reader & sign in

Purpose: connect to a reader backend, switch between saved accounts, or remove an account, and complete its sign-in method with clear recovery. Backend-directed: redirect, credentials, or none; no backend-specific auth UI. Mocks: M-01, M-92–M-94, M-109, M-164–M-168; Remove account dialog in M-107.

| State | Layout & content |
| --- | --- |
| Saved accounts (signed out / switch) | "Choose an account"; saved account rows show identity, service representation + backend · server when applicable (Version 0: `FreshRSS (GReader) · server`, `FreshRSS (extension) · server`, or `On this device` for a local user), and a quiet "Sign in needed" status when saved access is missing; tapping an account with saved access restores/activates it locally (validating/renewing online when available; offline/network/timeout/inconclusive validation activates it with cached content + offline indicator and no sign-in flow), while one needing sign-in (missing saved access, genuine rejection/expiry, or interactive sign-in/redirect/MFA) opens its sign-in form with connection/identity prefilled; selecting shows "Signing in…" in the row footer without shifting card layout while online validation/sign-in runs; current account marked Current when opened from Switch account; **Add another account** opens Connect; per-account **Remove** opens confirmation; no private content or counts before that account's session is restored or authentication completes; previous account data stays hidden/isolated and offline switching deletes no credentials/data. Saved-account/storage rules: [Auth](../foundations/technical/design/auth.md#saved-accounts-and-account-actions). |
| Connect (no saved accounts / adding account) | Centred mark/name; "Connect to your reader"; copy "Choose your reader service."; **Service** selector with Version 0 choices `FreshRSS (GReader)` (GReader backend), `FreshRSS (extension)` (FreshRSS extension backend), and `On this device` (fully local backend) — other representations added only after tested; starts unselected with disabled placeholder "Select a service"; until a service is selected, data-location help and **Server address** stay hidden and **Continue** is disabled; selecting a service shows its data-location help: FreshRSS (GReader) mixed help "Feeds, articles, and read state stay on your server. Reading progress, read later, dismissed articles, and settings stay on this device and can be exported. Works without FreshRSS extensions."; FreshRSS (extension) all-server help "Everything is stored on your server." (FreshRSS (extension) requires both FreshRSS extensions: ClientAuth and `xExtension-CalmColumn`, which implements the pre-release v1 read-only API (paginated sources, view-filtered sparse summaries, delta sync, conditional reads, refresh) while full server-side state/preferences remain deferred); local all-local help "Everything is stored locally on this device."; **Server address** field only for services that use one (FreshRSS: "https://…"; helper "The address you use to open your reader."; `https://` optional; scheme-less addresses use HTTPS and plain HTTP requires an explicit `http://`); **Continue** requires a selected service and, when required, a non-empty trimmed server address; returning via Change server or a contextual reopen keeps the selected service and address prefilled; back returns to saved accounts when opened from there |
| Checking / no authentication | Brief "Connecting…"; for no-auth backends opens Feed directly with no form; backend still scopes the user |
| Redirecting | Centred mark/name; "Signing you in…"; "Taking you to your reader's sign-in. You'll come straight back here."; subtle non-blocking progress; no fields; visible **Open browser** (primary) reopens the same pending handoff in the system browser without starting a new attempt or replacing state, and **Cancel** (ghost) cancels the pending attempt and returns to the previous Connect/accounts state (or Feed when a late exchange completes; same as system Back); actions stay visible while waiting without shifting layout; a resumed wait after restart waits for the callback without automatically reopening the browser; explicit in-app cancellation (Cancel, system Back, or leaving `/redirect`) returns quietly to the previous Connect/accounts state and ignores later stale callbacks. Returning from an external sign-in failure—including a callback after the attempt expired or was lost—shows the Sign-in not completed error state below instead of silently discarding the callback; callbacks arriving while a reader is already signed in are ignored. Used for FreshRSS Form/HTTP/OIDC sign-in, which opens FreshRSS's login page or the identity provider (M-01). |
| Credentials | "Sign in to your reader"; headline copy from provider option help when supplied (generic fallback otherwise), plus provider-supplied credential labels and plain-language help, optionally tailored by the selected service representation; Version 0 FreshRSS (GReader): username + API password with FreshRSS API password help, password show/hide, password-manager-friendly, back "Change server"; local backend: single Username field with copy "Enter a username. New usernames create a local user on this device.", no password field, back "Back" (M-165); primary **Sign in**; no separate sign-up or password reset in app |
| Server unreachable | "Couldn't reach your reader"; "Check the server address and your connection, then try again."; **Try again**; **Change server** returns to Connect preserving the selected service and address; optional details disclosure. Applies to Connect or interactive sign-in; a saved account with stored access restores offline with cached content + offline indicator instead |
| Local network access missing (Android 17+) | Checked and requested lazily when connecting or submitting a server-backed FreshRSS service (any server address, including ordinary DNS hostnames that resolve to LAN addresses); never requested at launch or for `On this device`; denial still attempts the connection. If the connection fails with a network/unreachable error while `ACCESS_LOCAL_NETWORK` is missing: "Couldn't reach your reader"; "Check the server address and your connection. If your reader is on your local network, allow local network access for CalmColumn." with **Allow local network** (re-requests when Android can prompt again; granting retries the connection) or "…allow local network access for CalmColumn in settings." with **Open settings** (opens app details → Nearby devices) when Android cannot prompt again; **Try again** and **Change server** remain available (M-167, M-168) |
| Invalid credentials | "That username or password didn't work."; "Check your details and try again."; entered username and password kept, password masked; **Try again**; error replaces the last credential field's helper in place |
| Cancelled/denied or external redirect failed | "Sign-in wasn't completed"; "You can try again whenever you're ready."; primary **Try again**; secondary **Change server** when retry context is known (otherwise **Try again** returns to Connect). Shown for a denied/error callback, exchange/network failure, or returning by deep link after the pending redirect attempt expired or was lost; explicit in-app Cancel/system Back/leaving `/redirect`, or a callback arriving while a reader is already signed in, stays quiet and never opens this state. |
| Missing server extension | "FreshRSS extension needed" or "FreshRSS sign-in extension needed"; explains which FreshRSS extension to install and enable (early check before sign-in), with **Try again**; no private content |
| Account not authorised | "Access isn't set up for this account"; "Your sign-in worked, but this account isn't enabled for this reader. Contact your administrator to get access."; **Try again**; **Sign out** |
| Signed out | "You're signed out"; saved accounts view when saved accounts exist (choose an account or add another), otherwise Connect; no private content |
| Remove account confirmation | Dialog "Remove account?"; "Your saved sign-in, local articles, settings, reader state, and connection for this account will be removed from this device. Other accounts stay. This can't be undone." If pending unsynced changes exist, explains they will be discarded; **Cancel** (safe default) / **Remove account** destructive; no forced block |

Behavior: no backend connection or active session auto-redirects into Feed; returning from sign-out/cancel offers saved accounts/Connect/Sign in; saved-account switching, storage, and offline restore behavior follow [Auth](../foundations/technical/design/auth.md#saved-accounts-and-account-actions), hiding previous account data and showing no private content before the target session is restored or authentication completes; saved accounts Back returns to the signed-in shell when present; system back dismisses dialogs and returns through saved accounts, Connect, and credentials steps; no account creation, user administration, or password reset/change for network backends; local username step signs in to an existing local user or creates one on the device (provisional, no password), with local users isolated per account. Redirect/credentials/none are the only auth UI modes; copy never assumes SSO or a credential type.

---

## S-02 — Session expired dialog

Overlay over preserved screen: silent re-authentication, offline-vs-expiry handling, and context preservation follow [Auth](../foundations/technical/design/auth.md#silent-re-authentication); the dialog appears only when the reader must re-authenticate (missing saved access, genuine backend rejection/expiry, or an interactive backend flow). Dialog: "Your session expired"; "Sign in again to continue where you left off."; **Sign in** → backend sign-in method (redirect or credentials) → preserved context; **Not now** closes (cached read-only; next sync prompts). Action-triggered expiry explains "Sign in again to save this change." Re-auth retries or confirms outcome. Focus trapped; Escape or Android Back = Not now; return focus. The re-auth modal traps focus; Escape or Android Back cancels back to this dialog. Mock: M-18.

---

## S-03 — Feed (main card list)

Purpose: calm newest-first menu of non-dismissed, non-deferred articles from included sources (Show read/First X applied); no unread counts.

Top bar: Feed · Refresh · Show read · Feed controls · Account. Bottom nav Feed selected.
Card content as shared; source/time; reading metadata in the reading footer iff available; title max 3 lines; optional 2-line excerpt; star; overflow: Read later, Star/Unstar, Dismiss, reading actions by state (unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only).
States:
- Initial load (no saved view): 4 skeleton cards + bars; pulls the initial snapshot once when none exists on device.
- Reopen/resume: restored exact with a 32px sliver of the previous card above the saved top card (about the last excerpt line); no skeleton/refresh.
- Populated Show read off/on.
- New items after explicit refresh at top: with fewer than a screenful of arrivals cards fade/settle and existing cards shift smoothly down; a screenful or more crossfade the list; reduced motion instant.
- New items after explicit refresh while scrolled: "New articles" pill.
- Scrolled about three screens deep: floating **Back to top** button lower right; pulls at list top show the refresh indicator and top-bar Refresh stays available.
- Empty — no sources: **"No sources yet"**; "Feeds available to your account will appear here after you refresh."; **Refresh** · **Feed controls**.
- Empty — all caught up: "You're all caught up"; "Nothing new right now. Take a break, or look back at what you've read."; **Show read**.
- Empty — Show read on/no cards: "No articles yet"; "When your feeds publish something, it will show up here."; **Refresh**.
- Empty — no sources included: "No sources are included in Feed"; "Turn a source back on in Feed controls to see its articles here."; **Open Feed controls**.
- Empty — waiting first articles: "Your feed is ready"; "Nothing has arrived yet. New articles will show up here after you refresh."; **Refresh** · View Feed controls.
- Error no cache: "Couldn't load your feed." / "Check your connection and try again." / **Try again**; retries the initial load, or the refresh when an initial snapshot has no visible cards.
- Error with cache: inline banner "Couldn't refresh. Showing saved articles." + Try again; also shown for partial source failure while successful updates apply; never "Up to date" when any source fails.
- Offline: banner full copy; cached cards; offline/rollback announcements; no per-item pending marker.
- Refresh loading/result: as interaction spec.

Interactions: source name/favicon → Source view; swipes as specified; star toggle; overflow; Show read; sliders → Feed controls; avatar → Account; Refresh explicit/empty-state; pull-to-refresh at top on touch/pen; Back to top after scrolling about three screens. No Add feed entry Version 0.
Mocks: M-02 default; M-03/M-04 swipes; M-05 dismiss+toast; M-06 Show read on; M-16/M-17/M-18 empty/offline/expired; M-34 no sources; M-21 Feed controls; M-24 dark; M-27 first-list hint; M-30 in-progress; M-31 card metadata.

---

## S-04 — Favourites

Purpose: library of starred non-dismissed articles; same shell.

Top bar: title Favourites; Show read default on; Feed controls; Account; no Refresh/Add feed. Bottom nav Favourites selected.
Content: starred non-dismissed newest-first; read dimmed + Read marker; in-progress line; deferred remain visible.
Swipe left Dismiss (leaves with Undo; hidden everywhere active); right Read later/Remove from Later (stays in Favourites, toggles Later); visible star toggles unstar (leaves with **"Removed from favourites · Undo"**); unstar preserves reading/progress/defer/dismiss.
Empty: **"No favourites yet"** / "Tap the star on any card to keep something here." / **Go to Feed**. Loading/error/offline as Feed.
Mock: M-07.

---

## S-05 — Dismissed

Purpose: only place dismissed cards appear; review/restore.

Entry: Account menu → **Dismissed articles** (top row). Top bar: compact Back + title Dismissed; Show read default on; Account (no Refresh/Feed controls). Bottom nav shows origin tab selected; Back returns to the previous list preserving scroll/state.
Content: dismissed cards newest-dismissed-first; same card layout; reading state/progress/bookmark/star remain; no repeated Dismissed label (page title and Restore convey context).
Actions: left swipe Restore (underlay icon+"Restore", leaves with "Restored · Undo"); right swipe Read later/Remove from Later (stays); overflow Read later/Star/Restore/reading actions by state (unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only); explicit Restore button/menu always; card tap Reader; visible star toggles.
Empty: **"Nothing dismissed"** / "Swipe left on a card you don't want to see again. You can always find it here." / **Go to Feed**. Loading/error/offline as Feed; no bulk clear.
Mock: M-08; entry in M-91.

---

## S-23 — Later

Purpose: home for saved-for-later + in-progress long reads; two sections, no counts/pressure.

Entry: Later bottom-nav tab (one of three: Feed · Later · Favourites). Top bar: title Later; Show read default on; Feed controls; Account; no Refresh.
Sections:
- **Read later** — explicitly deferred non-dismissed (unread/in-progress/read), newest saved first; stays until removed even after read.
- **In progress** — started-unfinished non-dismissed not deferred, most recently read first; also remains Feed where eligible.
No duplicate; empty sections hidden; both empty → empty state. Same cards incl progress line/Read marker.
Actions: tap Reader; left swipe Dismiss (Undo); right swipe Read later/Remove from Later (Read later removes "Removed from Later · Undo"; In progress saves "Saved to Later · Undo"); overflow all actions; visible star; no Refresh/counts/percentages.
States: skeleton/restore; section combinations/empty; offline cached/queue; error as Feed; Show read off hides read in both sections.
Empty: **"Nothing in Later yet"** / "Open an article to start it, or swipe right on a card to save it for later." / **Go to Feed**.
Accessibility: real headings "Read later"/"In progress"; progress without percentages; overflow/bookmark equivalents; no counts.
Mocks: M-28 Later; M-29 Reader progress/resume.

---

## S-06 — Article Reader

Purpose: comfortable reading with quiet state controls.

```
┌──────────────────────────────────────────┐
│ 9:41                                  •  │
│ ┌──────────────────────────────────────┐ │
│ │ [←]             [🔖] [☆]      [⋯]   │ │
│ └──────────────────────────────────────┘ │
│  Field Notes · 12 Mar 2026 · 6 min · 1.2k w│
│  The quiet architecture of reading       │
│  ─────────────────────────────────────   │
│  Article body in comfortable measure...  │
│  Open original ↗                         │
└──────────────────────────────────────────┘
```

- Top bar: Back; Read later bookmark; Star; More `⋯`.
- Meta: source; exact localised publication date/time; estimated reading time + word count when content available.
- Title prominent content face; body readable (measure ~50–75 chars, max 80), responsive images, scrollable code, styled quotes/lists/tables/figures, safe links; read-only.
- Progress: slim quiet indicator for in-progress; reopen restores position with clear indicator; no percentage/timer/time-left.
- Open original secondary link outside app (bottom and/or meta).
- More: Contents (multi-heading), reading actions by state (unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only), Dismiss, Open original.
- Outline/footnotes: Contents quiet headings sheet; selection scrolls/marks current; footnote/endnote opens readable note view or jumps with clear return-to-position/Back; accessible.
- States: loading skeleton if uncached; loaded (unread top stays until first user-driven scroll; in-progress restores; read opens top); end/content-fits marks read (no celebration); offline cached normal (slim offline chip/note if opened offline); unavailable metadata + "This article isn't available offline. Try again when you're connected." + Retry/Open original; error "This article couldn't be loaded." + Retry/Open original.
- Back: returns preserving list/scroll/toggle/position; in-progress remains with line; read card remains read-styled in place until next explicit refresh; origin Later/Favourites/Dismissed/Source preserved.
- Reading state per interaction spec; Reading settings from Account S-24 with live preview; immersive toggles chrome on tap (not scroll; Escape/keyboard reveal).
- Metadata quiet; bookmark toggles Read later/Remove from Later preserving other states; from Feed return removes Feed card with "Saved to Later · Undo"; dismiss from Reader closes to list + Undo no reopen.
Mocks: M-09 light; M-25 dark; M-29 progress/resume; M-33 Contents.

---

## S-09 — Account menu & sign-out confirmation

Purpose: minimal account/identity; no settings bloat Version 0.

Trigger: avatar/initial. Menu:
- Read-only signed-in account: name and service representation + backend · server when applicable (Version 0: `FreshRSS (GReader) · server`, `FreshRSS (extension) · server`, or `On this device` for a local user), matching saved-account rows.
- **Switch account** → saved accounts view (S-01); current account marked Current; opens saved accounts list / Add another account / per-account Remove.
- **Dismissed articles** → S-05 (top row; Dismissed is not a bottom-nav tab).
- **Appearance:** System (default)/Light/Dark ([design-system.md](../foundations/visual/design-system.md)).
- **Reading settings** → S-24.
- Quiet note *"Preferences are saved on this device."* if server prefs unavailable.
- **Help** — gestures, progress, Read later, Reading settings/immersive, Refresh (`r`), shortcuts; also `?` desktop.
- **Sign out** destructive.
Sign-out dialog: "Sign out?"; "Your saved sign-in will be removed from this device. Your cached articles, settings, and reader state stay on this device and stay hidden until you sign in again." If pending changes: *"These changes haven't synced yet. They'll stay on this device and sync after you sign in again."* + explicit scrollable list grouped by type naming affected article/preference (e.g. "Reading progress · The quiet architecture of a reading room", "Read later · Small sites, long memories", "Favourite · …", "Dismissed · …", "Feed controls · Newest per feed"); no counts/badges; **Keep me signed in** (safe default) / **Sign out anyway**. No forced block. Else Cancel/Sign out. Behavior F-02/AUTH-05/06 and [Auth](../foundations/technical/design/auth.md#sign-out); backend signs user out where supported; loading/error if backend sign-out fails (still remove saved sign-in and active connection, keep local data hidden, + explain). Settings stay in Account Version 0; future swipe/feeds later. Mock: M-91.

---

## S-10 — Add feed: address entry (Post-Version 0 — deferred)

> **Deferred Post-Version 0.** Version 0 no Add feed entry points.

Purpose: lowest-friction subscription start. Entry (Post-Version 0): Feed controls → Your sources → Add a feed; empty states; onboarding.
Presentation: full-screen page/sheet mobile ("Add a feed", Close/Back); centred modal/page desktop.
Content: heading "Add a feed"; helper "Paste a website address and we'll look for its feed, or paste the feed address directly."; field "Website or feed address" placeholder `example.com/feed`, URL input, no autocapitalise/autocorrect, autofocus, typed/pasted; optional user-initiated inline Paste suggestion; primary **Continue** disabled empty/loading "Looking for a feed…" + cancel; secondary Cancel/Close.
Validation: empty disabled; malformed inline "That doesn't look like a web address."; missing scheme accepted/normalised. Discovery → S-11 multiple/S-12 one; errors here/inline (F-11). Dirty close → "Discard this feed?" [Keep editing] [Discard]. Accessibility heading/field/error/focus/Enter.
Mock: M-12.

## S-11 — Add feed: choose a feed

Header Back + "Choose a feed" (or title "We found more than one feed" in content). Intro "We found more than one feed on this site. Choose the one you want to follow." Single-select rows: feed title prominent; site/domain + short description/latest sample; tap → S-12; Back → S-10 address retained. Error loading candidates inline retry; empty impossible; progressive skeleton rows acceptable. Mock: none; M-12–15 cover flow.

## S-12 — Add feed: preview & details (Post-Version 0 — deferred)

Header Back + "Add a feed". Preview block: detected feed title; site address; feed address text (copy/open optional); description if provided; "Recent articles" 1–3 titles proving alive/correct.
Details: Feed name text input prefilled detected title, editable, empty falls back/detected/blocks empty. **No category picker in quick path** (dropped; categories/feed management OQ-20 later).
More options disclosure collapsed (chevron + "Defaults"/"Custom settings") → S-13/F-12 inline/section state.
Primary Add feed full-width bottom/right desktop; loading "Adding…" disabled/no double submit; secondary Back/Cancel; errors inline + banner near Add preserved; already subscribed replaces form with message/actions; dirty Back/Close confirm Discard [Keep editing] [Discard]; no edits Back returns S-10 URL/candidates. Accessibility labels/fields/disclosure aria-expanded/preview headings/errors announced.
Mock: M-13 (preview, no category).

## S-13 — Add feed: More options (advanced, long-term — Post-Version 0 deferred)

Purpose: full reader add-feed parity behind progressive disclosure, plain language, safe defaults.
Presentation: expanded under S-12 or pushed screen with sticky Add feed + section nav; mobile single column; desktop centred accordions. Header Back + "More options".
Sections collapsed by default with custom one-line summary:
1. **Feed details:** name, website/feed address, category (advanced; management OQ-20), visibility ("Show in your main feed" on/off or plain visibility levels), importance ("Mark as important" optional + helper).
2. **Access & fetching:** sign-in username/password (show-hide; "Some private feeds require sign-in"); Test access + inline result; timeout; verify SSL (on default; warning if off); user agent, cookies, custom headers/request data (Advanced request options helper/placeholders); feed type auto-detect default/standard/page/plain.
3. **Refresh & archiving:** mute/active (manual refresh still possible); interval default/custom; archive/purge policy default/custom retention with plain explanation.
4. **Content & cleanup:** fetch full article when truncated; article content CSS selector (monospace + helper + Preview sample); elements to remove selector (e.g. comments/ads); combine replace/before/after; retrieval conditions (only matching articles helper/search hint); per-feed fetch cookies/UA if different.
5. **Rules:** incoming article rules basics (keyword/title/author/condition builder) + action (mark read/star; more later; tag actions deferred) + "Preview matches" + "Apply to existing articles" (explicit confirmation); fuller faceted/feed-derived rule builder separate Post-Version 0 surface (CUR-12).
Footer sticky Add feed (Save changes editing); Reset all/section; Cancel/Back. Validation inline + compact summary, focus first error, values survive errors/session expiry; conditional fields; Test/Preview inline results never block saving valid settings; springboard/accessible accordions/error links/keyboard order/sticky footer safe-area.
Mock: M-14.

## S-14 — Add feed: success (Post-Version 0 — deferred)

First feed during onboarding → S-18 instead. Otherwise: success check; "Feed added"; feed title (no category detail); subtle "Your custom options were saved." if advanced set; primary **Done** (returns invoked screen usually Feed, scroll preserved); secondary **Add another** (S-10 URL cleared); no counts; failures stay S-12/S-13 with errors. Mock: M-15.

## S-15 — Feed management (Post-Version 0 — deferred)

Later placeholder: source list grouped by category with name/site/feed/status active(muted)/actions Edit, Unsubscribe; Edit opens S-12/S-13 prefilled/save confirm; Unsubscribe dialog "Unsubscribe from <feed>?" explains feed/articles removed active lists/cached copies, no undo except re-add, Cancel/Unsubscribe; add uses S-10–S-14; search/filter.

## S-16 — Settings (later)

Placeholder: future settings page with Account, Appearance, Reading settings S-24, Reading default Show read per page, Feed controls, Swipe actions F-16, Feeds S-15, Help; Version 0 keeps Account menu + sheets.

## S-17 — Onboarding: Welcome (Post-Version 0 — deferred)

Deferred with Add feed; Version 0 no Welcome. Purpose calm visual first screen → first feed, not carousel.
Layout: mark; primary **Add your first feed**; exit **Skip for now**.
Content: no headline or supporting copy; no form/theme/notification/account/signup/principle strip/Import (OPML deferred); gesture help waits cards. Motion gentle fade/reduced snap; mark aria-hidden. Accessibility primary focus/44px/AA/exit reachable. States default/out to Add feed/Import/Skip; offline/auth errors handled S-01/S-02/Add feed no dead end. Mock: M-19.

## S-18 — Onboarding: first-feed success (Post-Version 0 — deferred)

Purpose confirm first feed, no tutorial/hint/settings question.
Layout: check; **"Your first feed is in."**; feed title (fallback domain); **"New articles will appear in your Feed when you refresh."** (optional "It's already got something for you." if items exist); primary **Start reading** → Feed; secondary **Add another feed** → S-10 → S-18 new feed.
No gesture hint/tour/content-limit question; hint once first populated list; First X in Feed controls. Accessibility heading focus/clear labels/no timed motion/200% scroll. Edge: no articles → Feed "Your feed is ready" (no auto-refresh after the initial snapshot); hint appears when cards visible; offline confirmation remains; failed feed never reaches S-18. Mock: M-20. (Full flow/copy: [onboarding.md](onboarding.md).)

---

## S-19 — Feed controls sheet

Purpose: control Feed read visibility, per-source newest count, included sources, source controls, Reset; "How much from each feed?" lives here (not onboarding Post-Version 0).
Presentation: bottom sheet mobile (drag handle ~85% height scrollable), centred dialog/side panel desktop; traps focus/Escape returns to sliders.
Layout sections:
```
Feed controls                         ✕
Reading
Show read                  [switch]
Off hides finished articles. Unread and
in-progress articles stay visible.
Each feed
Newest per feed            First 5 ›
Limits how many of the newest eligible
articles each source adds to Feed.
Older articles stay unread and are
always available from the source.
Your sources
[ Find a source                       ]
Field Notes      Default (All)      ›
The Quiet Web    First 5 · Included ›
Common Room      Not in Feed        ›
Reset presentation settings
```
- **Reading:** Show read row mirrors top bar switch + helper.
- **Each feed:** Newest per feed value; opens single-choice All/First 1/3/5/10/Custom with descriptions; Custom numeric input "Articles per source" whole 1–100 error "Enter a whole number from 1 to 100, or choose All."; save valid; no counts.
- **Your sources:** search "Find a source" when long; rows source name + summary (`All · Included`, `First 5 · Included`, `Not in Feed`, `Default (All)`), tap S-20 Source controls (option open Source view); **no Add a feed row Version 0**; if no sources "No sources yet."
- **Reset presentation settings:** text action; confirm dialog per content-controls; resets Include + limits/overrides only; never reading/progress/later/star/dismiss/onboarding/gesture hint.
Behavior: immediate apply/persist; close updates Feed + optional "Feed limit updated"; save failure reverts + clear message; accessibility headings/roles/numeric validation/source buttons/no counts. Mocks: M-21 light, M-26 dark.

## S-20 — Source controls

Purpose: per-source Include, newest override, open Source view.
Presentation: bottom sheet/dialog; header source name + close.
Layout:
```
Field Notes                      ✕
Include in Feed          [switch]
When off, this source's articles won't
appear in Feed. They stay available in
Favourites, Later, and Source view.
Newest per feed
Use default (First 5)          ›
Applies to Feed only. Older articles
stay unread and are always available
here.
Open source view               ›
```
- Include in Feed switch default on; helper; immediate save; no counts.
- Newest per feed options Use default (<value>)/All/First 1/3/5/10/Custom; validation same S-19; override stored; Use default resets inheritance.
- Open source view closes sheet → S-21.
- Later: Mute updates; Unsubscribe (confirmation S-15).
- Accessibility focus trap/return; switch/radio semantics; helpers linked; no counts. Mock: M-22.

## S-21 — Source view

Purpose all non-dismissed eligible articles from source; capped/excluded reachable; entry to Source controls.
Layout: same list shell; compact top bar Back + source name; Refresh; Show read; sliders (Source controls); bottom nav origin selected.
```
[←] Field Notes  [↻] [○ Show read] [⚙]
Feed shows the newest 5 from this source.
You're seeing everything here.  [Change]
[ cards from source, newest first ]
```
Content: non-dismissed newest-first, **no First X cap**, Show read default off, same cards/actions; source name in card redundant but opens same view; deferred visible; empty "No articles from this source right now." + Show read if relevant.
Notes: active limit quiet inline *"Feed shows the newest 5 from this source. You're seeing everything here."* + **Change** → S-20; excluded *"Not included in Feed"* + **Include**; plain values no hidden counts.
Behavior: reading state/progress/resume; Refresh source applies controls; dismiss removes everywhere active + Undo; restore per eligibility (Later if deferred, Feed if eligible/not deferred, Favourites if starred); Back returns origin/scroll (Feed/Later/Favourites/Dismissed/Reader/Feed controls). Accessibility heading/notes actions/list semantics/focus returns source button. Mock: M-23.

## S-22 — Help

Purpose durable place for gestures/refresh/shortcuts; entry Account menu/`?`; sheet/dialog focus trap/return.
Content: gestures (left dismiss/Restore Dismissed; right read later/remove; tap read; star visible button; alternatives); reading progress states/resume/quiet line/end read/menu mark/word count metadata not countdown; Reading settings (presets, size, spacing, width, typeface, progress visibility, immersive tap-to-toggle; Contents/footnotes); Read later (bookmark/menu/right swipe; Later Read later; In progress stays Feed); Refresh (Feed/Source control, top-of-list pull on touch/pen, `r`; new articles only explicit); full desktop shortcuts. Accessibility real headings/lists, text-only works no motion, no counts/freshness.

## S-24 — Reading settings

Purpose comfortable accessible long-form reading with live preview; entry Account S-09 → Reading settings (future S-16 link); sheet/dialog focus/return.
Layout: live preview sample paragraph updating typeface/text size/line spacing/measure; presets Compact/Open/Relaxed (fine controls editable); Text size stepper/slider labelled/respects system scaling; Line spacing stepper/options WCAG text-spacing; Page width narrow/standard/wide default 50–75 chars; Reading font serif/sans/accessibility default serif direction final faces tested later; Show reading progress on default/off hides visual lines only (In progress/Later In progress/resume remain); Immersive reading Tap page to show/hide controls (default)/Off; Reset reading settings.
Behavior: immediate preview, saved/synced per user, Reader respects, no counts/stats/streaks/time-left, doesn't change content/reading state/feed layout. Accessibility keyboard/screen-reader labelled/announced preview/WCAG contrast/resize/reduced motion/no focus trap. Mock: M-32.
