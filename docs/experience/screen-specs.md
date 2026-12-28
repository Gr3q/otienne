# Screen specifications & information architecture

Visual mocks for all designed screens live in [mocks/index.html](../../mocks/index.html). This document specifies each screen's purpose, structure, content, states, and behavior. Interaction details are in [UX interaction specification](interaction-spec.md); colour, themes, typography, and motion are in [Visual design system](../foundations/visual/design-system.md). Content controls are detailed in [Content controls](content-controls.md); onboarding in [Onboarding](onboarding.md).

---

## Information architecture

```mermaid
flowchart LR
    Start[App launch] --> SSO{Signed in?}
    SSO -- no --> S01[S-01 Sign in / SSO redirect]
    SSO -- no, auth error --> S01B[S-01 Sign in error state]
    SSO -- yes, first run no feeds --> S17[S-17 Onboarding Welcome]
    SSO -- yes, has feeds or skipped --> S03[S-03 Feed]
    S17 --> S10[S-10 Add feed: address]
    S10 --> S11[S-11 Choose feed]
    S11 --> S12[S-12 Preview & details]
    S10 --> S12
    S12 --> S13[S-13 More options / advanced]
    S12 --> S14[S-14 Feed added]
    S12 -. first feed in onboarding .-> S18[S-18 First-feed success]
    S18 --> S03
    S17 --> S03

    S03 <--> S23[S-23 Later]
    S03 <--> S04[S-04 Favourites]
    S03 <--> S05[S-05 Dismissed]
    S23 --> S06[S-06 Reader]
    S03 --> S06[S-06 Reader]
    S04 --> S06
    S05 --> S06
    S06 --> S07[S-07 Tag view]
    S03 --> S07
    S03 --> S08[S-08 Tags sheet]
    S08 --> S07
    S03 --> S09[S-09 Account menu / Sign out]
    S03 --> S19[S-19 Feed controls]
    S19 --> S20[S-20 Source controls]
    S03 --> S21[S-21 Source view]
    S04 --> S21
    S05 --> S21
    S06 --> S21
    S07 --> S21
    S19 --> S21
    S21 --> S20
    Any[Any screen] -.-> S02[S-02 Session expired dialog]
```

**Primary navigation:** Feed · Later · Favourites · Dismissed (four-item bottom navigation on mobile; left/top navigation on desktop).
**Global actions in list top bar:** Show read toggle · Feed controls (sliders) · Refresh (Feed, Tag view, Source view only) · Read later bookmark (Reader) · Tags sheet · Add feed (`+`) · Account menu.
**Reader/Tag/Source/Add feed/Onboarding** are pushed screens with Back returning to preserved origin state.

---

## Shared components

### List page shell (S-03, S-23, S-04, S-05, S-07, S-21)

```
┌──────────────────────────────────────────┐
│ 9:41                                  •  │
│ ┌──────────────────────────────────────┐ │
│ │ [Back] Feed [↻] [◉ Show read] [⚙] [🏷] [+] [○]│
│ └──────────────────────────────────────┘ │
│                                          │
│  ┌────────────────────────────────────┐  │
│  │ Source · 2h ago              [☆] ⋯ │  │
│  │ Article title goes here over       │  │
│  │ up to three lines.                 │  │
│  │ Short excerpt from the article...  │  │
│  │ [design] [reading]                 │  │
│  │ ▬▬▬▬▬▬▬▭▭▭▭▭  In progress          │  │
│  └────────────────────────────────────┘  │
│  ...                                     │
│                                          │
│ ┌──────────────────────────────────────┐ │
│ │ Feed    Later    Favourites    Dismissed │ │
│ └──────────────────────────────────────┘ │
└──────────────────────────────────────────┘
```

Components:
- **Top bar:** page title; in Tag view a Back button and `#tag`; in Source view a Back button and source name; Show read toggle; **Refresh** icon button (Feed, Tag view, Source view only); **Feed controls** (sliders icon; Feed, Later, and Favourites); Tags icon button; Add feed button; Account avatar.
- **Card:** source line (favicon optional, source name as a button opening Source view, relative time), title, optional excerpt, tag chips, star button, overflow button, read marker / quiet progress line for in-progress items, small bookmark glyph when deferred.
- **Snackbar:** bottom above nav; message + Undo action; live region.
- **New articles pill:** top-center below top bar, appears only when an explicit refresh finds new cards while scrolled down; text only, no number.
- **Offline/refresh banner:** slim strip below top bar; offline banner is automatic; refresh-failure banner has Try again.
- **Refresh status:** transient status ("Refreshing…", "Up to date") below the top bar or in a live region; text only, no counts or timestamps.
- **Empty/error/loading states:** replace card list; keep top bar and bottom nav available.
- **Swipe underlay:** card translation reveals icon+label; see interaction spec.

### Buttons & labels
- Icon-only buttons always have accessible labels/tooltips.
- Primary actions are filled (e.g., Add feed, Sign in, Try again); secondary are subtle outlined/text.
- Destructive actions in dialogs are clearly labelled (e.g., "Sign out", "Unsubscribe") not just "OK".

### Tag chip
- Small rounded pill, neutral surface, `#` indicated by styling or text; tapping opens Tag view. Minimum 44 px touch target via padding (visual chip can be smaller). On cards max two chips; in Reader all chips wrap.

---

## S-01 — Sign in / SSO redirect

**Purpose:** Get the reader through single sign-on with minimal friction and clear failure recovery. There is no local login form.

**States:**

