# Requirements & acceptance criteria

Requirement IDs are referenced by flows and screen specs. Priorities: **P0** = Epoch 0 initial app; **P1** = deferred (Epoch 1 for now); **P2** = future idea. See [Roadmap](roadmap.md); Epoch 1 items may move to later epochs.

Screen IDs (`S-xx`) and flow IDs (`F-xx`) are defined in [Screen specifications](experience/screen-specs.md) and [User flows](use-cases/README.md). Visual-system requirements (`VIS-xx`) are defined in [Visual design system](foundations/visual/design-system.md).

---

## Sign-in & session

| ID | Priority | Requirement |
| --- | --- | --- |
| AUTH-01 | P0 | Access uses the backend's sign-in. For the FreshRSS-first release this is the organisation's single sign-on; the app contains no account creation, password, or account-administration screens. Every backend has users from the start; sign-in and user-switching UX for future local and self-hosted backends will be designed when those backends are in scope. |
| AUTH-02 | P0 | On first visit with no session, the app shows a brief "Signing you in…" state and redirects to the identity provider. After success, the reader lands on the Feed (or the page they originally requested). If already signed in, the app opens directly to the Feed. |
| AUTH-03 | P0 | If sign-in is cancelled, denied, or the account is not authorised for the reader, the app shows a plain-language explanation with the next step (try again / contact administrator), not a raw error. |
| AUTH-04 | P0 | If the session expires while using the app, the user is asked to sign in again in place. The current page, open article, scroll position, and any unsaved form input are preserved where possible. |
| AUTH-05 | P0 | Sign-out is available from the account menu behind a confirmation explaining that cached content on this device will be removed. After sign-out the app returns to the signed-out state and the identity provider signs the user out. |
| AUTH-08 | P0 | If queued changes have not synced when the reader chooses Sign out, the confirmation explicitly lists what has not synced (grouped by change type with affected article or preference names; no unread counts or numeric badges; scrollable if long) and offers **Keep me signed in** or **Sign out anyway**. Sign out anyway discards queued changes and clears local cache; no silent loss and no forced block. |
| AUTH-06 | P0 | On a shared device, signing out clears cached articles and app state so the next person cannot see the previous user's content. |
| AUTH-07 | P0 | Launching the app offline with a previously valid session shows cached content with an offline indicator. If the session cannot be validated once online, the normal session-expired flow (AUTH-04) applies. |

**Acceptance criteria (AUTH-02, AUTH-04, AUTH-05):**

- Given an unauthenticated user, when they open the app, then they see the redirecting state and are taken to the identity provider without seeing Feed content.
- Given an authenticated user whose session expires while reading an article, when they sign in again, then the same article and scroll position are still open.
- Given a signed-in user choosing Sign out, when they confirm, then cached cards and images are no longer visible without signing in again.

---

## Feed & card list

| ID | Priority | Requirement |
| --- | --- | --- |
| FEED-01 | P0 | No unread counts appear anywhere in the app: not on navigation, page headers, cards, reader, browser/app icon, or messages. No unread-count API value is displayed. |
| FEED-02 | P0 | The Feed shows non-dismissed articles from all subscribed sources, newest first, in a single calm list. No algorithmic ranking, personalised score, or re-ordering by source. |
| FEED-03 | P0 | Each list page provides a **Show read** toggle. When off, finished/read cards are hidden while **unread and in-progress** cards stay visible; when on, read cards are included, dimmed, with the Read marker. The toggle takes effect immediately without a full-page reload and its state is remembered for that page. Dismissed cards are never affected by this toggle and never appear outside the Dismissed page. Defaults: Feed and Source view = off; Later, Favourites, and Dismissed = on. |
| FEED-04 | P0 | A card shows: source feed name (and optional icon), publication time, title, optional short excerpt, reading/read-later state, the star button, and an overflow action menu. It never shows unread counts or any numeric badge. In-progress cards show a quiet progress indicator; menus include Read later/Remove from Later, Star/Unstar, Dismiss/Restore, and Mark read/unread as applicable. |
| FEED-05 | P0 | Unread, in-progress, and read cards are distinguishable without colour alone: unread titles use full contrast and normal weight; in-progress cards keep full contrast, show a quiet progress line and an accessible "In progress" state; read cards are visibly muted and carry a subtle "Read" indicator/check. The read style must remain legible. No percentages, timers, or numeric progress appear. |
| FEED-06 | P0 | Initial load with no saved Feed view uses skeleton cards, not a blocking spinner. If a saved Feed view exists, it is restored immediately with no refresh. |
| FEED-07 | P0 | Lists load progressively while scrolling. A visible retry/error state replaces a silently failed list. Empty states explain what is empty and offer a relevant next action. |
| FEED-08 | P0 | Refreshing is explicit and manual, available only on Feed and Source view (lists where new items can arrive): a visible Refresh control in the list top bar (accessible label "Refresh articles"), pull-to-refresh as an optional touch shortcut, keyboard shortcut `r` on desktop, and contextual Refresh actions in empty states. Later, Favourites, and Dismissed offer no refresh. There is no automatic content refresh on launch, resume, reconnect, or in the background. While refreshing, existing cards stay, the control shows a busy state, and a polite live region announces "Refreshing…". An explicit refresh fetches new articles and applies current content controls; if new cards arrive while scrolled down, keep position and show a text-only "New articles" indicator (no number) that scrolls to the top when tapped; at the top, new cards settle in calmly. Zero-result completion shows a transient "Up to date" status; errors show "Couldn't refresh. Showing saved articles." with Try again. Transient action-result status is allowed; ambient freshness cues and timestamps are not. |
| FEED-09 | P0 | Scroll position is preserved when opening an article and returning, switching tabs, or toggling Show read where possible (the card being read stays anchored). |
| FEED-10 | P0 | Opening or resuming the app restores the last Feed view exactly as left — same cards, order, filters, scroll position, and card states — with no automatic refresh, insertion, removal, or reordering. State changes from another device may reconcile quietly but never fetch or insert new content. No freshness cue is shown. |
| FEED-11 | P0 | No automation over the reader's feed or attention: the app never decides on its own to refresh, notify, rank, hide, remove, reorder, mark, or alter content or attention. Every change comes from an explicit reader action or a deterministic consequence of one. State and preference sync, offline queued-action replay, OS-following System theme, and scroll-based loading are infrastructure and never make autonomous feed/attention decisions. |

