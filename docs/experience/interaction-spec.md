# UX interaction specification

This document defines behavior, gestures, state, feedback, and language. Visual design requirements (colour, themes, typography, motion) are in [Visual design system](../foundations/visual/design-system.md); screen layouts are in [Screen specifications](screen-specs.md) and [mocks/index.html](../../mocks/index.html).

---

## Article state model (user-visible)

Every article has four independent, user-visible attributes:

| Attribute | Values | Default | How it changes | Where it affects visibility |
| --- | --- | --- | --- | --- |
| **Read state** | unread / read | unread | Opening the Reader marks read. Reader/card menu can mark unread or read. | Show read toggle controls whether read cards appear in Feed, Favourites, Dismissed, Tag views, and Source views. |
| **Starred** | no / yes | no | Swipe right, star button, Reader star, menus. | Favourites list membership. Preserved regardless of read/dismissed. |
| **Dismissed** | no / yes | no | Swipe left on active lists, card/Reader menu, Dismissed page Restore. | **When dismissed: excluded from Feed, Favourites, Tag views, Source views, and every active list. Shown only on the Dismissed page.** |
| **Tags** | zero or more names | automatic | Assigned automatically; not editable in first release. | Chips on cards/Reader; Tag views and Tags sheet. |

### Visibility precedence

1. **Dismissed** is the strongest hiding state: a dismissed article never appears in Feed, Favourites, Tag views, or Source views, regardless of read/star state or Show read.
2. Dismissed articles appear **only** on the Dismissed page (subject to its Show read toggle).
3. **Include in Feed = off** removes a source only from the main Feed; the source and its articles remain in Favourites (if starred), Tag views, Source view, and Feed controls.
4. **Read** affects visibility only through Show read on non-dismissed lists (Feed, Tag view, Source view default to Only unread; Favourites and Dismissed default to show read).
5. **First X per feed** caps each source's contribution to the main Feed only; it never marks read/dismissed or hides items from other lists. Source view always shows everything eligible from that source.
6. **Starred** affects visibility only through Favourites membership (plus the star icon everywhere).
7. Dismissing **does not** mark an article read or unstar it. Restoring returns it to exactly its previous read/star state.
8. Full content-control precedence is specified in [Content controls](content-controls.md).

### State combinations (quick reference)

| Read | Starred | Dismissed | Feed (Show read off) | Feed (Show read on) | Favourites | Dismissed page |
| --- | --- | --- | --- | --- | --- | --- |
| unread | no | no | yes | yes | no | no |
| read | no | no | no | yes (dimmed) | no | no |
| unread | yes | no | yes | yes | yes | no |
| read | yes | no | no | yes (dimmed) | yes (dimmed) | no |
| any | any | yes | no | no | no | yes |

**Read later rule:** There is no separate read-later attribute. Leaving an article unread is the only way to keep it in the Feed. Starring is a favourite, not a queue.

---

## Card anatomy

Mobile card, top to bottom:

1. **Source line:** small favicon (optional if unavailable) + source feed name + publication time (relative on cards, e.g. "2h ago"; exact date/time available on hover/long-press/Reader). The source name/favicon is a button that opens the Source view for that source; tapping the rest of the card opens the Reader. The source button has its own accessible label and target (no nested interactive clash with the star/overflow buttons).
2. **Title:** up to 3 lines on mobile, serif or high-legibility font; unread = full contrast; read = muted.
3. **Optional excerpt:** up to 2 lines, muted; may be omitted by the feed.
4. **Tag row:** up to 2 tag chips; each chip is a tappable button labelled with the tag. No "+N" number; extra tags live in the Reader and Tags sheet. If an article has >2 tags, choose a stable order (e.g., most relevant/assigned order) and omit the rest.
5. **State/controls:** 
   - Read articles show a subtle **Read** check/label near the title metadata (not colour alone).
   - Starred cards show a filled star button in the top-right; unstarred show an outline star on hover/focus or always visible in muted style on touch (always visible is best for accessibility).
   - Overflow button (`⋯`) opens the card action sheet/menu with: Star/Unstar, Dismiss (or Restore on Dismissed), Mark read/unread (contextual). On desktop, hover/focus also reveals Dismiss and Star buttons directly.