| State | Layout & content |
| --- | --- |
| Redirecting (default) | Centered app mark/name; heading "Signing you in…"; short line "Taking you to your organisation's sign-in."; subtle progress indicator (non-blocking); no form fields. |
| Cancelled/denied | Same minimal shell; heading "Sign-in wasn't completed"; body "You can try again whenever you're ready."; primary "Try again"; secondary "Need help?" link/text pointing to administrator. |
| Account not authorised | "Access isn't set up for this account"; body "Your sign-in worked, but this account isn't enabled for Calmfeed yet. Contact your administrator to get access."; primary "Try again"; secondary "Sign out" (clears SSO session / tries another account). |
| Network/unreachable | "Couldn't reach sign-in"; body "Check your connection and try again."; primary "Try again"; secondary optional details disclosure. |
| Signed out (after sign-out) | Same shell; heading "You're signed out"; body "Sign in with your organisation account to continue."; primary "Sign in". |

**Behavior:** on load with no session, automatically begins redirect (or offers "Sign in" if returning from sign-out/cancel so user initiates). No password, registration, or forgot-password UI. No private content preview.

---

## S-02 — Session expired dialog

**Overlay over the current screen**, preserving underlying context.

- Title: "Your session expired"
- Body: "Sign in again to continue where you left off."
- Primary: "Sign in" (goes to SSO and returns to preserved context)
- Secondary: "Not now" (closes dialog; cached content remains visible read-only; next sync action prompts again)
- If an action triggered the expiry (e.g., dismiss), explain: "Sign in again to save this change." After re-auth, retry or clearly confirm outcome.
- Focus trapped in dialog; Escape = Not now; focus returns to trigger.

---

## S-03 — Feed (main card list)

**Purpose:** Calm, newest-first menu of non-dismissed, non-deferred articles from included source feeds (shaped by Show read and First X per feed). No unread counts.

**Top bar:** title "Feed"; Refresh; Show read toggle; Feed controls (sliders); Tags button; Add feed (+); Account menu.
**Bottom nav:** Feed (selected), Later, Favourites, Dismissed.

**Card content:**
- Source feed name (as a button opening Source view) + relative time (e.g., "Field Notes · 3h ago") + compact reading metadata when content is available and it fits (e.g., "· 6 min · 1.2k words"); source truncates first if needed and word count falls back to Reader only on very narrow layouts. Favicon shown if available; no broken icon if unavailable (fallback initial/glyph).
- Title (max 3 lines; unread and in-progress full contrast; read muted + Read marker). Quiet progress line shown only for in-progress cards.
- Optional excerpt (max 2 lines).
- Up to two tag chips.
- Star button top-right: outline when not starred, filled when starred (monochrome). Always tappable.
- Overflow `⋯` top-right: Read later, Star/Unstar, Dismiss, Mark as read/unread.

**States:**

| State | Content |
| --- | --- |
| Initial load (no saved view) | 4 skeleton cards + bottom nav/top bar. |
| Reopen / resume (saved view) | Restored exactly as left — same cards, order, filters, scroll, and states; no skeleton, no refresh. |
| Populated, Show read off | Unread and in-progress non-dismissed, non-deferred cards; in-progress cards show their quiet progress line. |
| Populated, Show read on | Mixed cards; read cards dimmed with Read marker; in-progress cards show progress; all in chronological order. |
| New items available while scrolled | Text pill "New articles" at top, only after an explicit refresh while scrolled down (tap scrolls to top and inserts). |
| Empty — no feeds | Heading "Nothing here yet"; copy "Add your first feed to start building a calm reading list."; primary **Add a feed**. (On first run, Welcome S-17 precedes this.) |
| Empty — all caught up | Heading "You're all caught up"; copy "Nothing new right now. Take a break, or look back at what you've read."; actions **Show read** (primary) and **Add a feed** (text). |
| Empty — Show read on, no cards | "No articles yet"; copy "When your feeds publish something, it will show up here."; action Add a feed. |
| Empty — no sources included | Heading "No sources are included in Feed"; copy "Turn a source back on in Feed controls to see its articles here."; action **Open Feed controls**. |
| Empty — waiting for first articles | Heading "Your feed is ready"; copy "Nothing has arrived yet. New articles will show up here after you refresh."; actions **Refresh** (primary), View Feed controls (text). |
| Error — no cache | "Couldn't load your feed."; copy "Check your connection and try again."; **Try again**. |
| Error — with cache | Inline banner "Couldn't refresh. Showing saved articles." + Try again. |
| Offline | Slim banner "Offline — showing saved articles"; cached cards; pending actions indicated subtly. |
| Refresh loading | Refresh control busy; existing content stays; "Refreshing…" announced. |
| Refresh result | New cards at top or "New articles" pill while scrolled; zero new cards shows transient "Up to date". |

**Interactions:**
- Tap source name/favicon = open Source view (S-21).
- Swipe left = Dismiss (underlay "Dismiss"); swipe right = Read later (underlay "Read later").
- Tap card = open S-06 Reader (opening leaves unread at top until meaningful scroll; in-progress resumes).
- Tap tag chip = open S-07 Tag view.
- Tap star = toggle star; Tap Read later via right swipe or card overflow.
- Tap overflow = bottom sheet menu.
- Tap Show read = toggle read visibility immediately.
- Tap Feed controls (sliders) = open S-19.
- Tap Tags = open S-08.
- Tap + = open S-10 Add feed.
- Tap avatar = S-09 Account menu.
- Tap Refresh = explicit refresh (also available by pulling down at the top on touch, `r` on desktop, or Refresh in empty states).

**Mocks:** `M-02` (default), `M-03`/`M-04` (swipe), `M-05` (after dismiss + toast), `M-06` (Show read on), `M-16`/`M-17`/`M-18` (empty/offline/expired), `M-21` (Feed controls), `M-24` (dark theme), `M-27` (first populated list hint), `M-30` (in-progress cards), `M-31` (card reading metadata).

---

## S-04 — Favourites

**Purpose:** Library of starred, non-dismissed articles. Same card list shell as Feed; no unread counts.