**Acceptance criteria (FEED-01, FEED-03, FEED-07):**

- Given a list with 10 unread and 4 read non-dismissed articles, no number "10" or "14" appears in the app.
- Given Show read is off on Feed, when the user toggles it on, then read cards appear dimmed in chronological position without losing scroll position; toggling off hides them again while unread and in-progress cards stay. On Later, Favourites, and Dismissed, Show read defaults to on.
- Given the list cannot load, when loading fails, then the user sees an error message with a Try again action and previously loaded cached cards if any.
- Given the reader leaves the app with a Feed view, when they reopen it, then the same cards, order, filters, scroll position, and states appear with no automatic refresh.
- Given the Feed has no saved view on initial load, when it loads, then skeleton cards appear instead of a blocking spinner.

**Default Show read behavior (OQ-02 resolved):**

- Feed and Source view: **off** (hide finished/read by default; unread and in-progress stay).
- Later, Favourites, and Dismissed: **on** (show all by default).
- The toggle is visible in the top bar of every list page and its state is remembered per page.

---

## Card gestures & actions

| ID | Priority | Requirement |
| --- | --- | --- |
| GEST-01 | P0 | On touch screens, cards support horizontal swipe gestures. Default mapping: swipe left = Dismiss (or Restore on the Dismissed page); swipe right = Read later / Remove from Later. In right-to-left layouts, the visual directions mirror while the actions stay in the same logical slots. Star/Unstar is not a default swipe action. |
| GEST-02 | P0 | A swipe begins only after horizontal movement clearly dominates vertical movement. Once started, the card follows the finger horizontally; vertical scrolling takes over if the gesture was vertical. Only one card can be mid-swipe at a time. |
| GEST-03 | P0 | While swiping, a monochrome action underlay with both an icon and a text label is revealed. Releasing before the threshold returns the card to rest with no state change. Releasing past the threshold commits the action with a short, calm animation and optional haptic signal. |
| GEST-04 | P0 | Every swipe action has at least one non-gesture equivalent: the card overflow menu (Read later/Remove from Later, Dismiss/Restore, Star/Unstar, Mark read/unread), visible star button, and on desktop hover/focus action buttons plus keyboard shortcuts. |
| GEST-05 | P0 | Gestures respect reduced-motion preferences: movement is shortened or replaced with a simple fade/instant state change, while the action stays clear. |
| GEST-06 | P1 | Swipe actions are built on two action slots (leading/trailing or left/right) whose assigned actions can become configurable in a future settings screen without changing card behavior. |

**Acceptance criteria (GEST-02, GEST-03):**

- Given a card at rest, when the user scrolls vertically starting on the card, then no swipe action triggers and the list scrolls normally.
- Given the user drags a card left past the threshold, when they release, then the Dismiss action commits and the card collapses out with undo available.
- Given the user drags a card left below the threshold, when they release, then the card springs back and nothing changes.

---

## Dismissed state

| ID | Priority | Requirement |
| --- | --- | --- |
| DIS-01 | P0 | Dismissing marks the article as dismissed without changing its reading state, reading progress, read-later state, or starred state. It can be triggered by swipe left on Feed, Later, Favourites, or Source views, by the card's overflow menu, or from the Reader menu. |
| DIS-02 | P0 | On dismissal, the card is removed from the current active list with a short animation and an **Undo** snackbar appears for about 6 seconds. Undo restores the card in its previous position and with its previous state. |
| DIS-03 | P0 | Dismissed articles never appear in Feed, Later, Favourites, Source views, or any other active list. The Dismissed page is the only place dismissed cards are shown. |
| DIS-04 | P0 | Dismissal is durable: it survives refresh, app restart, reinstall/sign-in on another device, and updates or re-publication of the article. Dismissed cards never resurface later in active lists. |
| DIS-05 | P0 | If dismissal fails (for example, offline or a server error), the card returns with a clear message and the action can be retried. If offline, the action applies locally and is queued; the offline banner explains changes sync when back online (no per-item pending marker), and a failed queued action rolls back with message + Try again. |
| DIS-06 | P0 | When the user dismisses from inside the Reader, the Reader closes back to the previous list, the card is removed there, and the same Undo toast is shown. Undo restores the card without reopening the Reader. |
| DIS-07 | P0 | The Dismissed page shows all dismissed cards (subject to Show read), newest dismissed first, using the same card layout and actions, including progress/read state. Dismissed cards can be starred/unstarred and read-later/un-deferred there. |
| DIS-08 | P0 | Restoring a dismissed card removes its dismissed state. The card returns to Feed on the next explicit refresh if it is eligible under the current controls (included source, Show read, not deferred, within First X), to Later if it is deferred, to Favourites if it is starred, and is always available in Source view. Its previous reading state, progress, defer state, and star state are unchanged. |
| DIS-09 | P0 | Restoring is available from the Dismissed page via a Restore button/menu and via the contextual swipe action. After restoring, a short **Undo** snackbar (or equivalent) lets the user re-dismiss immediately. |
| DIS-10 | P1 | On the Dismissed page, the left swipe slot changes contextually from Dismiss to Restore. |

