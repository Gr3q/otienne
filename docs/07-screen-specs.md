# 07 — Screen specifications & information architecture

Visual mocks for the first set of screens live in [mocks/index.html](../mocks/index.html). This document specifies each screen's purpose, structure, content, states, and behavior. Interaction details are in [06-ux-interaction-spec.md](06-ux-interaction-spec.md).

---

## Information architecture

```mermaid
flowchart LR
    Start[App launch] --> SSO{Signed in?}
    SSO -- no --> S01[S-01 Sign in / SSO redirect]
    SSO -- yes --> S03[S-03 Feed]
    SSO -- no, auth error --> S01B[S-01 Sign in error state]

    S03 <--> S04[S-04 Favourites]
    S03 <--> S05[S-05 Dismissed]
    S03 --> S06[S-06 Reader]
    S04 --> S06
    S05 --> S06
    S06 --> S07[S-07 Tag view]
    S03 --> S07
    S03 --> S08[S-08 Tags sheet]
    S08 --> S07
    S03 --> S09[S-09 Account menu / Sign out]
    S03 --> S10[S-10 Add feed: address]
    S10 --> S11[S-11 Choose feed]
    S11 --> S12[S-12 Preview & details]
    S10 --> S12
    S12 --> S13[S-13 More options / advanced]
    S12 --> S14[S-14 Feed added]
    Any[Any screen] -.-> S02[S-02 Session expired dialog]
```

**Primary navigation:** Feed · Favourites · Dismissed (bottom navigation on mobile; left/top navigation on desktop).
**Global actions in list top bar:** Show read toggle · Tags sheet · Add feed (`+`) · Account menu.
**Reader/Tag/Add feed** are pushed screens with Back returning to preserved origin state.

---

## Shared components

### List page shell (S-03, S-04, S-05, S-07)

```
┌──────────────────────────────────────────┐
│ 9:41                                  •  │
│ ┌──────────────────────────────────────┐ │
│ │ [Back]  Feed     [◉ Show read] [🏷] [+] [○]│
│ └──────────────────────────────────────┘ │
│                                          │
│  ┌────────────────────────────────────┐  │
│  │ Source · 2h ago              [☆] ⋯ │  │
│  │ Article title goes here over       │  │
│  │ up to three lines.                 │  │
│  │ Short excerpt from the article...  │  │
│  │ [design] [reading]                 │  │
│  └────────────────────────────────────┘  │
│  ...                                     │
│                                          │
│ ┌──────────────────────────────────────┐ │
│ │   Feed      Favourites     Dismissed │ │
│ └──────────────────────────────────────┘ │
└──────────────────────────────────────────┘
```

Components:
- **Top bar:** page title; in Tag view a Back button and `#tag`; Show read toggle; Tags icon button; Add feed button; Account avatar.
- **Card:** source line (favicon optional, name, relative time), title, optional excerpt, tag chips, star button, overflow button, read marker.
- **Snackbar:** bottom above nav; message + Undo action; live region.
- **New articles pill:** top-center below top bar, appears only when new cards arrive while scrolled down; text only, no number.
- **Offline/refresh banner:** slim strip below top bar; dismissible? offline banner is automatic; refresh-failure banner has Try again.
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

**Purpose:** Calm, newest-first menu of non-dismissed articles from all source feeds. No unread counts.

**Top bar:** title "Feed"; Show read toggle; Tags button; Add feed (+); Account menu.
**Bottom nav:** Feed (selected), Favourites, Dismissed.

**Card content:**
- Source feed name + relative time (e.g., "Field Notes · 3h ago"). Favicon shown if available; no broken icon if unavailable (fallback initial/glyph).
- Title (max 3 lines; unread full contrast; read muted + Read marker).
- Optional excerpt (max 2 lines).
- Up to two tag chips.
- Star button top-right: outline when not starred, filled gold when starred. Always tappable.
- Overflow `⋯` top-right: Star/Unstar, Dismiss, Mark read/unread.

**States:**