- Top bar title "Favourites"; Show read toggle (default **on**); Feed controls (sliders); Tags; Add feed; Account. No Refresh control: favourites change through reader actions and state sync, not new arrivals.
- Bottom nav: Favourites selected.
- Content: starred, non-dismissed cards, newest first. Reading state and progress shown; Show read defaults on; deferred cards remain visible here (starred and deferred).
- Swipe left = Dismiss (card leaves with Undo; hidden from Favourites and all active lists).
- Swipe right = Read later / Remove from Later; card stays in Favourites and toggles its Later state.
- Visible star button toggles unstar (card leaves with **"Removed from favourites · Undo"**). On unstar, reading state, progress, defer, and dismiss state are unchanged.
- Empty state: heading "No favourites yet"; copy "Tap the star on any card to keep something here."; action **Go to Feed**.
- Loading/error/offline states same patterns as Feed (cached cards, skeletons, Try again, offline banner).
- Reader open/return behaves as Feed (scroll preserved; read card remains in place until explicit refresh).

**Mocks:** `M-07`.

---

## S-05 — Dismissed

**Purpose:** The only place dismissed cards appear; lets the reader review and restore them.

- Top bar title "Dismissed"; Show read toggle (default **on**); Tags; Add feed; Account. No Refresh control: dismissed cards come from reader actions and state sync, not new arrivals.
- Bottom nav: Dismissed selected.
- Content: dismissed cards, newest dismissed first. Same card layout: source, time, title, excerpt, tags, star button, overflow. Reading state, progress line, read-later bookmark glyph, and star state remain visible. A subtle "Dismissed" context label may appear in the meta line (e.g., "Dismissed · Field Notes") to remind that these are hidden elsewhere; keep quiet.
- Actions:
  - Swipe left (contextual) = **Restore** (monochrome underlay with icon + "Restore"); card leaves Dismissed with *"Restored · Undo"* snackbar.
  - Swipe right = Read later / Remove from Later (card stays on Dismissed; bookmark state updates; snackbar).
  - Overflow menu: Read later/Remove from Later, Star/Unstar, Restore, Mark as read/unread.
  - Card tap opens Reader; opening unread stays unread until a meaningful scroll moves it to in progress; opening in-progress resumes; finishing marks read (affects visibility with Show read on Dismissed).
  - Explicit **Restore** button/menu item always available for non-gesture use. Visible star button still toggles star.
- Empty state: heading "Nothing dismissed"; copy "Swipe left on a card you don't want to see again. You can always find it here."; action **Go to Feed**.
- Loading/error/offline states as Feed. No "Clear all dismissed" bulk action in first release (out of scope).

**Mocks:** `M-08`.

---

## S-23 — Later

**Purpose:** One home for articles saved for later and long reads still in progress. Two separate sections, no counts, no pressure.

- **Entry:** fourth bottom-nav destination **Later** (Feed / Later / Favourites / Dismissed).
- **Top bar:** title "Later"; Show read toggle (default **on**); Feed controls (sliders); Tags; Add feed; Account. No Refresh control (Later changes through reader actions and state sync).
- **Layout:** single calm card list with two sections:
  - **Read later** — explicitly deferred, non-dismissed articles (unread, in progress, or read); newest saved first. Read later items remain here until explicitly removed, even after being read.
  - **In progress** — started, unfinished, non-dismissed articles that are not explicitly deferred; most recently read first. These also remain in Feed and other eligible lists in their normal position.
  - No article appears in both sections. Empty sections are hidden; if both are empty, show the empty state.
- **Card content:** same as Feed, including quiet progress line for in-progress items and Read marker for finished items. Deferred items in Read later keep their reading state and progress; finished items remain until removed.
- **Actions:**
  - Tap card = open Reader; unread stays unread at top until meaningful scroll, in-progress resumes, finished opens at top.
  - Swipe left = Dismiss (moves to Dismissed only; Undo).
  - Swipe right = Read later/Remove from Later (Read later: removes from Read later with *"Removed from Later · Undo"*; In progress: saving moves it to Read later with *"Saved to Later · Undo"*).
  - Overflow menu: Read later/Remove from Later, Star/Unstar, Dismiss, Mark as read/unread.
  - Visible star button toggles favourite.
  - No Refresh control; no counts; no progress percentages.
- **States:**
  - Initial load: skeleton cards if no saved view; otherwise restore as left with no automatic refresh.
  - Read later section only / In progress section only / both / empty.
  - Empty: heading **"Nothing in Later yet"**; copy **"Open an article to start it, or swipe right on a card to save it for later."**; action **Go to Feed**.
  - Offline: cached cards, pending actions; progress/reading updates queue.
  - Error/loading same patterns as Feed.
- **Show read:** default on; off hides finished/read cards in both sections (unread and in progress stay).
- **Accessibility:** sections use real headings with accessible names ("Read later", "In progress"); progress states exposed without percentages; swipe actions have visible overflow/bookmark equivalents; no counts.
- **Mocks:** `M-28` (Later), `M-29` (Reader progress/resume).

---

## S-06 — Article Reader

**Purpose:** Comfortable reading view with quiet state controls.

**Layout:**

```
┌──────────────────────────────────────────┐
│ 9:41                                  •  │
│ ┌──────────────────────────────────────┐ │
│ │ [←]             [🔖] [☆]      [⋯]   │ │
│ └──────────────────────────────────────┘ │
│                                          │
│  Field Notes · 12 Mar 2026 · 6 min · 1.2k w │
│  [design] [typography] [reading]         │
│                                          │
│  The quiet architecture of reading       │
│  ─────────────────────────────────────   │
│                                          │
│  Article body text in a comfortable      │
│  measure. Headings, lists, quotes,       │
│  images, and links are rendered cleanly. │
│                                          │
│  ...                                     │
│                                          │
│  Open original ↗                         │
└──────────────────────────────────────────┘
```