**Acceptance criteria (DIS-01, DIS-03, DIS-08):**

- Given an unread, starred card in Feed, when the user swipes left to dismiss, then the card disappears from Feed and from Favourites, and it appears on Dismissed still unread and starred.
- Given a dismissed card on Dismissed, when the user restores it, then it appears in Feed if unread/in progress (or if Show read is on when read) and not deferred, in Later if deferred, and in Favourites because it is starred, with all states preserved.
- Given a dismissed article whose publisher later edits it, when the feed refreshes, then the article does not reappear in Feed.

---

## Favourites

| ID | Priority | Requirement |
| --- | --- | --- |
| FAV-01 | P0 | A visible star button (and card overflow/Reader star) toggles the starred state. Swipe right is reserved for Read later/Remove from Later. Starring gives immediate visual feedback; failures roll back the icon and show a brief message. |
| FAV-02 | P0 | Favourites is a card list page showing all starred, non-dismissed articles, newest first, using the same card shell and controls as Feed. Show read defaults to on there; in-progress/read/deferred items preserve their states and progress indicators. |
| FAV-03 | P0 | Unstarring from Favourites removes the card with an Undo snackbar. Unstarring from Feed or Other lists leaves the card in place and updates its star icon. |
| FAV-04 | P0 | Dismissing a starred card hides it from Favourites as well; its starred, reading, progress, and defer states are kept and shown on the Dismissed page. Restoring returns it to Favourites (and Later if deferred). |
| FAV-05 | P0 | Starred state is durable and shared across sessions and devices. |

---

## Reader

| ID | Priority | Requirement |
| --- | --- | --- |
| READ-01 | P0 | Tapping a card opens the Article Reader. Opening an unread article stays unread at the top until the reader makes a first meaningful scroll (about one viewport into the article), which moves it to **in progress**; if the entire article fits without scrolling, it marks read. Opening an in-progress article resumes at the saved reading position with a quiet progress indicator. The reader shows title, source feed, publication time, word count/reading time when available, article content, and an Open original action. |
| READ-02 | P0 | Reader header actions: Back, Read later/Remove from Later bookmark, Star/Unstar, and a More menu containing Mark as read/unread, Dismiss, and Open original. Opening the original happens outside the app. |
| READ-03 | P0 | Going back returns to the same list, page state, and scroll position. An in-progress card stays visibly in place with its quiet progress line; a card that became read stays visibly in place (dimmed) until the next explicit refresh, even if Show read is off. It must not vanish from under the reader's eye. |
| READ-04 | P0 | Mark as read and Mark as unread are available from Reader More and card overflow as applicable. Mark as unread resets the article to unread, clears saved progress, restores the unread style, and includes it on the next explicit refresh even when Show read is off. |
| READ-05 | P0 | If content is unavailable (offline/not cached), the reader still opens with whatever metadata/content is cached, explains what is missing, and offers Open original or Retry. Reading state still updates. |
| READ-06 | P0 | Opening and closing an article from Later, Favourites, Dismissed, or Source view returns to that page, preserving its toggle and scroll state. |
| READ-07 | P0 | Reading position is remembered per article once it becomes in progress and is durable per user (synced when backend state sync is available). A first meaningful scroll (about one viewport) starts in-progress tracking; reaching the end of the article, or content fitting on screen without scrolling, marks it read; manual Mark as read/unread is always available. In-progress cards show a quiet thin progress line; Reader shows a calm progress indicator and restores the saved position. No percentages, timers, reminders, streaks, rankings, or engagement uses of progress. Store underlying reading signals separately from the detection heuristic (e.g., last opened/read timestamp, progress position/tracker, current state, completion/override source) so detection can be recalibrated without losing state; these are not analytics. |
| READ-08 | P0 | Reading state and progress update optimistically and queue offline with other actions. Opening an article offline stays unread until a meaningful scroll moves it to in progress; finishing marks read when the end is reached. Failures roll back the affected state and show a brief message. |
| READ-09 | P0 | Word count and estimated reading time appear as quiet reading metadata on cards (compact, when content is available and space permits; source name truncates first) and in Reader metadata. Formats may be compact on cards (e.g., "6 min · 1.2k words") and exact in Reader. They are informational only: no countdowns, time-left claims, streaks, goals, or reading statistics, and no values when content is missing/unavailable (e.g., link-only feeds). |
| READ-10 | P0 | **Reading settings** are reachable from Account (S-09) as S-24 with a live preview. Controls cover reading presets (Compact / Open / Relaxed), text size, line spacing, page width, reading typeface including an accessibility-oriented option, Show reading progress (visual progress lines only; In progress state/resume remains), Immersive reading, and Reset reading settings. Settings persist per user and sync when preferences sync. |
| READ-11 | P0 | **Immersive reading** is configurable: Off or Tap page to show/hide controls (default tap-to-toggle). Tapping the article body toggles Reader chrome; links and controls still work; scrolling never auto-hides chrome. Escape/keyboard focus can always reveal controls; hidden controls remain accessible to assistive tech or are announced when revealed; motion respects reduced motion. |
| READ-12 | P0 | Reader **Contents** (when the article has multiple headings) opens an outline sheet listing headings; selecting one scrolls to it and marks the current section without counts. Footnote/endnote links open a readable note view or jump with a clear return-to-position control; Back returns to the article position. Both are keyboard/screen-reader accessible. |