**No numeric unread count or badge exists on any card.**

**Thumbnails:** none in the first release (keeps cards fast, calm, consistent, and avoids broken images). A future optional setting may enable small thumbnails; do not design layouts that require them.

**Card density:** comfortable spacing; cards are not interactive containers that block text selection? Card tap opens Reader. Interactive children (star, tag chips, overflow) stop propagation. Cards are keyboard focusable with visible focus ring.

---

## Navigation & list shell

### Mobile

- **Bottom navigation:** three destinations — **Feed**, **Favourites**, **Dismissed**. Each has an icon and text label. No count badges ever.
  - The selected destination is indicated by filled icon + label emphasis, not colour alone (also position/weight).
- **Top bar (list pages):**
  - Feed: page title, Refresh, Show read, Feed controls (sliders), Tags, Add feed, Account.
  - Favourites and Dismissed: page title, Show read, Feed controls (sliders; Favourites only), Tags, Add feed, Account. No Refresh control.
  - Tag view: Back, `#tag` title, Refresh, Show read, Tags, Add feed, Account.
  - Source view: compact top bar with Back, source name, Refresh, Show read, and sliders (Source controls) only; other navigation lives in the bottom nav/Feed.
  - Actions:
    - **Refresh** (circular-arrow icon; accessible label "Refresh articles"; on Feed, Tag view, and Source view only).
    - **Show read** toggle (eye icon; accessible label "Show read"; visually pressed when on).
    - **Feed controls** (sliders icon; accessible label "Feed controls"; opens S-19).
    - **Tags** button (tag icon; opens Tags sheet).
    - **Add feed** button (`+`; opens Add feed).
    - **Account** button (avatar/initial; opens Account menu with Help and Sign out).
  - On narrow screens, keep Show read, Feed controls, and Refresh directly accessible where offered; Tags, Add feed, and Account may collapse into a top-right overflow if truly needed, but the mock's compact row fits at 390 px. Desktop shows the same actions with labels/tooltips.
- **Snackbar:** appears above bottom navigation, full-width inset, with message + optional Undo action; auto-dismiss ~6s; does not block scrolling; accessible live region.
- **Restore:** opening or resuming restores the list exactly as left — same cards, order, filters, scroll position, and states; no automatic refresh.
- **Refresh:** explicit refresh is available on Feed, Tag view, and Source view via the top-bar Refresh control, pull-to-refresh at the top (optional touch shortcut), keyboard shortcut `r` (desktop), and Refresh in contextual empty states. Favourites and Dismissed have no refresh action. There is no refresh on launch, resume, reconnect, or in the background.
- **Refresh feedback:** while refreshing, existing cards stay and the Refresh control shows a busy state; announce *"Refreshing…"*. New cards at the top insert calmly; if scrolled away, keep position and show the text-only *"New articles"* pill (no number) which scrolls to top when tapped. If no new cards arrive, show a transient *"Up to date"* status. Failures show *"Couldn't refresh. Showing saved articles."* with Try again. Action-result feedback is allowed; ambient freshness cues (last-updated timestamps, "new since last visit", app-icon dots) are not.
- **Scroll behaviour:** scroll anchored to card; new articles pill at top only after an explicit refresh while scrolled away.

### Desktop / tablet

- Single centred column (max reading width ~680–760 px) for lists; wider viewport uses whitespace, not extra panels. This avoids doing too much.
- Persistent top bar with left navigation (Feed / Favourites / Dismissed), title, Refresh (on Feed/Tag/Source only), Show read toggle, Feed controls, Tags, Add feed, Account. Hover/focus reveals card action buttons; keyboard shortcuts active.
- Reader opens as a centred page/overlay; Back returns with scroll preserved.