- **Top bar:** Back arrow (left); Read later bookmark, Star button, More `⋯` (right).
- **Meta:** source feed name, exact publication date/time (localised; relative for <24h optionally with full date accessible), estimated reading time and word count when content is available, all tag chips.
- **Title:** prominent readable heading in the content face.
- **Body:** readable typography (content face; measure roughly 50–75 chars, never above 80; see [Visual design system](../foundations/visual/design-system.md)), responsive images (max-width 100%), code blocks scroll horizontally, quotes/lists/tables/figures styled, safe external links. Content is read-only (no edit).
- **Reading progress:** slim, quiet progress indicator for in-progress articles (top edge or near bottom); no percentage, timer, or time-left text. On reopen, restore the saved reading position with a brief clear indicator that this is where you left off.
- **Open original:** clear secondary link; opens outside app in browser; present at bottom at minimum, optionally also in meta.
- **More menu:** Contents (when the article has multiple headings), Mark as read/unread, Dismiss, Open original.
- **Outline & footnotes:** Contents opens a quiet headings sheet; selecting scrolls to the heading and marks the current section. Footnote/endnote links open a readable note view or jump with a clear return-to-position control; Back returns to the article position.
- **States:**
  - Loading: skeleton title/meta/body if not cached.
  - Loaded: full article; unread opens at top and stays unread until meaningful scroll; in-progress restores saved position; read opens at top.
  - Reaching end / content fits without scrolling: marks read. No celebration or badge beyond the normal Read state.
  - Offline cached: content shown normally (global offline banner may not be inside Reader; show small note "Offline" or rely on list banner; decide: since Reader is full-screen, show a slim offline chip in the top bar or beneath meta if opened offline).
  - Content unavailable: metadata + tags + notice "This article isn't available offline. Try again when you're connected." with Retry (when online) and Open original.
  - Error loading: "This article couldn't be loaded." + Retry + Open original.
- **Back behavior:** returns to previous list preserving scroll/toggle/position; in-progress card remains in place with its progress line; a card that became read remains in place read-styled (not removed) until the next explicit refresh; opening from Later/Tag view/Favourites/Dismissed/Source view returns there.
- **Reading state:** unread stays unread at top; first meaningful scroll (about one viewport) moves to in progress; reaching end (or full article fits) → read; manual Mark as read/unread in More. No unread counts shown here either.
- **Reading settings:** typography, spacing, width, typeface, progress visibility, and immersive mode are controlled from Account → Reading settings (S-24), with a live preview. When immersive mode is on, tapping a non-link area toggles Reader chrome; scrolling never auto-hides it; Escape/keyboard focus reveals controls.
- **Word count & read time:** shown in metadata as quiet information (e.g., "6 min read · 1,240 words"), never as a countdown or time-left estimate; omitted when content is unavailable.
- **Read later bookmark:** toggles Read later/Remove from Later without changing reading state, progress, star, or dismiss; from Feed the card leaves on return with *"Saved to Later · Undo"*.
- **Dismiss from reader:** closes Reader, removes card from underlying list, snackbar Undo restores card without reopening reader.
- **Tag tap:** opens S-07 Tag view; Back returns to Reader.

**Mocks:** `M-09` (light), `M-25` (dark), `M-29` (reading progress and resume), `M-33` (contents/outline sheet).

---

## S-07 — Tag view

**Purpose:** Cross-feed list of non-dismissed articles carrying a tag.

- Same list shell as Feed.
- Top bar: **Back** arrow + title `#tagname` (tag name, no unread count); Refresh; Show read toggle (default off); Tags button; Add feed; Account. No Feed controls (Feed-only controls remain in Feed/Source view).
- Bottom nav: whichever primary section the user came from remains selected (or none if opened from Reader; Back returns to origin). To keep navigation predictable: bottom nav remains visible with Feed/Later/Favourites/Dismissed; if opened from Reader, Back returns to Reader; if from Feed/tags sheet, Back returns to previous screen.
- Content: non-dismissed cards with that tag across all source feeds, newest first. Same card layout, swipe left = Dismiss, swipe right = Read later/Remove from Later; reading state/progress and Show read apply. Deferred cards remain visible here.
- Dismissed cards never appear here; dismissing here removes from all active lists and shows Undo.
- Empty state: heading `#tagname`; copy "No articles with this tag right now." If Show read off and finished/read articles with the tag exist, add "Some finished articles are hidden." and Show read action. Secondary Back.
- Loading/error/offline as Feed; Refresh on the tag list behaves like Feed refresh.

**Mock:** `M-11` (and tag chips visible everywhere).

---

## S-08 — Tags sheet

**Purpose:** Browse and search all automatic tags without counts.

- Presentation: bottom sheet on mobile (swipe/drag handle, covers ~75% height, rounded top corners), popover/dialog on desktop.
- Header: title "Tags", close button.
- Search field at top: placeholder "Find a tag"; filters the list live as typed; clear button when non-empty.
- Content: alphabetical list of tag names (scrollable). No counts, no unread indicators, no dismissed-only tags.
- Row: tag name (e.g., `design`), chevron; tapping selects → closes sheet and opens S-07 Tag view. Minimum 44px rows.
- States:
  - Loading (if tags loading): skeleton rows.
  - Empty (no tags yet): "Tags will appear here automatically as articles arrive."
  - Search no results: "No tags match “query”." with Clear search action.
  - Error (tags unavailable): "Tags aren't available right now." + Try again; articles remain usable.
- Accessibility: focus moves to search field on open; Escape/close returns focus to Tags button; list rows are buttons; search has accessible label; no counts in accessible labels.
- Keyboard: Up/Down moves through rows; Enter selects; typing in search filters.

**Mock:** `M-10`.

---

## S-09 — Account menu & sign-out confirmation

**Purpose:** Minimal account/identity area; no settings bloat in first release.

