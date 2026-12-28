# 02 — Requirements & acceptance criteria

Requirement IDs are referenced by flows and screen specs. Priorities: **P0** = required for first release; **P1** = designed now, later release; **P2** = future idea.

Screen IDs (`S-xx`) and flow IDs (`F-xx`) are defined in [07-screen-specs.md](07-screen-specs.md) and [05-user-flows.md](05-user-flows.md).

---

## 1. Sign-in & session

| ID | Priority | Requirement |
| --- | --- | --- |
| AUTH-01 | P0 | Access is through the organisation's single sign-on. The app contains no account creation, password, or account-administration screens. |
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

## 2. Feed & card list

| ID | Priority | Requirement |
| --- | --- | --- |
| FEED-01 | P0 | No unread counts appear anywhere in the app: not on navigation, page headers, tag lists, cards, reader, browser/app icon, or messages. No unread-count API value is displayed. |
| FEED-02 | P0 | The Feed shows non-dismissed articles from all subscribed sources, newest first, in a single calm list. No algorithmic ranking, personalised score, or re-ordering by source. |
| FEED-03 | P0 | Each list page provides a **Show read** toggle. When off, read cards are hidden; when on, read cards are included. The toggle takes effect immediately without a full-page reload and its state is remembered for that page. Dismissed cards are never affected by this toggle and never appear outside the Dismissed page. |
| FEED-04 | P0 | A card shows: source feed name (and optional icon), publication time, title, optional short excerpt, zero or more auto-tag chips, the star indicator/button, and an overflow action menu. It never shows unread counts or any numeric badge. |
| FEED-05 | P0 | Read and unread cards are distinguishable without colour alone: unread titles use full contrast and normal weight; read cards are visibly muted and carry a subtle "Read" indicator/check. The read style must remain legible. |
| FEED-06 | P0 | Initial load uses skeleton cards, not a blocking spinner. If cached cards are available, they appear immediately and refresh quietly. |
| FEED-07 | P0 | Lists load progressively while scrolling. A visible retry/error state replaces a silently failed list. Empty states explain what is empty and offer a relevant next action. |
| FEED-08 | P0 | Refreshing is user-controlled (open/resume when stale, or pull/top-bar refresh) and never interrupts reading by jumping the list. If new cards arrive while the reader is scrolled down, show a text-only "New articles" indicator (no number) that scrolls to the top when tapped. |
| FEED-09 | P0 | Scroll position is preserved when opening an article and returning, switching tabs, or toggling Show read where possible (the card being read stays anchored). |
| FEED-10 | P0 | Returning to the app after it was put aside refreshes when stale, but does not auto-insert or reorder cards under the user's finger. |

**Acceptance criteria (FEED-01, FEED-03, FEED-07):**

- Given a list with 10 unread and 4 read non-dismissed articles, no number "10" or "14" appears in the app.
- Given Show read is off on Feed, when the user toggles it on, then read cards appear dimmed in chronological position without losing scroll position; toggling off hides them again. On Favourites, Show read defaults to on.
- Given the list cannot load, when loading fails, then the user sees an error message with a Try again action and previously loaded cached cards if any.

**Default Show read behavior (proposal for review — see OQ-02):**

- Feed and Tag views: **off** (hide read by default).
- Favourites and Dismissed: **on** (show all by default).
- The toggle is visible in the top bar of every list page and its state is remembered per page.

---

## 3. Card gestures & actions

| ID | Priority | Requirement |
| --- | --- | --- |
| GEST-01 | P0 | On touch screens, cards support horizontal swipe gestures. Default mapping: swipe left = Dismiss (or Restore on the Dismissed page); swipe right = Star / Unstar. In right-to-left layouts, the visual directions mirror while the actions stay in the same logical slots. |
| GEST-02 | P0 | A swipe begins only after horizontal movement clearly dominates vertical movement. Once started, the card follows the finger horizontally; vertical scrolling takes over if the gesture was vertical. Only one card can be mid-swipe at a time. |
| GEST-03 | P0 | While swiping, a coloured action underlay with both an icon and a text label is revealed. Releasing before the threshold returns the card to rest with no state change. Releasing past the threshold commits the action with a short, calm animation and optional haptic signal. |
| GEST-04 | P0 | Every swipe action has at least one non-gesture equivalent: the card's visible star button, overflow menu (Dismiss/Restore, Star/Unstar, Mark read/unread), and on desktop hover/focus action buttons plus keyboard shortcuts. |
| GEST-05 | P0 | Gestures respect reduced-motion preferences: movement is shortened or replaced with a simple fade/instant state change, while the action stays clear. |
| GEST-06 | P1 | Swipe actions are built on two action slots (leading/trailing or left/right) whose assigned actions can become configurable in a future settings screen without changing card behavior. |

