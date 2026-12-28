# Requirements & acceptance criteria

Requirement IDs are referenced by flows and screen specs. Priorities: **P0** = required for first release; **P1** = designed now, later release; **P2** = future idea.

Screen IDs (`S-xx`) and flow IDs (`F-xx`) are defined in [Screen specifications](experience/screen-specs.md) and [User flows](use-cases/README.md). Visual-system requirements (`VIS-xx`) are defined in [Visual design system](foundations/visual/design-system.md).

---

## Sign-in & session

| ID | Priority | Requirement |
| --- | --- | --- |
| AUTH-01 | P0 | Access uses the backend's sign-in. For the FreshRSS-first release this is the organisation's single sign-on; the app contains no account creation, password, or account-administration screens. Every backend has users from the start; sign-in and user-switching UX for future local and self-hosted backends will be designed when those backends are in scope. |
| AUTH-02 | P0 | On first visit with no session, the app shows a brief "Signing you in…" state and redirects to the identity provider. After success, the reader lands on the Feed (or the page they originally requested). If already signed in, the app opens directly to the Feed. |
| AUTH-03 | P0 | If sign-in is cancelled, denied, or the account is not authorised for the reader, the app shows a plain-language explanation with the next step (try again / contact administrator), not a raw error. |
| AUTH-04 | P0 | If the session expires while using the app, the user is asked to sign in again in place. The current page, open article, scroll position, and any unsaved add-feed input are preserved where possible. |
| AUTH-05 | P0 | Sign-out is available from the account menu behind a confirmation explaining that cached content on this device will be removed. After sign-out the app returns to the signed-out state and the identity provider signs the user out. |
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
| FEED-01 | P0 | No unread counts appear anywhere in the app: not on navigation, page headers, tag lists, cards, reader, browser/app icon, or messages. No unread-count API value is displayed. |
| FEED-02 | P0 | The Feed shows non-dismissed articles from all subscribed sources, newest first, in a single calm list. No algorithmic ranking, personalised score, or re-ordering by source. |
| FEED-03 | P0 | Each list page provides a **Show read** toggle. When off, read cards are hidden (Only unread); when on, read cards are included. The toggle takes effect immediately without a full-page reload and its state is remembered for that page. Dismissed cards are never affected by this toggle and never appear outside the Dismissed page. Defaults: Feed, Tag view, and Source view = off; Favourites and Dismissed = on. |
| FEED-04 | P0 | A card shows: source feed name (and optional icon), publication time, title, optional short excerpt, zero or more auto-tag chips, the star indicator/button, and an overflow action menu. It never shows unread counts or any numeric badge. |
| FEED-05 | P0 | Read and unread cards are distinguishable without colour alone: unread titles use full contrast and normal weight; read cards are visibly muted and carry a subtle "Read" indicator/check. The read style must remain legible. |
| FEED-06 | P0 | Initial load with no saved Feed view uses skeleton cards, not a blocking spinner. If a saved Feed view exists, it is restored immediately with no refresh. |
| FEED-07 | P0 | Lists load progressively while scrolling. A visible retry/error state replaces a silently failed list. Empty states explain what is empty and offer a relevant next action. |
| FEED-08 | P0 | Refreshing is explicit and manual, available only on Feed, Tag view, and Source view (lists where new items can arrive): a visible Refresh control in the list top bar (accessible label "Refresh articles"), pull-to-refresh as an optional touch shortcut, keyboard shortcut `r` on desktop, and contextual Refresh actions in empty states. Favourites and Dismissed offer no refresh. There is no automatic content refresh on launch, resume, reconnect, or in the background. While refreshing, existing cards stay, the control shows a busy state, and a polite live region announces "Refreshing…". An explicit refresh fetches new articles and applies current content controls; if new cards arrive while scrolled down, keep position and show a text-only "New articles" indicator (no number) that scrolls to the top when tapped; at the top, new cards settle in calmly. Zero-result completion shows a transient "Up to date" status; errors show "Couldn't refresh. Showing saved articles." with Try again. Transient action-result status is allowed; ambient freshness cues and timestamps are not. |
| FEED-09 | P0 | Scroll position is preserved when opening an article and returning, switching tabs, or toggling Show read where possible (the card being read stays anchored). |
| FEED-10 | P0 | Opening or resuming the app restores the last Feed view exactly as left — same cards, order, filters, scroll position, and card states — with no automatic refresh, insertion, removal, or reordering. State changes from another device may reconcile quietly but never fetch or insert new content. No freshness cue is shown. |
| FEED-11 | P0 | No automation over the reader's feed or attention: the app never decides on its own to refresh, notify, rank, hide, remove, reorder, mark, or alter content or attention. Every change comes from an explicit reader action or a deterministic consequence of one. Automatic tags, state and preference sync, offline queued-action replay, OS-following System theme, and scroll-based loading are infrastructure and never make autonomous feed/attention decisions. |