---

## Later & read later

| ID | Priority | Requirement |
| --- | --- | --- |
| LATER-01 | P0 | Read later is an explicit state independent of reading state, progress, starred, and dismissed. It can be toggled from the Reader bookmark, card overflow menu, and right swipe. Toggling Read later never changes reading state, progress, star, or dismiss state. |
| LATER-02 | P0 | Deferring removes an article from the main Feed only. It remains in Source view and Favourites where eligible, and appears in the Later page's **Read later** section. Un-deferring returns it to Feed on the next explicit refresh if eligible (included source, Show read/open, within First X); otherwise it remains in Source/Favourites. |
| LATER-03 | P0 | **Later** is a fourth bottom-nav destination (Feed / Later / Favourites / Dismissed). Its top bar has title Later, Show read (default on), Feed controls, and Account; no Refresh control and no Add feed button. It has two sections: **Read later** (explicitly deferred, including unread/in-progress/read items; newest saved first) and **In progress** (started-unfinished, not explicitly deferred; most recently read first). No item appears in both sections; empty sections are hidden. No counts. |
| LATER-04 | P0 | Removing from Later shows an Undo snackbar and preserves reading state, progress, star, and dismiss. If the article was dismissed too, it remains on Dismissed only; otherwise it follows Feed/Source/Favourites eligibility. |
| LATER-05 | P0 | In-progress articles not explicitly deferred appear in Later → In progress and also remain in Feed (and other lists where eligible) in their normal position. Finishing one removes it from In progress; if explicitly deferred it stays in Later → Read later until removed. |
| LATER-06 | P0 | Dismissed always wins: a dismissed article never appears in Later. Dismissing a deferred or in-progress article preserves those states; restoring returns it to Later if deferred, to Feed if eligible and not deferred, and to Favourites if starred. |
| LATER-07 | P0 | Read-later state is durable per user, syncs when backend state sync is available, works offline with queued actions and rollback, and never displays counts or creates notifications. |
| LATER-08 | P0 | Later and its actions are fully accessible: right-swipe has Read later/Remove from Later equivalents in the card overflow and Reader bookmark; state changes and Undo are announced; no gesture-only path exists. |

---

## Tags (deferred — not in initial design)

Tags and auto-tagging are removed from the initial design (OQ-08 resolved). Earlier `TAG-01–07` identifiers are withheld and not part of first-release requirements; no tag chips, Tag views, Tags sheet, tag search, or tag editing appear in initial screens or flows. Revisit only under OQ-44 when research-backed presentation and editing direction exists.

## Add feed (deferred to Epoch 1)

> The entire Add feed flow (quick and advanced), category picker, and feed management moved to **Epoch 1** (OQ-09 resolved). Epoch 0 has no Add feed entry points, top-bar `+`, or empty-state Add a feed CTA. Designs are retained in `docs/use-cases/add-feed/`, `docs/use-cases/add-feed-advanced/`, and S-10–S-15/M-12–M-15 for Epoch 1.

| ID | Priority | Requirement |
| --- | --- | --- |
| ADD-01 | P1 | Add feed is reachable from Feed controls → Your sources → Add a feed and from empty-state Add a feed CTAs (Welcome/first-run and Add another during onboarding remain their own paths); no top-bar `+` appears. Later feed management may add another entry. |
| ADD-02 | P1 | The first step asks for a website or feed address. It supports typing or pasting, trims whitespace, accepts addresses without a scheme, and validates before searching. |
| ADD-03 | P1 | After submitting, the app shows a "Looking for a feed…" state and resolves one of: one feed found → Preview; several feeds found → chooser showing each candidate's title, site, and short description/sample; none found → guidance and edit/retry; already subscribed → clear duplicate message; network/blocked error → retry with explanation. |
| ADD-04 | P1 | Preview shows the detected feed title, website, feed address, description, and a few sample recent article titles so the user can confirm it is the right feed. The user can edit the name before adding. |
| ADD-05 | P1 | The quick add path has no category picker: the reader reviews the preview and taps Add feed. On success, show a confirmation with Done and Add another. |
| ADD-06 | P1 | Duplicate subscriptions are prevented and explained. Failed adds never create a duplicate or partial subscription; the form remains usable for correction. Cancel/back discards entered data after confirming if the user changed anything. |
| ADD-07 | P1 | A progressive **More options** section exposes the full add-feed capabilities of FreshRSS, grouped in plain language: Details (title, addresses, category, visibility), Access & fetching (credentials, timeout, SSL verification, user agent, cookies, headers, feed type), Refresh & archiving (mute/interval, archive policy), Content (full-article selector, removals, combine mode, conditions), and Rules & filters (including feed-derived filtering options — CUR-12; tag preferences are deferred with tags). |
| ADD-08 | P1 | Advanced fields validate inline, explain consequences in helper text, offer actions such as Test/Preview where useful, and provide Reset to defaults. Editing an existing feed later reuses the same form and sections. |
| ADD-09 | P1 | Add-feed state survives a session re-authentication (AUTH-04) and is not lost on a recoverable error. |
| ADD-10 | P1 | Feed management (list, edit, unsubscribe with confirmation, and categories under OQ-20) uses the same details and advanced sections; destructive unsubscribe requires explicit confirmation. |