| State | Content |
| --- | --- |
| Loading (no cache) | 4 skeleton cards + bottom nav/top bar. |
| Loading (cache) | Cached cards immediately; subtle refresh indicator near top; no blocking. |
| Populated, Show read off | Unread non-dismissed cards only. |
| Populated, Show read on | Mixed cards; read cards dimmed with Read marker in chronological order. |
| New items available while scrolled | Text pill "New articles" at top (tap scrolls to top and inserts). |
| Empty — no feeds | Heading "Nothing here yet"; copy "Add your first feed to start building a calm reading list."; primary **Add a feed**. |
| Empty — all caught up | Heading "You're all caught up"; copy "Nothing new right now. Take a break, or look back at what you've read."; actions **Show read** (primary) and **Add a feed** (text). |
| Empty — Show read on, no cards | "No articles yet"; copy "When your feeds publish something, it will show up here."; action Add a feed. |
| Error — no cache | "Couldn't load your feed."; copy "Check your connection and try again."; **Try again**. |
| Error — with cache | Inline banner "Couldn't refresh. Showing saved articles." + Try again. |
| Offline | Slim banner "Offline — showing saved articles"; cached cards; pending actions indicated subtly. |
| Refresh loading | Pull-to-refresh indicator; top refresh control spins; existing content stays. |

**Interactions:**
- Swipe left = Dismiss (with underlay "Dismiss"); swipe right = Star/Unstar (underlay "Star"/"Unstar").
- Tap card = open S-06 Reader.
- Tap tag chip = open S-07 Tag view.
- Tap star = toggle star.
- Tap overflow = bottom sheet menu.
- Tap Show read = toggle read visibility immediately.
- Tap Tags = open S-08.
- Tap + = open S-10 Add feed.
- Tap avatar = S-09 Account menu.

**Mocks:** `M-02` (default), `M-03`/`M-04` (swipe), `M-05` (after dismiss + toast), `M-06` (Show read on), `M-16`/`M-17`/`M-18` (empty/offline/expired).

---

## S-04 — Favourites

**Purpose:** Library of starred, non-dismissed articles. Same card list shell as Feed; no unread counts.

- Top bar title "Favourites"; Show read toggle (default **on**); Tags; Add feed; Account.
- Bottom nav: Favourites selected.
- Content: starred, non-dismissed cards, newest first. Read state shown; Show read toggle controls read visibility (default on).
- Swipe left = Dismiss (card leaves with Undo; hidden from Favourites and all active lists).
- Swipe right = Unstar (card leaves with *"Removed from favourites · Undo"*); star icon visible/tappable. On unstar, previous read/dismissed state unchanged.
- Empty state: heading "No favourites yet"; copy "Swipe right on a card or tap the star to keep something here."; action **Go to Feed**.
- Loading/error/offline states same patterns as Feed (cached cards, skeletons, Try again, offline banner).
- Reader open/return behaves as Feed (scroll preserved; read card remains in place until refresh).

**Mock:** `M-07`.

---

## S-05 — Dismissed

**Purpose:** The only place dismissed cards appear; lets the reader review and restore them.

- Top bar title "Dismissed"; Show read toggle (default **on**); Tags; Add feed; Account.
- Bottom nav: Dismissed selected.
- Content: dismissed cards, newest dismissed first (or newest published; specify: newest dismissed first so recent triage is easy to review). Same card layout: source, time, title, excerpt, tags, star button, overflow. Read state styling and star state remain visible. A subtle "Dismissed" context label may appear in the meta line (e.g., "Dismissed · Field Notes") to remind that these are hidden elsewhere; keep quiet.
- Actions:
  - Swipe left (contextual) = **Restore** (underlay "Restore", sage colour); card leaves Dismissed with *"Restored · Undo"* snackbar.
  - Swipe right = Star/Unstar (card stays on Dismissed; icon updates).
  - Overflow menu: Star/Unstar, Restore, Mark read/unread.
  - Card tap opens Reader; opening marks read (affects visibility with Show read on Dismissed).
  - Explicit **Restore** button/menu item always available for non-gesture use.
- Empty state: heading "Nothing dismissed"; copy "Swipe left on a card you don't want to see again. You can always find it here."; action **Go to Feed**.
- Loading/error/offline states as Feed. No "Clear all dismissed" bulk action in first release (out of scope).

**Mock:** `M-08`.

---

## S-06 — Article Reader

**Purpose:** Comfortable reading view with quiet state controls.

**Layout:**