**Acceptance criteria (FEED-01, FEED-03, FEED-07):**

- Given a list with 10 unread and 4 read non-dismissed articles, no number "10" or "14" appears in the app.
- Given Show read is off on Feed, when the user toggles it on, then read cards appear dimmed in chronological position without losing scroll position; toggling off hides them again. On Favourites, Show read defaults to on.
- Given the list cannot load, when loading fails, then the user sees an error message with a Try again action and previously loaded cached cards if any.
- Given the reader leaves the app with a Feed view, when they reopen it, then the same cards, order, filters, scroll position, and states appear with no automatic refresh.
- Given the Feed has no saved view on initial load, when it loads, then skeleton cards appear instead of a blocking spinner.

**Default Show read behavior (proposal for review — see OQ-02):**

- Feed and Tag views: **off** (hide read by default).
- Favourites and Dismissed: **on** (show all by default).
- The toggle is visible in the top bar of every list page and its state is remembered per page.

---

## Card gestures & actions

| ID | Priority | Requirement |
| --- | --- | --- |
| GEST-01 | P0 | On touch screens, cards support horizontal swipe gestures. Default mapping: swipe left = Dismiss (or Restore on the Dismissed page); swipe right = Star / Unstar. In right-to-left layouts, the visual directions mirror while the actions stay in the same logical slots. |
| GEST-02 | P0 | A swipe begins only after horizontal movement clearly dominates vertical movement. Once started, the card follows the finger horizontally; vertical scrolling takes over if the gesture was vertical. Only one card can be mid-swipe at a time. |
| GEST-03 | P0 | While swiping, a monochrome action underlay with both an icon and a text label is revealed. Releasing before the threshold returns the card to rest with no state change. Releasing past the threshold commits the action with a short, calm animation and optional haptic signal. |
| GEST-04 | P0 | Every swipe action has at least one non-gesture equivalent: the card's visible star button, overflow menu (Dismiss/Restore, Star/Unstar, Mark read/unread), and on desktop hover/focus action buttons plus keyboard shortcuts. |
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
| DIS-01 | P0 | Dismissing marks the article as dismissed without changing its read/unread or starred state. It can be triggered by swipe left on Feed, Favourites, Tag views, or Source views, by the card's overflow menu, or from the Reader menu. |
| DIS-02 | P0 | On dismissal, the card is removed from the current active list with a short animation and an **Undo** snackbar appears for about 6 seconds. Undo restores the card in its previous position and with its previous state. |
| DIS-03 | P0 | Dismissed articles never appear in Feed, Favourites, Tag views, Source views, or any other active list. The Dismissed page is the only place dismissed cards are shown. |
| DIS-04 | P0 | Dismissal is durable: it survives refresh, app restart, reinstall/sign-in on another device, and updates or re-publication of the article. Dismissed cards never resurface later in active lists. |
| DIS-05 | P0 | If dismissal fails (for example, offline or a server error), the card returns with a clear message and the action can be retried. If offline, the action appears as pending and commits when connectivity returns. |
| DIS-06 | P0 | When the user dismisses from inside the Reader, the Reader closes back to the previous list, the card is removed there, and the same Undo toast is shown. Undo restores the card without reopening the Reader. |
| DIS-07 | P0 | The Dismissed page shows all dismissed cards (subject to Show read), newest dismissed first, using the same card layout and actions. Dismissed cards can be starred/unstarred there. |
| DIS-08 | P0 | Restoring a dismissed card removes its dismissed state. The card returns to Feed if it is eligible under the current controls (included source, read visibility, Feed recalculated on the next explicit refresh), to Favourites if it is starred, and is always available in Source view and Tag views. Its previous read and star states are unchanged. |
| DIS-09 | P0 | Restoring is available from the Dismissed page via a Restore button/menu and via the contextual swipe action. After restoring, a short **Undo** snackbar (or equivalent) lets the user re-dismiss immediately. |
| DIS-10 | P1 | On the Dismissed page, the left swipe slot changes contextually from Dismiss to Restore. |