### Touch safe areas

- Bottom navigation respects device safe-area inset; top bar respects status bar; sheets account for keyboard.

---

## Swipe gestures

### Default mapping (MVP)

| Direction (LTR) | On Feed / Favourites / Tag view | On Dismissed page |
| --- | --- | --- |
| Swipe **left** | **Dismiss** | **Restore** (contextual) |
| Swipe **right** | **Star / Unstar** | **Star / Unstar** |

- In RTL layouts, physical direction mirrors (start/end slots remain logical: leading action slot vs trailing action slot). The default logical model is: **trailing/destructive-ish slot = Dismiss (Restore on Dismissed); leading/positive slot = Star**.
- Future customization (P1/P2) lets the reader change actions assigned to each slot. Card behavior stays the same.

### Gesture mechanics

1. **Intent detection:** Only when horizontal movement dominates vertical (e.g., horizontal delta > vertical delta before a small movement threshold). Vertical intent scrolls the list and never triggers a swipe. Diagonal gestures resolve to the dominant axis.
2. **Follow:** Card translates horizontally with the finger (damped slightly near extremes); no simultaneous vertical drag.
3. **Underlay:** Revealed area is a monochrome neutral tone with both an icon and a text label (e.g., ✕ icon + "Dismiss", star icon + "Star"/"Unstar", restore icon + "Restore"). Icon, label, and swipe direction distinguish the action; no action relies on hue. See [Visual design system](../foundations/visual/design-system.md).
4. **Threshold:** Commit when dragged past ~40% of card width (or a fast flick past a smaller threshold). While below threshold, releasing snaps the card back with no state change.
5. **Haptic:** optional light haptic tick when crossing the commit threshold. Respect system settings.
6. **One card at a time:** starting a swipe cancels any other card's in-progress gesture. Scroll locks during an active horizontal swipe.
7. **Commit:**
   - Dismiss/Restore: card lifts/collapses horizontally and vertically; list closes the gap smoothly; snackbar with Undo appears.
   - Star/Unstar: card springs back to rest; star icon animates/fills or empties; on Favourites, unstar removes the card with Undo snackbar.