**Acceptance criteria (GEST-02, GEST-03):**

- Given a card at rest, when the user scrolls vertically starting on the card, then no swipe action triggers and the list scrolls normally.
- Given the user drags a card left past the threshold, when they release, then the Dismiss action commits and the card collapses out with undo available.
- Given the user drags a card left below the threshold, when they release, then the card springs back and nothing changes.

---

## 4. Dismissed state

| ID | Priority | Requirement |
| --- | --- | --- |
| DIS-01 | P0 | Dismissing marks the article as dismissed without changing its read/unread or starred state. It can be triggered by swipe left on Feed, Favourites, or Tag views, by the card's overflow menu, or from the Reader menu. |
| DIS-02 | P0 | On dismissal, the card is removed from the current active list with a short animation and an **Undo** snackbar appears for about 6 seconds. Undo restores the card in its previous position and with its previous state. |
| DIS-03 | P0 | Dismissed articles never appear in Feed, Favourites, Tag views, or any other active list. The Dismissed page is the only place dismissed cards are shown. |
| DIS-04 | P0 | Dismissal is durable: it survives refresh, app restart, reinstall/sign-in on another device, and updates or re-publication of the article. Dismissed cards never resurface later in active lists. |
| DIS-05 | P0 | If dismissal fails (for example, offline or a server error), the card returns with a clear message and the action can be retried. If offline, the action appears as pending and commits when connectivity returns. |
| DIS-06 | P0 | When the user dismisses from inside the Reader, the Reader closes back to the previous list, the card is removed there, and the same Undo toast is shown. Undo restores the card without reopening the Reader. |
| DIS-07 | P0 | The Dismissed page shows all dismissed cards (subject to Show read), newest dismissed first, using the same card layout and actions. Dismissed cards can be starred/unstarred there. |
| DIS-08 | P0 | Restoring a dismissed card removes its dismissed state. The card returns to Feed (according to read state and Show read) and to Favourites if it is starred. Its previous read and star states are unchanged. |
| DIS-09 | P0 | Restoring is available from the Dismissed page via a Restore button/menu and via the contextual swipe action. After restoring, a short **Undo** snackbar (or equivalent) lets the user re-dismiss immediately. |
| DIS-10 | P1 | On the Dismissed page, the left swipe slot changes contextually from Dismiss to Restore. |

**Acceptance criteria (DIS-01, DIS-03, DIS-08):**

- Given an unread, starred card in Feed, when the user swipes left to dismiss, then the card disappears from Feed and from Favourites, and it appears on Dismissed still unread and starred.
- Given a dismissed card on Dismissed, when the user restores it, then it appears in Feed if unread (or if Show read is on when read) and in Favourites because it is starred, still unread and starred.
- Given a dismissed article whose publisher later edits it, when the feed refreshes, then the article does not reappear in Feed.

---

## 5. Favourites

| ID | Priority | Requirement |
| --- | --- | --- |
| FAV-01 | P0 | Swipe right on a card toggles its starred state. A visible star button also toggles it. Starring gives immediate visual feedback; failures roll back the icon and show a brief message. |
| FAV-02 | P0 | Favourites is a card list page showing all starred, non-dismissed articles, newest first, using the same card shell and controls as Feed. Show read defaults to on there. |
| FAV-03 | P0 | Unstarring from Favourites removes the card with an Undo snackbar. Unstarring from Feed or a Tag view leaves the card in place and updates its star icon. |
| FAV-04 | P0 | Dismissing a starred card hides it from Favourites as well; its starred state is kept and shown on the Dismissed page. Restoring returns it to Favourites. |
| FAV-05 | P0 | Starred state is durable and shared across sessions and devices. |