**Acceptance criteria (DIS-01, DIS-03, DIS-08):**

- Given an unread, starred card in Feed, when the user swipes left to dismiss, then the card disappears from Feed and from Favourites, and it appears on Dismissed still unread and starred.
- Given a dismissed card on Dismissed, when the user restores it, then it appears in Feed if unread (or if Show read is on when read) and in Favourites because it is starred, still unread and starred.
- Given a dismissed article whose publisher later edits it, when the feed refreshes, then the article does not reappear in Feed.

---

## Favourites

| ID | Priority | Requirement |
| --- | --- | --- |
| FAV-01 | P0 | Swipe right on a card toggles its starred state. A visible star button also toggles it. Starring gives immediate visual feedback; failures roll back the icon and show a brief message. |
| FAV-02 | P0 | Favourites is a card list page showing all starred, non-dismissed articles, newest first, using the same card shell and controls as Feed. Show read defaults to on there. |
| FAV-03 | P0 | Unstarring from Favourites removes the card with an Undo snackbar. Unstarring from Feed or a Tag view leaves the card in place and updates its star icon. |
| FAV-04 | P0 | Dismissing a starred card hides it from Favourites as well; its starred state is kept and shown on the Dismissed page. Restoring returns it to Favourites. |
| FAV-05 | P0 | Starred state is durable and shared across sessions and devices. |

---

## Reader

| ID | Priority | Requirement |
| --- | --- | --- |
| READ-01 | P0 | Tapping a card opens the Article Reader. Opening an article marks it read. The reader shows title, source feed, publication time, all auto-tags, article content, and an Open original action. |
| READ-02 | P0 | Reader header actions: Back, Star/Unstar, and a More menu containing Mark as unread/read, Dismiss, and Open original. Opening the original happens outside the app. |
| READ-03 | P0 | Going back returns to the same list, page state, and scroll position. A card that became read stays visibly in place (dimmed) until the next explicit refresh, even if Show read is off. It must not vanish from under the reader's eye. |
| READ-04 | P0 | Mark as unread is available from the Reader More menu and from the card overflow menu for read cards. It restores the unread style and returns the card to unread views on the next load. |
| READ-05 | P0 | If content is unavailable (offline/not cached), the reader still opens with whatever metadata/content is cached, explains what is missing, and offers Open original or Retry. Reading state still updates. |
| READ-06 | P0 | Opening and closing an article from Favourites, Dismissed, or a Tag view returns to that page, preserving its toggle and scroll state. |

---

## Tags

| ID | Priority | Requirement |
| --- | --- | --- |
| TAG-01 | P0 | Every article may carry zero or more auto-generated tags. Tags are supplied automatically; no reader action is required to tag, file, or confirm them. |
| TAG-02 | P0 | Auto-tags are displayed as tappable chips on cards (up to two on a card, chosen by stable order; no numeric overflow count) and in full in the Reader. Tapping a chip opens that Tag view. |
| TAG-03 | P0 | A Tag view shows non-dismissed articles carrying that tag across all source feeds, newest first, using the same list shell, Show read control, and card actions as Feed. Its title is the tag name. |
| TAG-04 | P0 | A Tags index is accessible from the Feed/Tag top bar (tag icon). It lists all tags alphabetically, with a text search filter, no unread or article counts, and opens a Tag view on selection. |
| TAG-05 | P0 | The same tag name is treated as one tag across all feeds. If tags arrive or change after an article appears, card chips update gracefully without moving the card or interrupting the reader; if tag generation fails or is unavailable, cards remain fully usable without chips. |
| TAG-06 | P0 | Dismissed articles never appear in Tag views. |
| TAG-07 | P1 | Manual tag correction/management is not required for first release; the behavior for editing tags later must not break the automatic flow. |

---

## Add feed