---

## Onboarding & first-list hint

> First-run onboarding (Welcome → first feed → First-feed success) is deferred to **Epoch 1** with Add feed (OQ-09 resolved). Epoch 0 keeps the one-time gesture hint on the first populated list and durable Help; accounts open directly to Feed, with no Welcome. Deferred onboarding designs are retained in `docs/use-cases/onboarding/` and S-17/S-18/M-19/M-20.

| ID | Priority | Requirement |
| --- | --- | --- |
| ONB-01 | P1 | **Epoch 1:** onboarding runs on the first authenticated session when the reader has no source feeds and onboarding is neither completed nor skipped. Readers with source feeds skip onboarding entirely and land on Feed. A skipped or completed onboarding is never shown again automatically. |
| ONB-02 | P1 | **Epoch 1:** Welcome (S-17) is one calm, visual screen: a short value headline and support line, one primary action **Add your first feed**, and a visible **Skip for now** exit. It contains no principle strip, form fields, theme/settings questionnaire, feature-promotion carousel, or sign-up. |
| ONB-03 | P1 | **Epoch 1:** **Add your first feed** reuses the normal Add feed flow (F-11). Discovery/validation errors stay inline; the reader can back out or choose Skip for now at any point without being trapped. On successful first add, show First-feed success (S-18). |
| ONB-04 | P1 | **Epoch 1:** First-feed success (S-18) confirms the feed calmly and offers actions **Start reading** (primary) and **Add another feed** (secondary). It contains no gesture hint, tutorial, or content-limit question; First X per feed lives in Feed controls. |
| ONB-05 | P1 | **Epoch 1:** Onboarding state (completion/skipped) is account-level and persistent per user; it syncs across devices when the backend supports server-side user preferences, otherwise it is stored locally per user on the device. After skipping, the reader lands on the normal empty Feed; later adding a first feed shows only a normal success confirmation (no full onboarding replay). |
| ONB-06 | P0 | The one-time first-populated-list gesture hint is readable text, dismissible, and announced without trapping focus; it never appears as a modal. Deferred Epoch 1 onboarding screens meet the same accessibility bar (heading focus, clear labels, 44px targets, readable contrast, reduced motion). |
| ONB-07 | P1 | OPML import is deferred to Epoch 1 (if ever implemented) — OQ-23 resolved. No Import feeds action or OPML import requirement. |
| ONB-08 | P1 | **Epoch 1:** If a session expires or connectivity drops during onboarding, the current step and any entered address/input are preserved and restored after re-authentication/retry. Skip for now remains available. |
| ONB-09 | P0 | Help is a durable item in the Account menu (and `?` on desktop) with gesture guidance, refresh controls, and keyboard shortcuts. The one-time gesture hint is shown once on the first populated list, is dismissible, and can be recalled from Help. |
| ONB-10 | P0 | The one-time gesture-hint shown/dismissed state is account-level and persistent per user (local in Epoch 0; sync-capable per OQ-33); once dismissed it does not reappear, and it appears only when cards are first visible on a list. |

**Acceptance criteria (ONB-06, ONB-09, ONB-10):**

- Given a reader with cards visible on a list and the gesture hint not yet dismissed, when the list appears, then one dismissible inline hint appears at the top (no modal) and is announced; Help can recall it.
- Given the reader dismisses the hint, when they return later or on another device with synced preferences, then the hint does not reappear automatically.
- Given an account with no sources in Epoch 0, when it signs in, then it lands directly on the empty Feed with the **"No sources yet"** state and no Welcome screen.
- Given Epoch 1 onboarding is later implemented, then the deferred onboarding acceptance criteria follow the onboarding design (first feed → confirmation with Start reading; Skip for now never repeats automatically).

---

## Content controls & user choice