```
┌──────────────────────────────────────────┐
│ 9:41                                  •  │
│ ┌──────────────────────────────────────┐ │
│ │ [←]                    [☆]      [⋯]   │ │
│ └──────────────────────────────────────┘ │
│                                          │
│  Field Notes · 12 Mar 2026               │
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

- **Top bar:** Back arrow (left); Star button (right); More `⋯` (right).
- **Meta:** source feed name, exact publication date/time (localised; relative for <24h optionally with full date accessible), all tag chips.
- **Title:** prominent serif/readable heading.
- **Body:** readable typography (max measure ~65–72 chars), responsive images (max-width 100%), code blocks scroll horizontally, quotes/lists/tables/figures styled, safe external links. Content is read-only (no edit).
- **Open original:** clear secondary link; opens outside app in browser; present at bottom at minimum, optionally also in meta.
- **More menu:** Mark as unread/read, Dismiss, Open original.
- **States:**
  - Loading: skeleton title/meta/body if not cached.
  - Loaded: full article.
  - Offline cached: content shown normally (global offline banner may not be inside Reader; show small note "Offline" or rely on list banner; decide: since Reader is full-screen, show a slim offline chip in the top bar or beneath meta if opened offline).
  - Content unavailable: metadata + tags + notice "This article isn't available offline. Try again when you're connected." with Retry (when online) and Open original.
  - Error loading: "This article couldn't be loaded." + Retry + Open original.
- **Back behavior:** returns to previous list preserving scroll/toggle/position; card remains in place read-styled (not removed) until next refresh; opening from Tag view/Favourites/Dismissed returns there.
- **Mark read:** on open. No unread counts shown here either.
- **Dismiss from reader:** closes Reader, removes card from underlying list, snackbar Undo restores card without reopening reader.
- **Tag tap:** opens S-07 Tag view; Back returns to Reader.

**Mock:** `M-09`.

---

## S-07 — Tag view

**Purpose:** Cross-feed list of non-dismissed articles carrying a tag.

- Same list shell as Feed.
- Top bar: **Back** arrow + title `#tagname` (tag name, no unread count); Show read toggle (default off); Tags button; Add feed; Account.
- Bottom nav: whichever primary section the user came from remains selected (or none if opened from Reader; Back returns to origin). To keep navigation predictable: bottom nav remains visible with Feed/Favourites/Dismissed; if opened from Reader, Back returns to Reader; if from Feed/tags sheet, Back returns to previous screen.
- Content: non-dismissed cards with that tag across all source feeds, newest first. Same card layout, swipe left = Dismiss, swipe right = Star/Unstar; read state/toggle show read.
- Dismissed cards never appear here; dismissing here removes from all active lists and shows Undo.
- Empty state: heading `#tagname`; copy "No articles with this tag right now." If Show read off and read articles with the tag exist, add "Some read articles are hidden." and Show read action. Secondary Back.
- Loading/error/offline as Feed.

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
  - Signed-in identity display (name/username/email as provided by SSO; read-only).
  - "Install app" hint/action when not installed and install is available (optional).
  - "Keyboard shortcuts" (desktop) / help link (optional).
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
     - Incoming article rules: condition builder basics (keyword/title/author/expression) + action (mark read, star, add tag; future actions per capability) + "Preview matches" + "Apply to existing articles" (explicit confirmation)
     - Auto-tag preferences for this feed if tagging capability offers per-feed controls (e.g., allow/disallow or profile choice) — otherwise no controls here
     - Note: a fuller faceted rule builder is a separate future surface; this section remains consistent.
- **Footer/actions:** sticky Add feed (or Save changes when editing); "Reset all options" (confirmation) or per-section reset; Cancel/Back.
- **Validation:** inline per field; compact error summary near primary action; focus first invalid field; values survive errors/session expiry. Conditional fields show only when relevant (e.g., selector fields when full content is on).
- **Test/Preview:** credentials test result appears inline ("Access works" / "Couldn't sign in — check your details"); content preview shows sample extracted text or explains why nothing matched; never blocks saving other settings unless invalid.
- **Accessibility:** accordion headers are buttons with aria-expanded; helper text associated; error messages linked; keyboard order follows visual order; sticky footer doesn't cover focused fields (safe-area aware).

**Mock:** `M-14` (advanced expanded sample).

---

## S-14 — Add feed: success

**Purpose:** Confirm the subscription and offer a natural next action.

- Content (centered or in-sheet):
  - Success icon (calm sage check)
  - Heading "Feed added"
  - Detail: feed title + "Added to <Category>" (or "Added to Uncategorised")
  - If advanced options set: subtle line "Your custom options were saved."
  - Primary: **Done** (returns to the screen invoked from, usually Feed; scroll preserved)
  - Secondary: **Add another** (returns to S-10 with URL cleared, category remembered)
- No unread counts, no feed counts.
- If user adds another, previous success not required to be revisited; new post appears on next feed refresh.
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
- Appearance (theme, text size, reduce motion — respecting system defaults)
- Reading (default Show read toggles per page; open behaviour defaults already fixed)
- Swipe actions (F-16)
- Feeds (S-15)
- Tag preferences / auto-tag controls if backend capability exposes them
- Keyboard shortcuts help
Follow same progressive disclosure and plain-language rules.