| ID | Priority | Requirement |
| --- | --- | --- |
| ADD-01 | P0 | Add feed is reachable from a "+" action in the top bar of list pages, from empty states, and (later) from feed management. |
| ADD-02 | P0 | The first step asks for a website or feed address. It supports typing or pasting, trims whitespace, accepts addresses without a scheme, and validates before searching. |
| ADD-03 | P0 | After submitting, the app shows a "Looking for a feed…" state and resolves one of: one feed found → Preview; several feeds found → chooser showing each candidate's title, site, and short description/sample; none found → guidance and edit/retry; already subscribed → clear duplicate message; network/blocked error → retry with explanation. |
| ADD-04 | P0 | Preview shows the detected feed title, website, feed address, description, and a few sample recent article titles so the user can confirm it is the right feed. The user can edit the name before adding. |
| ADD-05 | P0 | The quick add flow lets the user choose or create a category inline (default: Uncategorised) and tap Add feed. On success, show a confirmation with Done and Add another. |
| ADD-06 | P0 | Duplicate subscriptions are prevented and explained. Failed adds never create a duplicate or partial subscription; the form remains usable for correction. Cancel/back discards entered data after confirming if the user changed anything. |
| ADD-07 | P1 | A progressive **More options** section in the same flow exposes the full add-feed capabilities of FreshRSS, grouped in plain language: Details (title, addresses, category, visibility), Access & fetching (credentials, timeout, SSL verification, user agent, cookies, headers, feed type), Refresh & archiving (mute/interval, archive policy), Content (full-article selector, removals, combine mode, conditions), and Rules & tags (incoming filters/auto-tag preferences). |
| ADD-08 | P1 | Advanced fields validate inline, explain consequences in helper text, offer actions such as Test/Preview where useful, and provide Reset to defaults. Editing an existing feed later reuses the same form and sections. |
| ADD-09 | P1 | Add-feed state survives a session re-authentication (AUTH-04) and is not lost on a recoverable error. |
| ADD-10 | P1 | Feed management (list, edit, unsubscribe with confirmation) uses the same details and advanced sections; destructive unsubscribe requires explicit confirmation. |

---

## Onboarding

| ID | Priority | Requirement |
| --- | --- | --- |
| ONB-01 | P0 | Onboarding runs on the first authenticated session when the reader has no source feeds and onboarding is neither completed nor skipped. Readers with source feeds skip onboarding entirely and land on Feed. A skipped or completed onboarding is never shown again automatically. |
| ONB-02 | P0 | Welcome (S-17) is one calm, visual screen: a short value headline and support line, one primary action **Add your first feed**, an optional **Import feeds** secondary action when OPML import is in scope, and a visible **Maybe later** exit. It contains no principle strip, form fields, theme/settings questionnaire, feature-promotion carousel, or sign-up. |
| ONB-03 | P0 | **Add your first feed** reuses the normal Add feed flow (F-11). Discovery/validation errors stay inline; the reader can back out or choose Maybe later at any point without being trapped. On successful first add, show First-feed success (S-18). |
| ONB-04 | P0 | First-feed success (S-18) confirms the feed calmly and offers actions **Start reading** (primary) and **Add another feed** (secondary). It contains no gesture hint, tutorial, or content-limit question; First X per feed lives in Feed controls. A quiet, dismissible gesture hint appears the first time cards are visible on a list. |
| ONB-05 | P0 | Onboarding state (completion/skipped) and whether the one-time gesture hint has been dismissed are account-level and persistent per user; they sync across devices when the backend supports server-side user preferences, otherwise they are stored locally per user on the device. After skipping, the reader lands on the normal empty Feed with a persistent Add a feed action; later adding a first feed shows only a normal success confirmation (no full onboarding replay). |
| ONB-06 | P0 | Onboarding is fully accessible: heading focus on screen change, clear button labels, 44px targets, readable contrast, and reduced-motion transitions. The first-card-list gesture hint is readable text, dismissible, and announced without trapping focus. |
| ONB-07 | P1 | OPML import may be offered as an alternate onboarding path from Welcome and the empty Feed: file picker for an OPML file, processing state, success/partial-error result with plain-language explanations, continue/retry, and no dead ends. If not in a release, the Import feeds option is omitted. |
| ONB-08 | P0 | If a session expires or connectivity drops during onboarding, the current step and any entered address/input are preserved and restored after re-authentication/retry. Maybe later remains available. |
| ONB-09 | P0 | Help is a durable item in the Account menu (and `?` on desktop) with gesture guidance, refresh controls, and keyboard shortcuts. The one-time gesture hint is shown once on the first populated list, is dismissible, and can be recalled from Help. |

**Acceptance criteria (ONB-04, ONB-05):**