| ID | Priority | Requirement |
| --- | --- | --- |
| CUR-01 | P0 | The reader controls Feed composition through: Dismiss/Restore, Read later/Remove from Later, Star/Unstar, Show read, First X per feed, Include in Feed (per source), and Source view. All controls are transparent, reversible state choices except Dismiss (which is durable but restorable from Dismissed). |
| CUR-02 | P0 | **First X per feed**: a global default (default **All / no limit**; presets First 1, First 3, First 5, First 10, or Custom whole number 1–100) caps each source's contribution to the main Feed at the newest X eligible non-dismissed articles per source, applied after Dismissed, Read later, and Show read filtering. The Feed merges eligible cards from included sources newest-first. |
| CUR-03 | P0 | Capped articles are **not** marked read, dismissed, deferred, or altered in any way. They stay unread or in progress and are available in Source view, Favourites if starred, Later if deferred, and from Feed controls. The limit applies only to the main Feed — not Later, Favourites, Dismissed, or Source views. No count of omitted articles is ever shown. |
| CUR-04 | P0 | Per-source override: each source inherits the global First X value (`Use default (<value>)`) or overrides with All or a specific number 1–100. Overrides persist; Reset presentation settings restores inheritance. |
| CUR-05 | P0 | The First X window is recomputed on initial Feed load and explicit refresh, not on app open/resume and not immediately when a card is dismissed, deferred, or finished: those actions do not pull in the next capped card during the same session. Opening/in-progress does not remove a card from Feed. Changing the setting updates Feed when controls close with brief feedback and no counts. |
| CUR-06 | P0 | **Include in Feed** per source: on by default. Off excludes the source's articles from the main Feed only. It does not unsubscribe, mute, mark read, or hide the source from Favourites, Source view, or Feed controls. All sources off → Feed empty state with **Open Feed controls**. |
| CUR-07 | P0 | **Feed controls** (S-19) is reachable from a sliders icon in the Feed, Later, and Favourites top bars (Dismissed has no sliders; Source view keeps its own focused controls). It contains Reading (Show read synchronized with the top-bar toggle; off hides finished articles and keeps unread and in-progress), Each feed (global First X selector with helper), Your sources (searchable list of sources with current summary; tap opens Source controls; no **Add a feed** row in Epoch 0 — Add feed moved to Epoch 1, OQ-09), and Reset presentation settings. When there are no sources, Your sources shows a plain "No sources yet." message with no Add feed row. Changes apply immediately; no unread counts or hidden-item counts appear. |
| CUR-08 | P0 | **Source controls** (S-20) for one source: Include in Feed toggle, Newest per feed selector (use default / All / presets / Custom), Open source view, with plain-language helpers. No counts. |
| CUR-09 | P0 | **Source view** (S-21): opened by tapping a source name/favicon on any card or from Feed controls → source. Shows non-dismissed cards from that source, newest first, with **no First X cap** and Show read default off (toggle available; unread and in-progress stay); same card layout and actions as Feed. Shows a quiet note if the source is excluded from Feed or has a Feed limit, with a Change/Include action. Back returns to origin. |
| CUR-10 | P0 | Presentation controls (Show read, First X, Include in Feed, overrides) persist per reader across sessions; they sync across devices when server-side user preferences are available (in Epoch 1 via the optional FreshRSS extension, or the future self-hosted backend) and are stored locally per user on the device in Epoch 0. **Reset presentation settings** (confirmed) resets Include in Feed to on and limits/overrides to All/default; it never changes dismissed, read-later, starred, reading state, progress, gesture-hint state, or onboarding state (Epoch 1). |
| CUR-11 | P0 | No control displays unread counts, hidden/omitted counts, or progress percentages. Plain setting values like "First 5" are allowed. Empty states caused by controls are plain-language with an action (e.g., no sources included); controls never delete content. Show read/First X/Include in Feed changes leave focus and scroll calm and are accessible (sheets trap/return focus, radios/inputs keyboard operable, errors linked, validations announced). |
| CUR-12 | P1 | Epoch 1 content controls build on this model without changing it: **feed-derived direct filtering** (inspect a feed's own items and extract concrete filtering options — authors, feed categories/tags, recurring title phrases, link domains, length, cadence — into plain-language per-source rules with preview, no raw query syntax), a faceted per-feed rule builder, transparent suggested rules, subscription levels (digest/batch, quiet, important-only), mute updates, and unsubscribe. Rules are created only by explicit reader action, previewable, visible, editable, reversible, and apply only on explicit refresh; nothing is auto-dismissed without explicit configuration, filtered-out items do not silently mark read or populate Dismissed, and reading progress is never used to hide, rank, or nudge content. |
| CUR-13 | P1 | **Epoch 1 preference migration (OQ-33):** when the optional FreshRSS extension becomes active, migrate local preferences atomically if server has none; adopt server preferences if local is uncustomized; if both server and local are customized and differ, show a one-time calm choice (Use settings from this device / Use account settings) with a short summary. Failures keep local preferences, keep the device-local note, and offer Try again. Extension removal keeps the last-synced local copy and reverts the note; migration is idempotent, per-user, and has no notifications, badges, or counts. |

**Acceptance criteria (CUR-02, CUR-06, CUR-09):**

- Given Feed has Source A with 12 unread articles and limit First 5, when Feed loads (Show read off), then A contributes its 5 newest eligible non-dismissed, non-deferred unread/in-progress articles; the other 7 remain unread and appear in Source view.
- Given Source A is set Include in Feed = off, when Feed loads, then no A cards appear in Feed; A still appears in Feed controls and its articles still appear in Source view/Favourites.
- Given a source is excluded from Feed and is the only source, when Feed is opened, then the empty state says no sources are included with an Open Feed controls action and no counts.
- Given the reader changes the global limit from All to First 5, when the sheet closes, then Feed updates calmly with a brief confirmation and no count of hidden items.

---

## Accessibility, platform & performance

| ID | Priority | Requirement |
| --- | --- | --- |
| A11Y-01 | P0 | Every action available by swipe has a visible/focusable control or menu item. All interactive targets are at least 44×44 px. |
| A11Y-02 | P0 | Screen readers announce card state (unread / in progress / read / starred / read later), progress state without numeric percentages, removal actions, and Undo availability. Cards expose custom accessibility actions for Dismiss/Restore, Read later/Remove from Later, and Star/Unstar where supported. |
| A11Y-03 | P0 | Keyboard navigation reaches every control in a logical order; focus is visible. Dialogs/sheets trap focus and return it on close. Escape closes sheets/menus. |
| A11Y-04 | P0 | Text and UI colours meet WCAG AA contrast. Reading states, progress, read-later, and actions are not conveyed by colour alone. Text respects system scaling. |
| A11Y-05 | P0 | Reduced motion preferences shorten or remove non-essential animation. |
| A11Y-06 | P0 | Refresh is operable without a gesture on Feed and Source view via the visible Refresh control and desktop `r` shortcut; refresh status, zero-result completion, "New articles", and errors are exposed in a polite live region. Pull-to-refresh is optional. |
| A11Y-07 | P0 | Reading settings controls and live preview are keyboard/screen-reader operable with labelled values and announced changes; reading presets and custom spacing support WCAG text-spacing/resize; outline and footnote controls manage focus and return position; immersive mode never traps or loses access to controls. |
| PLAT-01 | P0 | The app is an installable PWA with a standalone display and offline shell. It never displays unread counts in the document title, app icon, badges, or anywhere else. |
| PLAT-02 | P0 | Cached cards are readable offline. State-changing actions and reading-progress updates made offline apply locally with no per-item pending marker; the offline banner ("Offline — showing saved articles. Changes will sync when you're back online.") explains that changes sync on reconnect. Queued actions reconcile silently when back online; if one fails, the affected state rolls back with a plain explanation and Try again. Repeated taps never duplicate an action; offline/rollback states are announced via a polite live region. |
| PLAT-03 | P0 | Mobile-first responsive layout with safe-area support; desktop/tablet shows a centred reading-width column with hover/focus actions and keyboard shortcuts. RTL layouts mirror direction while preserving logical action slots. |
| PLAT-04 | P0 | Visual feedback for gestures/buttons occurs immediately (optimistic UI). Failed changes roll back with an explanation. Loading uses skeletons/cached content; new-card indicators do not cause layout jumps. |
| PLAT-05 | P0 | The app sends no notifications of any kind: no push, local, OS, badge, email, or in-app alerts, and offers no notification settings. It never sends unread-count, reading-progress, or reading-reminder notifications. |
| PLAT-06 | P0 | Privacy by design: no tracking, no ads, no engagement optimisation, no behavioural profiling, and no progress-based recommendations. Feeds, reading state, progress, and preferences stay with the reader's chosen backend. A quiet privacy note appears in Account/Help, not as a marketing prompt. |

---

## Scope

### First release (MVP)

- SSO sign-in, session renewal, sign-out
- Epoch 0 opens directly to Feed for existing sources; no Add feed and no first-run onboarding in Epoch 0 (both deferred to Epoch 1 — OQ-09); calm **"No sources yet"** empty Feed state (Refresh / Feed controls); one-time gesture hint on the first populated list; durable Help in Account
- Main Feed: card list, newest first, no unread counts, Show read control, three reading states (unread, in progress, read)
- Content controls: First X per feed (global default + per-source overrides, default All), Include in Feed per source, Feed controls sheet, Source controls, Source view
- Card gestures: swipe left to dismiss; swipe right to read later; visible star button/menu and keyboard/assistive alternatives
- Dismiss state synced and persistent; dismissed cards never appear in Feed, Later, Favourites, or Source views
- Later page with **Read later** and **In progress** sections; quiet reading-progress indicators and resume position
- Dismissed page with restore
- Favourites page
- Article Reader: stays unread at top until meaningful scroll starts in progress, resumes at saved position, marks read at end or manually, can mark unread, shows metadata; word count/reading time; outline; footnote handling; immersive tap-to-toggle
- Reading settings from Account with live preview: presets, text size, spacing, width, accessible font, progress visibility, immersive mode
- Privacy note in Account/Help (no tracking, no ads, no engagement optimisation)
- Loading, empty, error, offline, and session-expiry behaviors
- Manual-only refresh and no notifications of any kind
- Accessible gestures and keyboard support
- Installable PWA shell with cached reading and offline action queueing

### Later (designed now where the UI depends on it)

- Add feed quick path + first-run onboarding (Welcome → first feed → First-feed success) and entry points; designs retained in the deferred feature folders (OQ-09 resolved)
- Full add-feed/feed-settings coverage behind progressive "More options"
- Edit existing feeds using the same form; feed management/unsubscribe
- Customisable swipe action mapping
- Faceted rule-based content controls, feed-derived direct filtering with plain-language preview rules, suggested rules, subscription levels, and feed management/categories
- Additional sources and content extraction options
- Curated starter feed list to help new readers find good feeds (Epoch 1 optional editorial list — OQ-40 resolved)
- Highlights/notes with export (deferred reading feature)
- Search within articles and across saved/Later/Favourites items (future)
- OPML import (Epoch 1 if ever implemented — OQ-23 resolved)
- Link-only feeds handling (Epoch 1 exploration only — OQ-43 resolved; no Epoch 0 special handling)
- Tags and auto-tagging direction (Epoch 1 research-first — OQ-44 resolved)
- Feed health/broken-feed status and reading-quality features such as search and full-text extraction (Epoch 1 exploration — OQ-41 resolved)
- External Share article action (OS share sheet / copy link; later scope)

### Out of scope

- Unread counts, inbox-zero mechanics, streak gamification
- Algorithmic ranking, recommendations, or engagement optimisation
- Comments, social features, or sharing feeds
- Notifications or reminders of any kind
- Automatic content refresh, background fetching, or freshness cues
- Account creation, password management, or user administration inside the app for the FreshRSS-first release (administrators use FreshRSS and the identity provider). Every backend has users from the start; sign-in UX for future local/self-hosted backends is designed with those backends.

## Success criteria

Design-phase success means the flows are unambiguous enough to drive implementation choices without inventing behavior mid-build. Product success will be judged by:

- **Calmness:** no unread count exists anywhere; users can describe the Feed as a menu, not a task list.
- **No interruptions:** the app sends no notifications; reopening restores the same view; new content arrives only when the reader refreshes.
- **Clarity of state:** users can explain the difference between unread, in progress, read, read later, starred, and dismissed after one use.
- **Trust in dismissal:** dismissed cards never appear in an active list, and users can find and restore one from the Dismissed page.
- **Calm read-later and progress:** a long article can be saved for later or left mid-read, resumes where it stopped, and appears in Later/In progress without counts, pressure, or notifications.
- **Sense of control:** readers can explain and use Show read, First X per feed, Include in Feed, and Source view; capped items are findable and no state is unexpectedly changed.
- **Onboarding & Add feed (Epoch 1):** a first-time reader adds a feed and reaches the Feed quickly; the welcome and first-feed screens feel calm and premium; skipping is effortless; returning readers with feeds see no onboarding.
- **Gesture discoverability:** first-time users can find how to dismiss or star without instruction; every gesture also has a visible control.
- **Low-friction triage:** clearing noise takes one gesture and a glance, with immediate undo.
- **Add-feed confidence (Epoch 1):** a user can add a typical blog in under a minute and understands what happened; advanced feed needs and feed-derived filtering options are reachable without cluttering the common path.
- **Speed perception:** lists appear immediately with skeletons or cached cards; actions feel instant; nothing jumps while reading.

## Assumptions

- The app encapsulates/abstracts the backend behind the approved Backend seam ([Backend seam](foundations/technical/seams/backend.md)). FreshRSS with SSO is first; an optional FreshRSS extension stores user preferences server-side. Future fully local and fully self-hosted backends implement the same seam.
- Every backend has users from the start, just like FreshRSS. For the FreshRSS-first release, identity and accounts are managed externally by the administrator via SSO; the app never creates accounts. Future backend sign-in UX is designed later.
- Epoch 0 reads sources already present on the reader's chosen backend; there is no Add feed flow or first-run onboarding in Epoch 0 (OQ-09 resolved; both are Epoch 1). A reader with no sources sees the calm "No sources yet" empty Feed state.
- All state in this design (reading state, reading progress, read later, starred, dismissed, content controls, gesture-hint state, and Epoch 1 onboarding choices) is durable per user. In Epoch 0 preferences are stored locally per user on the device (no FreshRSS extension required); the design remains sync-capable, and the optional FreshRSS extension for server-side preference sync is Epoch 1 work (OQ-33 resolved). Preferences sync across devices when server-side preferences are available. Features that say "persisted" or "synced" describe this user-visible behavior.
- Backend choices do not drive the UX design; the UX defines the capabilities the Backend seam must support.
- Visual direction is calm and nearly monochrome: warm low-chroma grays, content colour only from images/favicons, at most sparse functional accents, light/dark/system theme support, and continuous motion that respects reduced motion. See [Visual design system](foundations/visual/design-system.md).
- All screens are mobile-first; desktop and tablet are adaptations of the same model.

## Requirement → flow → screen traceability

| Requirement group | Primary flows | Primary screens | Mocks |
| --- | --- | --- | --- |
| AUTH-01–08 | F-01, F-02, F-13 | S-01, S-02, S-09 | M-01, M-18 |
| FEED-01–11 | F-03, F-04, F-18 | S-03, S-04, S-05, S-21 | M-02, M-05, M-06, M-07, M-16, M-27 |
| GEST-01–06 | F-07, F-08 | S-03, cross-cutting | M-03, M-04 |
| DIS-01–10 | F-07, F-09 | S-05, S-06 | M-05, M-08 |
| FAV-01–05 | F-08, F-09 | S-04 | M-07 |
| READ-01–12 | F-05, F-06, F-22 | S-06, S-24 | M-09, M-25, M-29, M-31, M-32, M-33 |
| LATER-01–08 | F-21, F-05 | S-23, S-03, S-04, S-05, S-21 | M-28, M-29, M-30 |
| ADD-01–10 (Epoch 1 deferred) | F-11, F-12 | S-10–S-14 | M-12–M-15 |
| ONB-01–05, 07–08 (Epoch 1 deferred) | F-17 | S-17, S-18, S-10 | M-19, M-20 |
| ONB-06, ONB-09–10 (Epoch 0 hint/Help) | Cross-cutting | S-03, S-09 | M-27 |
| CUR-01–12 | F-18, F-19 | S-19, S-20, S-21 | M-21, M-22, M-23 |
| A11Y / PLAT | Cross-cutting | All | Annotations in `mocks/README.md` |
| VIS-01–23 | Cross-cutting | All | All mocks in light and dark (M-24–M-26 dark examples) |