8. **Reduced motion:** replace sliding/collapse with a short fade or instant update while still showing the underlay/feedback clearly during drag; card removal still shows snackbar.
9. **Scroll vs swipe:** vertical scroll works starting from any card area including text and tag chips (chip taps are taps; careful with drag origin). Avoid swipe-hijack on horizontal tag chip rows (chips don't scroll horizontally; they wrap/limit max 2).
10. **Mouse/trackpad:** no drag-to-swipe requirement on desktop; hover/focus buttons and keyboard shortcuts are the primary mechanism. Swipe may work with touch on touchscreen laptops but is not required.

### Threshold feedback copy

- Underlay left: **Dismiss** (label appears progressively; at commit, snackbar reads *"Dismissed · Undo"*).
- Underlay right: **Star** / **Unstar** (label reflects action).
- Dismissed page left: **Restore** (snackbar *"Restored · Undo"*).

---

## Card action menu & non-gesture controls

For accessibility, keyboard, and users who dislike gestures, every card has:

- **Star button:** visible star icon top-right; toggles star/unstar; accessible label includes article title ("Star article: …" / "Unstar article: …").
- **Overflow menu (`⋯`):** opens a bottom sheet on mobile / dropdown or popover on desktop. Items:
  - Star / Unstar (duplicate entry for discoverability)
  - Dismiss (or **Restore** on Dismissed)
  - Read state: **Mark as read** (if unread, without opening) / **Mark as unread** (if read)
  - Cancel/close by tapping outside, Escape, or Close.
- **Reader More menu:** Mark as unread/read, Dismiss, Open original.
- **Desktop hover/focus actions:** reveal a Dismiss button (and star already visible) on the card; `Tab` reaches buttons in a logical order.

### Keyboard shortcuts (desktop)

| Key | Context | Action |
| --- | --- | --- |
| `j` / `k` or `↓` / `↑` | Card list | Move focus between cards |
| `Enter` / `o` | Focused card | Open Reader |
| `s` | Focused card / Reader | Toggle star |
| `d` | Focused card | Dismiss (Restore on Dismissed) |
| `r` | Feed, Tag view, Source view | Refresh articles |
| `u` | Focused card / Reader | Toggle read/unread |
| `Esc` | Reader / sheet / dialog | Close and return focus |
| `Tab` / `Shift+Tab` | Everywhere | Standard focus order |
| `?` | Global (desktop) | Open Help (gestures, refresh, keyboard shortcuts) |

Shortcuts do not conflict with browser/system shortcuts; on mobile keyboard support is optional.

---

## Read state behavior

- **Mark read on open:** Opening an article in the Reader marks it read as soon as the Reader opens. If the save fails, revert to unread and show a gentle message (F-15).
- **Visual difference:** Unread cards use full-contrast title; read cards use a muted tone (still meeting AA contrast) and a subtle **Read** marker (small check + label in metadata). Never rely on colour alone. No unread dot is required; the Read marker plus contrast is sufficient.
- **Returning to list:** The card the reader just read remains in its position (now read-styled) until the next explicit refresh, even if Show read is off. This avoids disorienting disappearance under the reader's eye.
- **Toggling read manually:** Card menu allows Mark as read/unread; Reader More allows Mark as unread (and Mark as read if currently unread). Changes update immediately; on the next explicit refresh Show read decides membership.
- **Read later:** Simply leave unread. No extra "keep unread" flag exists.

---

## Show read control

- Always present in the top bar of Feed, Favourites, Dismissed, Tag view, and Source view (and mirrored in Feed controls).
- Visual: eye icon; pressed/filled style + optional text/tooltip **Show read**; off state = outline eye with slash or plain eye not pressed. State must be distinguishable without colour.
- Behavior:
  - Toggling on reveals read cards immediately in timestamp order, dimmed with Read marker.
  - Toggling off removes read cards immediately; scroll anchors to nearest remaining card so the view does not jump abruptly to top.
  - Remembered per page across sessions; synced across devices when server-side user preferences are available, otherwise local per user on the device ([Backend seam](../foundations/technical/seams/backend.md)).
  - Defaults: Feed and Tag views and Source view = off (Only unread); Favourites and Dismissed = on (Show read).
- Dismissed cards are never brought back by Show read outside Dismissed page.
- If toggling yields no cards, show the relevant empty state (e.g., Feed off with no unread: "You're all caught up. Nothing new right now." with action "Show read" to flip it on).

### Content controls (summary)

- **Feed controls** (S-19) is opened from the sliders icon in list top bars. It contains:
  - Reading: Show read / Only unread (synchronized with the top-bar toggle).
  - Each feed: global **Newest per feed** selector — All (default), First 1, First 3, First 5, First 10, Custom positive whole number.
  - Your sources: searchable list showing each source's summary (included/excluded, limit) → Source controls (S-20). Tapping a source name/favicon on any card opens **Source view** (S-21).
  - Reset presentation settings (confirmation; resets include/limits only, never read/star/dismissed/tags).
- **First X per feed** caps each source's contribution to Feed only, applied after Dismiss and Show read filtering. Capped items are never marked read/dismissed and remain available in Source view, Tag views, Favourites if starred, and controls. Recalculated on initial Feed load and explicit refresh, never on app open/resume — no immediate backfill while dismissing/reading in the same session. No counts of hidden/omitted items are shown.
- **Include in Feed** excludes a source from Feed only; it stays subscribed and visible in Tag views, Favourites, Source view, and Feed controls.
- **Source view** shows all non-dismissed eligible cards from one source, newest first, no First X cap, Show read default off, with the same card shell/actions; explains an active limit or exclusion in a quiet note with Change/Include.
- **No unread counts or hidden-item counts** appear in any control, helper, summary, or toast. Plain setting values ("First 5") are allowed.
- Full rules, precedence, copy, and acceptance criteria: [Content controls](content-controls.md).

### Onboarding surfaces (summary)

- First-run onboarding is Welcome (S-17) → normal Add feed → First-feed success (S-18). Existing readers with sources skip it; skipped/completed onboarding never repeats automatically.
- Welcome is one calm, visual screen with the value headline and Add your first feed / optional Import feeds / Maybe later. No principle strip.
- First-feed success shows the confirmation and Start reading / Add another feed. No gesture hint or content-limit question.
- A single quiet, dismissible inline gesture hint appears on the first populated list where cards are visible: *"Swipe left to dismiss, right to star — or use the buttons on every card."* It is shown once per account and can be re-found in Help.
- All onboarding copy, behavior, states, and accessibility are specified in [Onboarding](onboarding.md).

---

## Reader behavior

- Opens from a card with a quick, calm transition (slide/fade; reduced-motion: fade/instant).
- Structure:
  - Top bar: Back, source/feed name or title (optional), Star button, More (`⋯`).
  - Content: Title, meta line (source feed · publication time; exact date), all tag chips, optional hero/excerpt, article body (sanitised, readable typography, images responsive max-width), Open original link near top or bottom.
  - More menu: Mark as unread/read, Dismiss, Open original.
- Mark read on open. Back returns to previous list with scroll/toggle preserved; card dims in place.
- If article is dismissed from Reader: Reader closes to previous list; card removed there; Undo snackbar shown; Undo restores card without reopening Reader.
- Tapping a tag chip opens its Tag view; Back returns to Reader (or previous list if opened from list).
- External links in article content open outside app/browser; support safe external opening. No share feature in MVP.
- If content unavailable offline: show title/meta/tags and a calm notice *"This article isn't available offline. Open original when you're back online."* with Retry when online; cached content shows normally with offline banner.

---

## Feedback, loading, empty, and error states

### Global feedback rules

- Optimistic UI: star/dismiss/read/restore show immediately; failures roll back (F-15).
- Snackbars for removals with Undo: *"Dismissed · Undo"*, *"Restored · Undo"*, *"Removed from favourites · Undo"*; visible ~6s. Announce via screen-reader live region. Tap Undo before timeout; snackbar disappears on navigation (except if action still applies? Keep simple: Undo visible only on the screen where action happened; Dismissed page always has Restore).
- Snackbars never stack more than one; a new removal replaces the older snackbar (older undo can no longer be used via snackbar; recovery still possible via Dismissed for dismissal/restore— note for unstar, user can re-star). 
- Inline errors persist near the failed control; toasts explain failures briefly.

### Refresh feedback

- Applies only to explicit refresh on Feed, Tag view, and Source view.
- **While refreshing:** existing content stays; the Refresh control shows a busy state and ignores repeat triggers; a polite live region announces *"Refreshing…"*.
- **New cards at top:** insert calmly without moving the reader away from their place; announce *"New articles"*.
- **New cards while scrolled away:** keep position and show the text-only *"New articles"* pill (no number); tapping it scrolls to top and reveals them; announce *"New articles"*.
- **No new cards:** show a transient quiet status *"Up to date"* for about 2–3 seconds and announce it through the same polite live region. It is not stored as a timestamp or freshness marker.
- **Failure:** with cached cards, show the persistent inline banner *"Couldn't refresh. Showing saved articles."* + **Try again**; without cache, show the normal error state. Announce the outcome.
- **Offline:** keep the offline banner and cached cards; an attempted refresh does not clear content and explains that it couldn't refresh.
- **Action-result feedback vs freshness cue:** status shown only as the result of an explicit refresh is feedback and is allowed. Ambient or persistent freshness information — "last updated" timestamps, "new since your last visit" markers, app-icon dots/badges, automatic freshness text — is a freshness cue and is not allowed.

### Empty states

| Context | Heading | Copy | Actions |
| --- | --- | --- | --- |
| Feed, Show read off, no unread | "You're all caught up" | "Nothing new right now. Take a break, or look back at what you've read." | **Show read** · Add a feed |
| Feed, Show read on, truly empty | "No articles yet" | "When your feeds publish something, it will show up here." | Add a feed |
| Feed, no feeds at all | "Nothing here yet" | "Add your first feed to start building a calm reading list." | **Add a feed** |
| Feed, no sources included | "No sources are included in Feed" | "Turn a source back on in Feed controls to see its articles here." | **Open Feed controls** |
| Feed, waiting for first articles | "Your feed is ready" | "Nothing has arrived yet. New articles will show up here after you refresh." | **Refresh** · View Feed controls |
| Favourites empty | "No favourites yet" | "Swipe right on a card or tap the star to keep something here." | **Go to Feed** |
| Dismissed empty | "Nothing dismissed" | "Swipe left on a card you don't want to see again. You can always find it here." | **Go to Feed** |
| Tag view empty | "#tag" | "No articles with this tag right now." (If Show read off and read tagged exist: add "Some read articles are hidden." + Show read action) | **Show read** if applicable; Back |
| Source view empty | source name | "No articles from this source right now." (If Show read off and read items exist: Show read action) | **Show read** if applicable; Back |
| Tags sheet empty/no results | "No tags found" | Search-empty: "No tags match “query”." No tags yet: "Tags will appear here automatically as articles arrive." | Clear search / close |
| Discovery no feeds | "No feed found" | guidance + bullets | **Edit address** · Try again |

### Loading states

- Lists: 3–5 skeleton cards matching real card dimensions only when no saved view exists; no spinner takeover; a saved view is restored exactly as left.
- Reader: skeleton title/body lines; cached content immediate if available.
- Add feed discovery: inline loading text "Looking for a feed…" with subtle activity indicator; allows Cancel.
- Add feed submit: button becomes loading ("Adding…"), disabled to prevent duplicate; form stays visible.
- Tags sheet: skeleton rows briefly if needed.
- Never show a full-screen spinner blocking navigation.

### Error states

- Keep calm language, no error codes in primary message. Developer details optional expandable.
- **Feed/refresh fails with cache:** slim inline banner *"Couldn't refresh. Showing saved articles."* + Try again.
- **No cache & load fails:** centered state *"Couldn't load your feed."* + "Check your connection and try again." + Try again.
- **Article fails to open content:** Reader shows metadata + *"This article couldn't be loaded."* + Retry + Open original.
- **Action fails:** rollback + brief toast *"Couldn't save that change. Try again."* (specific: dismiss/star).
- **Tags fail/late:** no error to reader; cards show without tags; retry silent.
- **Offline:** banner *"Offline — showing saved articles"*; no blocking modal.

### Offline & pending

- Banner is slim, non-blocking, at top below top bar; clears automatically on reconnect.
- Actions queued offline update UI immediately; a subtle pending marker (small cloud queue icon or reduced opacity on action icon with accessible label "Pending sync") shows. No counts of pending items unless needed? Could show plain "Pending sync" text; avoid numbers.
- On reconnect, queued actions sync in order; failures roll back with notice (F-15). Reconnect does not fetch new articles or refresh any list.
- Opening uncached article offline: metadata + notice; no blank screen.

---

## Add feed interaction details

- Entry: `+` button in top bar; empty-state CTA; long-term Settings/Feeds.
- Full-screen sheet/page on mobile (slide up), modal/page on desktop.
- Focus moves to URL field on open; keyboard "Go/Enter" submits; Escape/close prompts discard if user entered data or changed advanced options.
- Paste helper: field supports native paste; if clipboard access is available and contains a URL, offer a small inline "Paste" suggestion button (never read clipboard without user action).
- Address handling: trim spaces; accept URL with or without scheme; normalize display; reject empty/malformed inline.
- Multiple candidates: single-select list; preserve scroll and selection; back returns to address with text retained.
- Preview details editable name and category picker with inline "+ New category…" row; creating a category selects it; empty category name blocked with inline error.
- "More options" disclosure uses chevron + summary chips/count? No numeric counts; use small text status e.g., "Defaults" vs "Custom settings". Avoid counts if possible.
- Advanced sections are accordions; collapsed by default except do not auto-expand all; field groups with helper text; inline validation on blur/submit; error summary near primary button when invalid.
- Form preservation: values persist through errors and session re-auth; Cancel/back with dirty data asks *"Discard this feed?"* [Keep editing] [Discard].
- Success: clear confirmation; "Add another" resets URL field and keeps chosen category (nice efficiency); "Done" returns to previous page (Feed or list).
- Duplicate: clearly state it; actions Done / Go to Feed; no changes made.

---

## Copy & tone

- Warm, plain, concise. No jargon ("feed", "URL", "tag" are fine; "HTTP authentication", "CSS selector" only inside advanced sections with explanation).
- Avoid guilt language ("unread", "catch up", "behind"). "Unread" is internal/state vocabulary; reader-facing copy prefers "new" or "not read yet" only when necessary. No counts.
- No exclamation marks in system errors; reassurance without cheerfulness.
- Capitalisation: sentence case for headings/buttons; page titles "Feed", "Favourites", "Dismissed"; tag titles shown as `#tag`.

Key microcopy table:

| Context | Copy |
| --- | --- |
| Sign-in redirect | "Signing you in…" |
| SSO cancelled | "Sign-in wasn't completed. Try again when you're ready." |
| SSO unauthorised | "This account isn't set up for Calmfeed yet. Contact your administrator." |
| Session expired | "Your session expired. Sign in again to continue." |
| Session expired action | "Sign in" |
| Dismiss undo | "Dismissed · Undo" |
| Restore undo | "Restored · Undo" |
| Unstar undo | "Removed from favourites · Undo" |
| Dismiss failure | "Couldn't dismiss that. Try again." |
| Star failure | "Couldn't save that. Try again." |
| Offline banner | "Offline — showing saved articles" |
| Refresh loading | "Refreshing…" (polite status, no count) |
| Refresh zero-result | "Up to date" (transient status, no timestamp) |
| Refresh error with cache | "Couldn't refresh. Showing saved articles." |
| Uncached offline reader | "This article isn't available offline. Try again when you're connected." |
| New articles pill | "New articles" (no number) |
| First populated-list gesture hint | "Swipe left to dismiss, right to star — or use the buttons on every card." (dismissible; recallable in Help) |
| Feed empty (unread) | "You're all caught up" / "Nothing new right now. Take a break, or look back at what you've read." |
| Feed no sources included | "No sources are included in Feed" / "Turn a source back on in Feed controls to see its articles here." |
| Feed waiting for first articles | "Your feed is ready" / "Nothing has arrived yet. New articles will show up here after you refresh." |
| Feed controls entry / sheet title | "Feed controls" |
| Newest per feed helper | "Limits how many of the newest articles each source adds to Feed. Older articles stay unread and are always available from the source." |
| Limit updated toast | "Feed limit updated" |
| Source view cap note | "Feed shows the newest 5 from this source. You're seeing everything here." |
| Source view excluded note | "Not included in Feed" |
| Reset presentation settings | "Reset presentation settings" / "Reset Feed controls?" |
| Onboarding copy | See [Onboarding](onboarding.md) and [Content controls](content-controls.md) for full control/onboarding strings |
| Add feed title | "Add a feed" |
| Add feed helper | "Paste a website address and we'll look for its feed, or paste the feed address directly." |
| Discovery loading | "Looking for a feed…" |
| Multiple candidates heading | "We found more than one feed" |
| Candidate subtext | "Choose the one you want to follow." |
| No feed found | "We couldn't find a feed on that page." |
| Already following | "You're already following this feed." |
| Add success | "Feed added" |
| Add advanced disclosure | "More options" |
| Pending sync label | "Pending sync" |

---

## Accessibility requirements

- **Focus:** visible focus ring (≥2 px, high contrast); logical tab order: skip link → top bar → list controls → cards/actions → bottom nav. Sheets/dialogs (including Feed controls and Source controls) trap focus; Escape closes; focus returns to opener. Source name buttons within cards have their own accessible labels ("Open source view: <source>") and do not trigger the Reader.
- **Controls:** Show read, Feed controls, First X per feed selectors, Include in Feed switches, and custom numeric input are keyboard-operable with accessible roles, labels, and error associations; errors are announced; lists have single-choice semantics; no unread or hidden-item counts in accessible names. Reduced motion honored when list membership changes after controls close.
- **Screen readers:** cards expose article title, source, time, read/unread state, starred state, tags as text/buttons; actions have unique labels including article title. Dismiss/restore/star/unstar/undo announce via polite live region. Where platform supports custom accessibility actions on a card, expose Dismiss/Restore and Star/Unstar so swipe is not required.
- **Gestures:** no functionality requires a swipe; overflow menu and visible buttons provide parity. Avoid path-based gestures; swipes are simple straight-line gestures with alternative controls. Refresh has a visible non-gesture control, desktop `r` shortcut, and accessible status announcements; pull-to-refresh is an optional touch shortcut.
- **Touch targets:** minimum 44×44 px with spacing; star button, overflow, chips, bottom nav items.
- **Colour/contrast:** WCAG AA minimum for text and UI in both light and dark themes; read/unread and on/off states use weight/icon/label plus tone; chrome is monochrome with at most sparse functional accents (see [Visual design system](../foundations/visual/design-system.md)).
- **Motion:** respect prefers-reduced-motion; no autoplay/animated GIFs; list animations short and subtle.
- **Text scaling:** layouts tolerate 200% text scaling without clipping critical controls; titles wrap; no fixed-height text containers that truncate actions.
- **Help:** a durable **Help** item in the Account menu (and `?` on desktop) explains gestures, refresh (Refresh control, pull-to-refresh, `r`), and keyboard shortcuts; no keyboard trap.
- **Media:** article images have alt text from source when available; missing images don't break layout.
- **Forms:** labels always visible (not placeholder-only); errors linked with aria-describedby; required vs optional clear; helper text associated.

---

## Responsive & platform behavior

- **Phone portrait (primary):** single column; bottom nav; top bar actions; full-width cards with 16 px side margins; sheets full-height/full-width.
- **Phone landscape / small tablet:** same single column; bottom nav may become side rail if wide enough; max card width keeps lines readable.
- **Desktop/tablet landscape:** centred max-width column; top navigation; hover/focus card buttons; keyboard shortcuts; Add feed opens centred dialog or page. No three-pane clutter.
- **Installable PWA:** home-screen icon, standalone window, theme colour matching app background; offline shell; deep links open correct screen when signed in (or after SSO).
- **RTL:** mirror swipe directions and layout; keep logical action slots (leading = Star, trailing = Dismiss/Restore); icons/text mirror as appropriate.
- **System back:** from Reader/Tag/Add feed returns to previous screen with preserved state; Android back on root Feed exits app.
- **Safe areas:** top/bottom insets; bottom nav and snackbar above gesture bar.
- **No notifications exist. No unread counts appear in browser tab title, app icon, share previews, or accessibility labels.**