- Given a first-time reader with no feeds, when they add their first feed, then they see the confirmation with Start reading and Add another feed, with no gesture hint or limit question.
- Given a reader with existing feeds, when they sign in, then they go straight to Feed with no Welcome screen or tour overlay; if cards are visible and the gesture hint has not been shown, a single dismissible inline hint appears.
- Given a reader chooses Maybe later on Welcome, when they return later, then no Welcome nags them again; Feed shows its empty state with Add a feed.

---

## Content controls & user choice

| ID | Priority | Requirement |
| --- | --- | --- |
| CUR-01 | P0 | The reader controls Feed composition through: Dismiss/Restore, Star/Unstar, Show read / Only unread, First X per feed, Include in Feed (per source), Source view, and Tags. All controls are transparent, reversible presentation choices except Dismiss (which is durable but restorable from Dismissed). |
| CUR-02 | P0 | **First X per feed**: a global default (default **All / no limit**; presets First 1, First 3, First 5, First 10, or Custom positive whole number) caps each source's contribution to the main Feed at the newest X eligible non-dismissed articles per source, applied after Dismiss and Show read filtering. The Feed merges eligible cards from included sources newest-first. |
| CUR-03 | P0 | Capped articles are **not** marked read, dismissed, or altered in any way. They stay unread and are available in Source view, Tag views, Favourites if starred, and from Feed controls. The limit applies only to the main Feed — not Favourites, Dismissed, Tag views, or Source views. No count of omitted articles is ever shown. |
| CUR-04 | P0 | Per-source override: each source inherits the global First X value (`Use default (<value>)`) or overrides with All or a specific number. Overrides persist; Reset presentation settings restores inheritance. |
| CUR-05 | P0 | The First X window is recomputed on initial Feed load and explicit refresh, not on app open/resume and not immediately when a card is dismissed/read: dismissing or reading a card does not pull in the next capped card during the same session. Changing the setting updates Feed when controls close with brief feedback and no counts. |
| CUR-06 | P0 | **Include in Feed** per source: on by default. Off excludes the source's articles from the main Feed only. It does not unsubscribe, mute, mark read, or hide the source from Tag views, Favourites, Source view, or Feed controls. All sources off → Feed empty state with **Open Feed controls**. |
| CUR-07 | P0 | **Feed controls** (S-19) is reachable from a sliders icon in the Feed and Favourites top bars (Tag view and Source view keep their own focused controls). It contains Reading (Only unread / Show read synchronized with the top-bar toggle), Each feed (global First X selector with helper), Your sources (searchable list of sources with current summary; tap opens Source controls), and Reset presentation settings. Changes apply immediately; no unread counts or hidden-item counts appear. |
| CUR-08 | P0 | **Source controls** (S-20) for one source: Include in Feed toggle, Newest per feed selector (use default / All / presets / Custom), Open source view, with plain-language helpers. No counts. |
| CUR-09 | P0 | **Source view** (S-21): opened by tapping a source name/favicon on any card or from Feed controls → source. Shows non-dismissed cards from that source, newest first, with **no First X cap** and Show read default off (toggle available); same card layout and actions as Feed. Shows a quiet note if the source is excluded from Feed or has a Feed limit, with a Change/Include action. Back returns to origin. |
| CUR-10 | P0 | Presentation controls (Show read, First X, Include in Feed, overrides) persist per reader across sessions; they sync across devices when server-side user preferences are available (FreshRSS with the optional extension, or the future self-hosted backend) and are stored locally per user on the device otherwise. **Reset presentation settings** (confirmed) resets Include in Feed to on and limits/overrides to All/default; it never changes dismissed, starred, read, tags, or onboarding state. |
| CUR-11 | P0 | No control displays unread counts or counts of hidden/omitted articles. Plain setting values like "First 5" are allowed. Empty states caused by controls are plain-language with an action (e.g., no sources included); controls never delete content. Show read/First X/Include in Feed changes leave focus and scroll calm and are accessible (sheets trap/return focus, radios/inputs keyboard operable, errors linked, validations announced). |
| CUR-12 | P1 | Future content controls build on this model without changing it: faceted per-feed rule builder (authors, recurring titles, tags, domains, length, cadence), transparent suggested rules, subscription levels (digest/batch, quiet, important-only), mute updates, and unsubscribe. Rules are previewable, visible, editable, reversible; nothing is auto-dismissed without explicit configuration. |

**Acceptance criteria (CUR-02, CUR-06, CUR-09):**