---

## 6. Reader

| ID | Priority | Requirement |
| --- | --- | --- |
| READ-01 | P0 | Tapping a card opens the Article Reader. Opening an article marks it read. The reader shows title, source feed, publication time, all auto-tags, article content, and an Open original action. |
| READ-02 | P0 | Reader header actions: Back, Star/Unstar, and a More menu containing Mark as unread/read, Dismiss, and Open original. Opening the original happens outside the app. |
| READ-03 | P0 | Going back returns to the same list, page state, and scroll position. A card that became read stays visibly in place (dimmed) until the next natural list refresh, even if Show read is off. It must not vanish from under the reader's eye. |
| READ-04 | P0 | Mark as unread is available from the Reader More menu and from the card overflow menu for read cards. It restores the unread style and returns the card to unread views on the next load. |
| READ-05 | P0 | If content is unavailable (offline/not cached), the reader still opens with whatever metadata/content is cached, explains what is missing, and offers Open original or Retry. Reading state still updates. |
| READ-06 | P0 | Opening and closing an article from Favourites, Dismissed, or a Tag view returns to that page, preserving its toggle and scroll state. |

---

## 7. Tags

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

## 8. Add feed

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

## 9. Accessibility, platform & performance

| ID | Priority | Requirement |
| --- | --- | --- |
| A11Y-01 | P0 | Every action available by swipe has a visible/focusable control or menu item. All interactive targets are at least 44×44 px. |
| A11Y-02 | P0 | Screen readers announce card state (unread/read/starred), tag names, removal actions, and Undo availability. Cards expose custom accessibility actions for Dismiss/Restore and Star/Unstar where supported. |
| A11Y-03 | P0 | Keyboard navigation reaches every control in a logical order; focus is visible. Dialogs/sheets trap focus and return it on close. Escape closes sheets/menus. |
| A11Y-04 | P0 | Text and UI colours meet WCAG AA contrast. Read/unread and actions are not conveyed by colour alone. Text respects system scaling. |
| A11Y-05 | P0 | Reduced motion preferences shorten or remove non-essential animation. |
| PLAT-01 | P0 | The app is an installable PWA with a standalone display and offline shell. It never displays unread counts in the document title, app icon badge, or notifications. |
| PLAT-02 | P0 | Cached cards are readable offline. State-changing actions made offline show a pending state and reconcile when back online; repeated taps never duplicate an action. |
| PLAT-03 | P0 | Mobile-first responsive layout with safe-area support; desktop/tablet shows a centred reading-width column with hover/focus actions and keyboard shortcuts. RTL layouts mirror direction while preserving logical action slots. |
| PLAT-04 | P0 | Visual feedback for gestures/buttons occurs immediately (optimistic UI). Failed changes roll back with an explanation. Loading uses skeletons/cached content; tag arrival and new-card indicators do not cause layout jumps. |
| PLAT-05 | P1 | No push notifications in first release; the app never sends unread-count notifications. |

---

## 10. Requirement → flow → screen traceability

| Requirement group | Primary flows | Primary screens | Mocks |
| --- | --- | --- | --- |
| AUTH-01–07 | F-01, F-02, F-13 | S-01, S-02, S-09 | M-01, M-18 |
| FEED-01–10 | F-03, F-04 | S-03, S-04, S-05, S-07 | M-02, M-05, M-06, M-07, M-16 |
| GEST-01–06 | F-07, F-08 | S-03, cross-cutting | M-03, M-04 |
| DIS-01–10 | F-07, F-09 | S-05, S-06 | M-05, M-08 |
| FAV-01–05 | F-08, F-09 | S-04 | M-07 |
| READ-01–06 | F-05, F-06 | S-06 | M-09 |
| TAG-01–07 | F-10 | S-07, S-08 | M-10, M-11 |
| ADD-01–10 | F-11, F-12 | S-10–S-14 | M-12–M-15 |
| A11Y / PLAT | Cross-cutting | All | Annotations in `mocks/README.md` |