- Trigger: avatar/initial button in top bar.
- Menu items:
  - Signed-in identity display (name/username/email as provided by sign-in; read-only).
  - **Appearance:** System (default) / Light / Dark (OQ-37; [Visual design system](../foundations/visual/design-system.md)).
  - **Reading settings** — opens S-24 (typography/layout presets, accessible options, preview, progress visibility, immersive mode).
  - If server-side preferences are unavailable (e.g., FreshRSS without the optional extension), a quiet note may appear: *"Preferences are saved on this device."* (OQ-33).
  - **Help** — gestures, reading progress, Read later, reading settings/immersive mode, Refresh controls (including `r`), and keyboard shortcuts; also opens with `?` on desktop.
  - Quiet privacy note: *"No tracking, no ads, no engagement optimisation. Your feeds and state stay with your chosen backend."*
  - "Install app" hint/action when not installed and install is available (optional).
  - **Sign out** (destructive style at bottom).
- Sign-out confirmation dialog:
  - Title "Sign out?"
  - Body "Cached articles and settings on this device will be removed. You'll need to sign in again to read."
  - If pending offline changes exist: add "1 change hasn't synced yet. Sign out anyway?" or block until sync choice (OQ-13).
  - Buttons: Cancel; **Sign out** (destructive).
- Behavior per F-02/AUTH-05/06. Loading state while signing out; error if identity provider sign-out fails (still clear local cache; explain).
- **Settings:** First release keeps settings inside this menu / minimal; no separate settings screen needed except future swipe customization and feed management.

---

## S-10 — Add feed: address entry

**Purpose:** Start a feed subscription with the lowest-friction input.

- Presentation: full-screen page/sheet on mobile ("Add a feed" with Close/Back on left); centred modal/page on desktop.
- Content:
  - Heading "Add a feed"
  - Helper: "Paste a website address and we'll look for its feed, or paste the feed address directly."
  - Text field: label "Website or feed address"; placeholder `example.com/feed`; input type URL-like, no autocapitalise/autocorrect; autofocus; accepts typed/pasted.
  - Optional inline "Paste" suggestion if clipboard contains a URL (user-initiated).
  - Primary button: **Continue** (disabled when empty; loading state "Looking for a feed…" with cancel).
  - Secondary: Cancel/Close.
- Validation: empty disabled; malformed shows inline "That doesn't look like a web address." and keeps focus; missing scheme accepted and normalized.
- Discovery results navigate to S-11 (multiple) or S-12 (one); errors stay here or navigate to error states within this screen (see F-11).
- Dirty state: URL typed then Close → confirm "Discard this feed?" [Keep editing] [Discard].
- Accessibility: heading as page title; field labelled; error linked; focus management; primary submits on Enter.

**Mock:** `M-12`.

---

## S-11 — Add feed: choose a feed

**Purpose:** Let the reader pick the right feed when a site exposes more than one.

- Header: Back arrow + "Choose a feed" (or title "We found more than one feed" in content).
- Intro: "We found more than one feed on this site. Choose the one you want to follow."
- List of candidate cards/rows (single select, tap to choose):
  - Feed title (prominent)
  - Site/domain + short description or latest item sample
  - Optional small "Feed" badge/type text (e.g., "RSS") only if helpful
- Tapping a candidate → S-12 Preview with that candidate selected. Back → S-10 with address retained (no data lost).
- States: error loading candidate details → inline retry; none impossible after arriving here.
- Empty isn't applicable; if candidate list loads progressively, show skeleton rows.

---

## S-12 — Add feed: preview & details

**Purpose:** Confirm the detected feed, customise basic details, and optionally open advanced options.