- Given Feed has Source A with 12 unread articles and limit First 5, when Feed loads (Show read off), then A contributes its 5 newest unread non-dismissed articles; the other 7 remain unread and appear in Source view and relevant Tag views.
- Given Source A is set Include in Feed = off, when Feed loads, then no A cards appear in Feed; A still appears in Feed controls and its articles still appear in Source view/Favourites/Tags.
- Given a source is excluded from Feed and is the only source, when Feed is opened, then the empty state says no sources are included with an Open Feed controls action and no counts.
- Given the reader changes the global limit from All to First 5, when the sheet closes, then Feed updates calmly with a brief confirmation and no count of hidden items.

---

## Accessibility, platform & performance

| ID | Priority | Requirement |
| --- | --- | --- |
| A11Y-01 | P0 | Every action available by swipe has a visible/focusable control or menu item. All interactive targets are at least 44×44 px. |
| A11Y-02 | P0 | Screen readers announce card state (unread/read/starred), tag names, removal actions, and Undo availability. Cards expose custom accessibility actions for Dismiss/Restore and Star/Unstar where supported. |
| A11Y-03 | P0 | Keyboard navigation reaches every control in a logical order; focus is visible. Dialogs/sheets trap focus and return it on close. Escape closes sheets/menus. |
| A11Y-04 | P0 | Text and UI colours meet WCAG AA contrast. Read/unread and actions are not conveyed by colour alone. Text respects system scaling. |
| A11Y-05 | P0 | Reduced motion preferences shorten or remove non-essential animation. |
| A11Y-06 | P0 | Refresh is operable without a gesture on Feed, Tag view, and Source view via the visible Refresh control and desktop `r` shortcut; refresh status, zero-result completion, "New articles", and errors are exposed in a polite live region. Pull-to-refresh is optional. |
| PLAT-01 | P0 | The app is an installable PWA with a standalone display and offline shell. It never displays unread counts in the document title, app icon, badges, or anywhere else. |
| PLAT-02 | P0 | Cached cards are readable offline. State-changing actions made offline show a pending state and reconcile when back online; repeated taps never duplicate an action. |
| PLAT-03 | P0 | Mobile-first responsive layout with safe-area support; desktop/tablet shows a centred reading-width column with hover/focus actions and keyboard shortcuts. RTL layouts mirror direction while preserving logical action slots. |
| PLAT-04 | P0 | Visual feedback for gestures/buttons occurs immediately (optimistic UI). Failed changes roll back with an explanation. Loading uses skeletons/cached content; tag arrival and new-card indicators do not cause layout jumps. |
| PLAT-05 | P0 | The app sends no notifications of any kind: no push, local, OS, badge, email, or in-app alerts, and offers no notification settings. It never sends unread-count notifications. |

---

## Scope

### First release (MVP)

- SSO sign-in, session renewal, sign-out
- Calm, visual, skippable onboarding: Welcome → first feed → First-feed success and Start reading; one-time gesture hint on the first populated list
- Main Feed: card list, newest first, no unread counts, Show read / Only unread
- Content controls: First X per feed (global default + per-source overrides, default All), Include in Feed per source, Feed controls sheet, Source controls, Source view
- Card gestures: swipe left to dismiss, swipe right to star/unstar; visible alternatives and keyboard shortcuts
- Dismiss state synced and persistent; dismissed cards never appear in Feed, Favourites, Tag views, or Source views
- Dismissed page with restore
- Favourites page
- Article Reader: marks read on open, can mark unread, shows tags and metadata
- Automatic tags on cards and in the reader; tap a tag to open a Tag view; Tags sheet
- Add-feed quick flow: URL entry → discovery → preview → category → add; handles multiple discoveries, duplicates, errors
- OPML import as an optional onboarding/empty-state path (scope TBD — OQ-23)
- Loading, empty, error, offline, and session-expiry behaviors
- Manual-only refresh and no notifications of any kind
- Accessible gestures and keyboard support
- Installable PWA shell with cached reading and offline action queueing

### Later (designed now where the UI depends on it)

- Full add-feed/feed-settings coverage behind progressive "More options"
- Edit existing feeds using the same form; feed management/unsubscribe
- Customisable swipe action mapping
- Better/cross-feed tagging and community taxonomies
- Manual tag correction and tag management
- Faceted rule-based content controls, suggested rules, and subscription levels
- Additional sources and content extraction options
- Curated starter feed list to help new readers find good feeds (later direction — OQ-40)

### Out of scope

- Unread counts, inbox-zero mechanics, streak gamification
- A dedicated read-later queue
- Algorithmic ranking, recommendations, or engagement optimisation
- Comments, social features, or sharing feeds
- Notifications or reminders of any kind
- Automatic content refresh, background fetching, or freshness cues
- Account creation, password management, or user administration inside the app for the FreshRSS-first release (administrators use FreshRSS and the identity provider). Every backend has users from the start; sign-in UX for future local/self-hosted backends is designed with those backends.

## Success criteria

Design-phase success means the flows are unambiguous enough to drive implementation choices without inventing behavior mid-build. Product success will be judged by:

- **Calmness:** no unread count exists anywhere; users can describe the Feed as a menu, not a task list.
- **No interruptions:** the app sends no notifications; reopening restores the same view; new content arrives only when the reader refreshes.
- **Clarity of state:** users can explain the difference between read, starred, and dismissed after one use.
- **Trust in dismissal:** dismissed cards never appear in an active list, and users can find and restore one from the Dismissed page.
- **Sense of control:** readers can explain and use Show read, First X per feed, Include in Feed, and Source view; capped items are findable and no state is unexpectedly changed.
- **Onboarding:** a first-time reader adds a feed and reaches the Feed quickly; the welcome and first-feed screens feel calm and premium; skipping is effortless; returning readers with feeds see no onboarding.
- **Gesture discoverability:** first-time users can find how to dismiss or star without instruction; every gesture also has a visible control.
- **Low-friction triage:** clearing noise takes one gesture and a glance, with immediate undo.
- **Add-feed confidence:** a user can add a typical blog in under a minute and understands what happened; advanced feed needs are reachable without cluttering the common path.
- **Speed perception:** lists appear immediately with skeletons or cached cards; actions feel instant; nothing jumps while reading.

## Assumptions

- The app encapsulates/abstracts the backend behind the approved Backend seam ([Backend seam](foundations/technical/seams/backend.md)). FreshRSS with SSO is first; an optional FreshRSS extension stores user preferences server-side. Future fully local and fully self-hosted backends implement the same seam.
- Every backend has users from the start, just like FreshRSS. For the FreshRSS-first release, identity and accounts are managed externally by the administrator via SSO; the app never creates accounts. Future backend sign-in UX is designed later.
- Automatic tagging assigns tags to articles; how tags are generated is not part of the reader's UX contract. The reader never has to file or tag manually.
- All state in this design (read, starred, dismissed, tags, content controls, onboarding choices) is durable per user. Preferences sync across sessions and devices when server-side user preferences are available; otherwise they are stored locally per user on the device (OQ-33). Features that say "persisted" or "synced" describe this user-visible behavior.
- Backend choices do not drive the UX design; the UX defines the capabilities the Backend seam must support.
- Visual direction is calm and nearly monochrome: warm low-chroma grays, content colour only from images/favicons, at most sparse functional accents, light/dark/system theme support, and continuous motion that respects reduced motion. See [Visual design system](foundations/visual/design-system.md).
- All screens are mobile-first; desktop and tablet are adaptations of the same model.

## Requirement → flow → screen traceability

| Requirement group | Primary flows | Primary screens | Mocks |
| --- | --- | --- | --- |
| AUTH-01–07 | F-01, F-02, F-13 | S-01, S-02, S-09 | M-01, M-18 |
| FEED-01–11 | F-03, F-04, F-18 | S-03, S-04, S-05, S-07, S-21 | M-02, M-05, M-06, M-07, M-16 |
| GEST-01–06 | F-07, F-08 | S-03, cross-cutting | M-03, M-04 |
| DIS-01–10 | F-07, F-09 | S-05, S-06 | M-05, M-08 |
| FAV-01–05 | F-08, F-09 | S-04 | M-07 |
| READ-01–06 | F-05, F-06 | S-06 | M-09 |
| TAG-01–07 | F-10 | S-07, S-08 | M-10, M-11 |
| ADD-01–10 | F-11, F-12 | S-10–S-14 | M-12–M-15 |
| ONB-01–09 | F-17 | S-17, S-18, S-10 | M-19, M-20, M-27 |
| CUR-01–12 | F-18, F-19 | S-19, S-20, S-21 | M-21, M-22, M-23 |
| A11Y / PLAT | Cross-cutting | All | Annotations in `mocks/README.md` |
| VIS-01–23 | Cross-cutting | All | All mocks in light and dark (M-24–M-26 dark examples) |