- Header: Back arrow + "Add a feed".
- **Preview block:**
  - Feed title (detected; prominent)
  - Site address (domain/URL)
  - Feed address (display, muted/truncated with copy/open icon? Keep simple: text available; copying optional)
  - Description (if provided by feed/site)
  - "Recent articles" mini-preview: 1–3 article titles from the feed (proves it's alive/correct)
- **Details fields:**
  - Feed name (text input, prefilled with detected title, editable; empty falls back to detected title / blocks empty).
  - Category: select/dropdown of existing categories (default Uncategorised) plus "+ New category…" inline row; selecting opens inline text input with Add/Cancel; new name validates non-empty/duplicate; created category becomes selected.
- **More options** disclosure (collapsed): row/card "More options" with chevron and summary text ("Defaults" or "Custom settings") → expands S-13 advanced sections inline or pushes S-13 page. On mobile, expanding inline accordions is simplest; spec uses S-13 as same page/section state. Mocks show both collapsed and expanded states.
- **Primary button:** Add feed (full-width bottom on mobile, right-aligned on desktop). Loading state "Adding…" disabled; blocks double-submit.
- **Secondary:** Back / Cancel.
- **Errors:** inline under fields; feed-level error banner near Add button; values preserved.
- **Already subscribed:** replaces form area with confirmation and actions.
- **Dirty state:** Back/Close with edits → confirm Discard [Keep editing] [Discard]. If no edits, Back returns to S-10 retaining URL or previous candidate list.
- Accessibility: fields labelled; category picker keyboard operable; disclosure button exposed with aria-expanded; preview article list has headings; errors announced.

**Mock:** `M-13` (preview basic).

---

## S-13 — Add feed: More options (advanced, long-term)

**Purpose:** Full FreshRSS add-feed parity behind progressive disclosure, with plain-language grouping and safe defaults.

- Presentation: expanded beneath S-12 fields or a separate pushed screen with sticky Add feed button and section nav; mobile single column; desktop centered max-width column with section accordions.
- Header: Back + "More options"; note "Leave anything unchanged to use the default."
- Sections (collapsed by default, each shows a one-line summary of custom state when set):
  1. **Feed details**
     - Feed name, website address, feed address
     - Category (same picker)
     - Visibility: "Show in your main feed" (on/off), or choices equivalent to FreshRSS's visibility levels in plain language
     - Importance: "Mark as important" (optional) with helper text
  2. **Access & fetching**
     - Sign-in required: username, password (password visibility toggle, no autocomplete leak), "Test access" button + inline result
     - Timeout (seconds) with helper/default
     - Verify SSL certificate (on by default; disabling shows warning)
     - User agent, cookies, custom headers/request data (collapsible "Advanced request options" with helper text and placeholders only if exposed)
     - Feed type/format override (Auto-detect default; options like standard feed / web page / plain text)
  3. **Refresh & archiving**
     - Mute/active for automatic refresh (helper explains manual refresh still possible)
     - Refresh interval (use default / custom)
     - Archiving/purge policy (use default / custom retention; plain explanation of discovery-date deletion)
  4. **Content & cleanup**
     - Fetch full article when the feed is truncated (on/off)
     - Article content CSS selector (monospace field + helper "The page part containing the article"; "Preview" action shows extracted sample)
     - Elements to remove selector (helper "Parts of the page to strip, e.g. comments or ads")
     - Combine mode: replace feed content / before feed content / after feed content
     - Retrieval conditions (only fetch for matching articles; helper/search hint)
     - Per-feed fetch cookies/user agent if different (collapsible)
  5. **Rules & tags**
     - Incoming article rules: condition builder basics (keyword/title/author/expression) + action (mark read, star, add tag; further actions later) + "Preview matches" + "Apply to existing articles" (explicit confirmation)
     - Auto-tagging for this feed is on by default; per-feed auto-tag preferences and a fuller faceted rule builder are future surfaces (see [Content controls](content-controls.md))
     - Note: a fuller faceted rule builder is a separate future surface; this section remains consistent.
- **Footer/actions:** sticky Add feed (or Save changes when editing); "Reset all options" (confirmation) or per-section reset; Cancel/Back.
- **Validation:** inline per field; compact error summary near primary action; focus first invalid field; values survive errors/session expiry. Conditional fields show only when relevant (e.g., selector fields when full content is on).
- **Test/Preview:** credentials test result appears inline ("Access works" / "Couldn't sign in — check your details"); content preview shows sample extracted text or explains why nothing matched; never blocks saving other settings unless invalid.
- **Accessibility:** accordion headers are buttons with aria-expanded; helper text associated; error messages linked; keyboard order follows visual order; sticky footer doesn't cover focused fields (safe-area aware).

**Mock:** `M-14` (advanced expanded sample).

---

## S-14 — Add feed: success

**Purpose:** Confirm the subscription and offer a natural next action.

> If this is the reader's **first feed during onboarding**, show S-18 First-feed success instead of this screen. S-14 is the normal success screen for additional feeds or when onboarding was skipped.

- Content (centered or in-sheet):
  - Success icon (calm monochrome check)
  - Heading "Feed added"
  - Detail: feed title + "Added to <Category>" (or "Added to Uncategorised")
  - If advanced options set: subtle line "Your custom options were saved."
  - Primary: **Done** (returns to the screen invoked from, usually Feed; scroll preserved)
  - Secondary: **Add another** (returns to S-10 with URL cleared, category remembered)
- No unread counts, no feed counts.
- If user adds another, previous success not required to be revisited; new posts appear after the reader refreshes.
- Failure never reaches this screen; stays on S-12/S-13 with errors.

**Mock:** `M-15`.

---

## S-15 — Feed management (later)

Placeholder scope so future flows stay consistent with patterns above. Reached from future Settings / Add feed area / long-term account/settings; not part of MVP.

- List of subscribed source feeds grouped by category, each with name, site/feed address, status (active/muted), actions (Edit, Unsubscribe).
- Edit opens S-12/S-13 prefilled; save confirmation.
- Unsubscribe confirmation dialog: title "Unsubscribe from <feed>?"; explains feed and articles removed from active lists (and any local cached copies), no undo except re-adding; buttons Cancel / Unsubscribe.
- Add feed uses S-10–S-14.
- Search/filter feeds for large lists.

## S-16 — Settings (later)

Also placeholder; first release keeps account/sign-out in S-09. Later settings can live as a simple page:
- Account (identity, sign out)
- Appearance (System / Light / Dark; text size and reduced motion follow system defaults — see [Visual design system](../foundations/visual/design-system.md))
- Reading settings (S-24: typography/layout presets, accessible options, progress visibility, immersive mode)
- Reading (default Show read toggles per page; open behaviour defaults already fixed)
- Feed controls (link to S-19; Show read, First X per feed, Include in Feed, Your sources)
- Swipe actions (F-16)
- Feeds (S-15)
- Tags & auto-tagging preferences (later)
- Keyboard shortcuts help
Follow same progressive disclosure and plain-language rules.

---

## S-17 — Onboarding: Welcome

**Purpose:** A calm, visual first screen that sets the tone and leads straight to adding a first feed. One screen — not a carousel.

**Layout (mobile-first; centred single column, generous whitespace):**

```
┌──────────────────────────────────────────┐
│ 9:41                                  •  │
│                                          │
│                                          │
│              [ calm mark ]               │
│                                          │
│            A quieter way to read         │
│                                          │
│    Your feeds, without the scoreboard.   │
│    No unread counts — just what's new,   │
│    a swipe to clear the noise, and a     │
│    place for what you love.              │
│                                          │
│   ┌──────────────────────────────────┐   │
│   │       Add your first feed        │   │
│   └──────────────────────────────────┘   │
│          Import feeds (if in scope)      │
│                                          │
│               Maybe later                │
└──────────────────────────────────────────┘
```

- **Content:** brand mark/illustration; heading **"A quieter way to read"**; support line **"Your feeds, without the scoreboard. No unread counts — just what's new, a swipe to clear the noise, and a place for what you love."**; primary **Add your first feed**; secondary **Import feeds** (only when OPML import is in scope; OQ-23); exit link **Maybe later** (wording OQ-24). No principle strip; gesture help waits until cards are visible.
- **No** form fields, theme picker, notification prompt, account links, or sign-up.
- **Motion:** gentle fade/entrance; reduced motion snaps instantly. Decorative mark has aria-hidden; text carries meaning.
- **Accessibility:** heading focus on appear; primary action prominent in focus order; touch targets ≥44 px; contrast AA; exit link reachable.
- **States:** default; transition out (to Add feed, Import, Maybe later). Offline/auth/error states are handled by S-01/S-02/Add feed, never by blocking Welcome with a dead end.
- **Mock:** `M-19`.

---

## S-18 — Onboarding: first-feed success

**Purpose:** Confirm the first feed calmly and get out of the way. No tutorial, gesture hint, or settings question.

**Layout (centred single column; scrolls on small screens):**

```
┌──────────────────────────────────────────┐
│ 9:41                                  •  │
│                                          │
│                  ✓                       │
│        Your first feed is in.            │
│              Field Notes                 │
│  New articles will appear in your Feed   │
│            when you refresh.             │
│                                          │
│   ┌──────────────────────────────────┐   │
│   │          Start reading           │   │
│   └──────────────────────────────────┘   │
│              Add another feed            │
└──────────────────────────────────────────┘
```

- **Content & states:**
  - Confirmation: monochrome check mark; heading **"Your first feed is in."**; feed title (fallback to domain if needed); **"New articles will appear in your Feed when you refresh."** If items already exist, optionally **"It's already got something for you."**
  - Actions: primary **Start reading** → Feed; secondary **Add another feed** → S-10, then returns to S-18 for the new feed.
  - No gesture hint, tour, or content-limit question. The gesture hint appears once on the first populated list; First X per feed lives in Feed controls.
- **Accessibility:** heading focus; buttons have clear labels; no auto-dismissing or timed motion; scrollable at 200% text scaling.
- **Edge states:** no articles yet → after Start reading, Feed shows "Your feed is ready" empty state (no automatic refresh); the gesture hint appears when cards first become visible. Offline → confirmation remains visible; failed feed never reaches S-18.
- **Mock:** `M-20`.

---

## S-19 — Feed controls sheet

**Purpose:** One calm place for the reader to control what appears in Feed: read visibility, how many newest articles each source adds, which sources are included, and opening source-level controls. This is where **How much from each feed?** lives (not onboarding).

**Presentation:** Bottom sheet on mobile (drag handle, ~85% height, scrollable), centred dialog/side panel on desktop. Traps focus; Escape/close returns focus to sliders icon.

**Layout:**

```
┌──────────────────────────────────────────┐
│                  ────                    │
│  Feed controls                       ✕   │
│                                          │
│  Reading                                 │
│  Show read                   [switch]    │
│  Off hides finished articles. Unread and │
│  in-progress articles stay visible.      │
│                                          │
│  Each feed                               │
│  Newest per feed                 First 5 ›│
│  Limits how many of the newest eligible  │
│  articles each source adds to Feed.      │
│  Older articles stay unread and are      │
│  always available from the source.       │
│                                          │
│  Your sources                            │
│  [ Find a source                         ]│
│  Field Notes        Default (All)     ›  │
│  The Quiet Web      First 5 · Included›  │
│  Common Room        Not in Feed       ›  │
│                                          │
│  Reset presentation settings             │
└──────────────────────────────────────────┘
```

- **Reading:** Show read row mirrors the top-bar toggle; same state; helper text; toggle accessible as switch; off hides finished/read and keeps unread + in progress.
- **Each feed → Newest per feed:** current global value shown as plain text (`All` by default; or `First 5` etc.); tapping opens a single-choice list with descriptions:
  - All — Show every article from each source
  - First 1 — The newest article from each source
  - First 3 — The newest 3 articles from each source
  - First 5 — The newest 5 articles from each source
  - First 10 — The newest 10 articles from each source
  - Custom… — opens numeric input "Articles per source"; validate positive whole number; error "Enter a whole number of 1 or more."; save when valid.
  - No count of hidden/unread items anywhere.
- **Your sources:** search field "Find a source" (shown when list long); rows with source name and plain summary (`All · Included`, `First 5 · Included`, `Not in Feed`, `Default (All)`), no counts; tapping row opens S-20 Source controls (with an option to open Source view). If no sources: "No sources yet. Add a feed to get started."
- **Reset presentation settings:** text action; confirmation dialog as copy in [Content controls](content-controls.md): resets Include in Feed and limits/overrides; does not touch reading state, progress, read later, star, dismiss, tags, or onboarding.
- **Behavior:** changes apply immediately and persist; on close Feed updates calmly with optional toast "Feed limit updated" (no count). If save fails: revert setting with clear message.
- **Accessibility:** sections announced by headings; controls roles; custom input numeric with validation linked/announced; source rows are buttons; no counts in accessible names.
- **Mocks:** `M-21` (light), `M-26` (dark).

---

## S-20 — Source controls

**Purpose:** Per-source presentation controls: include in Feed, newest-per-feed override, open Source view.

**Presentation:** Bottom sheet/dialog, one source. Header: source name + close.

**Layout:**

```
┌──────────────────────────────────────────┐
│                  ────                    │
│  Field Notes                        ✕   │
│                                          │
│  Include in Feed              [switch]   │
│  When off, this source's articles won't  │
│  appear in Feed. They stay available in  │
│  Tag views, Favourites, Later, Source    │
│  view.                                   │
│                                          │
│  Newest per feed                         │
│  Use default (First 5)               ›   │
│  Applies to Feed only. Older articles    │
│  stay unread and are always available    │
│  here. Later also keeps deferred items.  │
│                                          │
│  Open source view                    ›   │
└──────────────────────────────────────────┘
```

- **Include in Feed:** switch on by default; helper text; immediate save; no counts.
- **Newest per feed:** selector options `Use default (<global value>)`, `All`, `First 1`, `First 3`, `First 5`, `First 10`, `Custom…`; validation and helper same as S-19; override stored for this source; per-source reset by selecting Use default.
- **Open source view:** closes sheet and opens S-21 for this source.
- **Later:** Mute updates; Unsubscribe (separate confirmation in S-15).
- **Accessibility:** focus trapped/returned; switch and radio-list semantics; helper associated; no counts.
- **Mock:** `M-22`.

---

## S-21 — Source view

**Purpose:** Show all non-dismissed eligible articles from one source so capped or excluded items are always reachable; entry to Source controls.

**Layout:** Same list shell as Feed, with a compact top bar: Back + source name as title, Refresh, Show read toggle, sliders icon (Source controls). Bottom nav remains with origin section selected.

```
┌──────────────────────────────────────────┐
│ 9:41                                  •  │
│ [←] Field Notes  [↻] [○ Show read] [⚙]   │
│  Feed shows the newest 5 from this source.│
│  You're seeing everything here.  [Change]│
│                                          │
│  [ cards from this source, newest first ]│
│  ...                                     │
│                                          │
│ ┌──────────────────────────────────────┐ │
│ │ Feed    Later    Favourites    Dismissed │ │
│ └──────────────────────────────────────┘ │
└──────────────────────────────────────────┘
```

- **Content:** all non-dismissed cards from the source, newest first, **no First X cap**, Show read default **off** (toggle available; unread and in-progress stay), same card layout/actions (reading state/progress, read later, star, dismiss, overflow, tags; source name inside card is redundant but still opens the same view). Deferred cards remain visible here. Empty state: "No articles from this source right now." with Show read if relevant.
- **Notes:**
  - If a First X limit is active for this source: quiet inline note *"Feed shows the newest 5 from this source. You're seeing everything here."* + **Change** → S-20.
  - If the source is excluded from Feed: note *"Not included in Feed"* + **Include** action (turns Include in Feed on; confirmation note disappears).
  - Notes use plain setting values, never counts of hidden/unread items.
- **Behavior:** opening a card leaves unread at the top until a meaningful scroll moves it to in progress, or resumes an in-progress article; returning preserves scroll and progress. Refresh fetches new articles for this source and applies current controls. Dismiss removes from every active list and Source view with Undo; restore returns per eligibility (Later if deferred, Feed if eligible and not deferred, Favourites if starred). Back returns to origin (Feed/Later/Favourites/Dismissed/Tag/Reader/Feed controls).
- **Accessibility:** titled heading "Source view: Field Notes" or heading + back; notes are text with action buttons; list same semantics as Feed; focus returns to source name button on Back.
- **Mock:** `M-23`.

---

## S-22 — Help

**Purpose:** Durable place to re-find gestures, refresh controls, and keyboard shortcuts without adding tutorial overlays.

- **Entry:** **Help** in the Account menu (S-09); `?` shortcut opens it on desktop.
- **Presentation:** bottom sheet/dialog on mobile; centred dialog on desktop. Focus moves to the heading, traps inside, and returns to the opener on close/Escape.
- **Content:**
  - **Gestures:** swipe left to dismiss (Restore on Dismissed); swipe right to read later / remove from Later; tap to read. Star stays on the visible star button; every action has a menu/button alternative.
  - **Reading progress:** articles have three states — unread, in progress, read. An article stays unread at the top until a meaningful scroll starts in progress; long pieces resume where you left off with a quiet progress line; reaching the end marks read; Mark as read/unread is in the menu. Word count and estimated reading time are quiet metadata, not a countdown.
  - **Reading settings:** Account → Reading settings adjusts presets, text size, spacing, width, typeface, progress visibility, and immersive tap-to-toggle; outline (Contents) and footnotes are in Reader when available.
  - **Read later:** save from the Reader bookmark, card menu, or right swipe; saved items appear under Later → Read later; started-unfinished items appear under Later → In progress and stay in Feed.
  - **Refresh:** Refresh control in Feed, Tag view, and Source view; pull-to-refresh on touch as a shortcut; `r` on desktop. New articles appear only after an explicit refresh.
  - **Keyboard shortcuts:** the full desktop shortcut list.
- **Accessibility:** headings and lists use real semantics; no animated demo required; text-only explanation works without motion; no counts or freshness cues.

---

## S-24 — Reading settings

**Purpose:** Let the reader make long-form reading comfortable and accessible, with a live preview, without cluttering Reader chrome.

- **Entry:** Account menu (S-09) → **Reading settings**. Also linked from future Settings (S-16).
- **Presentation:** bottom sheet/dialog on mobile; centred dialog on desktop. Focus moves to heading, traps, and returns to Account menu on close/Escape.
- **Layout:**
  - **Live preview** at top: a short sample paragraph rendered in the current reading typeface, text size, line spacing, and measure; updates immediately.
  - **Reading presets:** Compact / Open / Relaxed (quick combinations of size, spacing, width; fine controls stay editable).
  - **Text size:** stepper or slider with labelled value; respects system scaling.
  - **Line spacing:** stepper or options; supports WCAG text-spacing overrides.
  - **Page width:** narrow / standard / wide; default keeps 50–75 character measure.
  - **Reading font:** selectable options including an accessibility-oriented face (final faces pending OQ-36 testing); preview updates.
  - **Show reading progress:** on by default. Off hides visual progress lines on cards and Reader; In progress state, Later → In progress, and resume position remain.
  - **Immersive reading:** **Tap page to show/hide controls** (default) or **Off**.
  - **Reset reading settings.**
- **Behavior:** changes apply immediately to the preview; saved per reader and synced when preferences sync are available; Reader respects the saved settings; no counts, stats, streaks, or time-left estimates. Settings do not change article content, reading state, or feed layout.
- **Accessibility:** controls keyboard/screen-reader operable; values and changes announced; preview accessible label; WCAG text-spacing/resize and contrast respected; reduced motion for preview changes; no focus trap on close.
- **Mock:** `M-32`.
