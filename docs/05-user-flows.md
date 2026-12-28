# 05 — User flows

Flows describe screen-to-screen behavior and decision branches. Gesture mechanics, microcopy, and state rules live in [06-ux-interaction-spec.md](06-ux-interaction-spec.md); screen contents are in [07-screen-specs.md](07-screen-specs.md).

Notation: `S-xx` = screen, `F-xx` = flow.

---

## Flow index

| Flow | Name | Screens |
| --- | --- | --- |
| F-01 | App launch & SSO sign-in | S-01 → S-03 (or requested screen) |
| F-02 | Sign out | S-09 → S-01 / signed-out |
| F-03 | Browse Feed & refresh | S-03 |
| F-04 | Show/hide read | S-03, S-04, S-05, S-07, S-21 |
| F-05 | Read article & return | S-03/S-04/S-05/S-07 → S-06 → back |
| F-06 | Mark article unread | S-06, card menu |
| F-07 | Dismiss + Undo | Card list or S-06 |
| F-08 | Star / unstar | Card list or S-06 |
| F-09 | Dismissed page & Restore | S-05 |
| F-10 | Tags: tag view & index | S-08, S-07 |
| F-11 | Add feed — quick path | S-10 → S-11/S-12 → S-14 |
| F-12 | Add feed — advanced path (long-term) | S-12 → S-13 → S-14 |
| F-13 | Session expiry during use | S-02 over current screen → S-01 |
| F-14 | Offline reading & queued actions | Current screen + offline banner |
| F-15 | Action failure & rollback | Current screen |
| F-16 | Future: customise swipe actions | Future settings |
| F-17 | Onboarding: Welcome → first feed → success | S-17, S-10–S-14, S-18 |
| F-18 | Feed controls & First X per feed | S-19 |
| F-19 | Source view & Source controls | S-21, S-20 |
| F-20 | OPML import (optional/later) | S-17, S-03 |

---

## F-01 — App launch & SSO sign-in

```mermaid
flowchart TD
    A[Open app] --> B{Active session?}
    B -- yes --> C[Open Feed / requested screen]
    B -- no --> D[S-01 Signing you in…]
    D --> E[Redirect to organisation SSO]
    E --> F{Result}
    F -- success --> G{Account authorised?}
    G -- yes --> N{First visit, no source feeds,<br/>onboarding not skipped/completed?}
    G -- no --> H[S-01 Access not available<br/>Contact administrator · Try again]
    N -- yes --> O[S-17 Welcome onboarding F-17]
    N -- no --> C
    F -- cancelled/denied --> I[S-01 Sign-in not completed<br/>Try again]
    F -- network error --> J[S-01 Could not reach sign-in<br/>Try again · details]
    C --> K{Feed state}
    K -- no feeds --> L[Empty Feed with Add a feed CTA]
    K -- has feeds --> M[Feed cards or empty state]
```

| Step | Reader sees | Action / system behavior |
| --- | --- | --- |
| 1 | App opens to a calm loading/redirecting page with app name and "Signing you in…" | If a valid session exists, skip steps 2–3 and continue to onboarding check / Feed. |
| 2 | Brief "Signing you in…" | Redirect to identity provider. Preserve originally requested destination (e.g., shared article/tag URL) if present. |
| 3 | Identity provider sign-in / MFA | Managed outside app. No app password field. |
| 4 | Return to app: loading skeleton → onboarding Welcome or Feed | If authorisation fails, show explanation and contact guidance; never show private content. |
| 5 | Onboarding check | First visit with no sources and onboarding not skipped/completed → S-17 Welcome (F-17). Existing readers with sources, or returning after skip/completion, skip onboarding and land on Feed. |

**Edge cases:** sign-in cancelled, MFA timeout, IdP unreachable, account not mapped, disabled account, deep link to a dismissed/favourites/tag page after sign-in. Destination must still resolve or cleanly fall back to Feed with explanation.

---

## F-02 — Sign out

```mermaid
flowchart TD
    A[Account menu in top bar] --> B[Choose Sign out]
    B --> C[S-09 Confirmation:<br/>Clear cached content & sign out]
    C -- cancel --> D[Return to app, unchanged]
    C -- confirm --> E[Clear local content & pending items]
    E --> F[Sign out at identity provider]
    F --> G[Signed-out screen / SSO start]
```

1. Entry: avatar/profile in top bar → Account menu.
2. Confirmation copy: *"Sign out? Cached articles and settings on this device will be removed. You'll need to sign in again to read."* Buttons: Cancel / Sign out.
3. On confirm: locally cached cards/images are removed, pending offline changes are warned about if any ("1 pending change hasn't synced yet. Sign out anyway?") — see open question OQ-13; then sign out of SSO.
4. Postcondition: no previous user content visible without signing in.

---

## F-03 — Browse Feed & refresh

```mermaid
flowchart TD
    A[Open Feed] --> B{Cache available?}
    B -- yes --> C[Show cached cards immediately]
    B -- no --> D[Show skeleton cards]
    C --> E[Quiet refresh]
    D --> E
    E --> F{Result}
    F -- success, data --> G[Show cards newest first<br/>or empty state if none]
    F -- success, empty --> H[Empty state: No new articles / Add feed]
    F -- failure --> I{Any cached cards?}
    I -- yes --> J[Keep cards + inline banner:<br/>Couldn't refresh · Try again]
    I -- no --> K[Error state with Try again]
    L[Pull-to-refresh / top-bar refresh] --> E
```

**Card list behavior:**
- Newest first, no grouping by source, no ranking.
- Infinite scroll loads more in pages; no "load more" button unless loading fails (then a retry row).
- While scrolled down, arriving new articles do not insert above the viewport. A text-only pill at the top appears: **"New articles"** (no number). Tapping it scrolls to top and reveals them.
- Pull-to-refresh at top inserts new cards immediately.
- End of list ends quietly with no "you're all caught up" count; optional subtle end marker.

**States/messages:**

| State | Copy / behavior |
| --- | --- |
| Initial loading | Skeleton cards (3–5), no spinner. |
| Empty (no unread, Show read off) | "You're all caught up. Nothing new right now." Actions: Show read · Add feed |
| Empty (no feeds at all) | "Nothing here yet. Add a feed to start building your reading list." Action: Add feed |
| Refresh error with cache | Inline banner at top: "Couldn't refresh. Showing saved articles." Action: Try again |
| Load-more error | Row at bottom: "Couldn't load more." Action: Try again |
| Offline | Persistent slim banner: "Offline — showing saved articles" |

---

## F-04 — Show/hide read

```mermaid
flowchart TD
    A[Top bar Show read toggle] --> B{Current state}
    B -- off/hide read --> C[Turn on]
    C --> D[Read cards appear in place, dimmed,<br/>with Read indicator]
    B -- on/show read --> E[Turn off]
    E --> F[Read cards removed immediately;<br/>anchor scroll to nearest unread card]
    D --> G[Preference remembered for this page]
    F --> G
```

| Step | Behavior |
| --- | --- |
| 1 | Toggle is in the top bar of Feed, Favourites, Dismissed, and Tag views. It shows an eye icon + "Show read" label on wide screens; icon with accessible label on narrow screens. |
| 2 | The control clearly shows on/off state visually (not just colour): e.g. filled/pressed for on, outline for off, with text/tooltip "Show read". |
| 3 | Toggling updates the list instantly using loaded/cached data where possible; no full-page reload, no unread count. |
| 4 | Defaults: Feed, Tag views, and Source view = off (hide read); Favourites and Dismissed = on (show all). Each page remembers its last toggle state. |
| 5 | Dismissed cards never appear because of this toggle; only the Dismissed page shows them. |

**Edge cases:** toggling on when no read cards exist (no change, maybe empty state unchanged); toggling off scroll anchor; toggling while a card was just marked read (card may stay visible while its reader is open; see F-05).

---

## F-05 — Read article & return

```mermaid
flowchart TD
    A[Tap a card] --> B[Open Reader S-06]
    B --> C[Article marked read; read style saved]
    C --> D[Reader loads content/tags/meta]
    D --> E{Content available?}
    E -- yes --> F[Show article]
    E -- cached only --> G[Show cached + offline note]
    E -- no content --> H[Show metadata + unavailable explanation<br/>Retry / Open original]
    F --> I[Reader taps Back or gestures back]
    G --> I
    H --> I
    I --> J[Return to previous list at same scroll position]
    J --> K[Card remains in place, now dimmed/Read<br/>even if Show read is off]
    K --> L[Next refresh/navigation:<br/>read card hidden if Show read off]
```

| Step | Behavior |
| --- | --- |
| 1 | Tap/click card or press Enter/o on focused card. |
| 2 | Reader opens immediately; content shows title, source feed, published time, all tags, body, Open original. |
| 3 | Article is marked read as soon as the Reader opens. If saving fails, read state reverts and no incorrect state is left (see F-15). |
| 4 | Back (button, swipe-back where the platform supports it, Escape on desktop) returns to the same list page, Show read state, and scroll position. |
| 5 | The card remains in place dimmed with a Read marker until the next natural reload; it must not disappear under the returning reader's eyes. |
| 6 | Opening from a Tag view, Favourites, or Dismissed returns to that page. |

**Reader actions:** Star/Unstar; More → Mark as unread, Dismiss, Open original. Tapping a tag chip opens its Tag view (S-07); Back from there returns to the Reader or list as appropriate (decide: reader remains underneath; Back from Tag view returns to reader).

---

## F-06 — Mark article unread

1. Trigger: Reader More menu → **Mark as unread**; or read card's overflow menu → **Mark as unread**.
2. Immediate feedback: card/reader state flips to unread; Read marker disappears; full-contrast styling returns.
3. Result: on next load, card is included in Feed even when Show read is off; in Favourites/Dismissed it remains in place (Show read on); in a Tag view it appears if Show read was hiding it.
4. Undo: not strictly required because toggling read/unread is visible and reversible via the same menu; if a failure occurs, revert style and show a brief message.

---

## F-07 — Dismiss + Undo

```mermaid
flowchart TD
    A[Card at rest] --> B{Trigger}
    B -- swipe left --> C[Card follows finger<br/>Dismiss underlay revealed]
    C --> D{Release past threshold?}
    D -- no --> E[Snap back; no change]
    D -- yes --> F[Commit dismissal]
    B -- overflow menu / Reader menu --> F
    F --> G[Dismissed state applied optimistically;<br/>read/star unchanged]
    G --> H[Card animates out of list<br/>or Reader closes to previous list]
    H --> I[Snackbar: Dismissed · Undo for ~6s]
    I --> J{Reader action}
    J -- Undo --> K[Restore previous position & state;<br/>dismissed reverted]
    J -- timeout/navigate --> L[Durable save confirmed]
    L --> M{Save result}
    M -- success --> N[Absent from Feed, Favourites, Tags;<br/>present on Dismissed]
    M -- offline --> O[Pending state; sync later]
    M -- failure --> P[Rollback card/state + error message<br/>Try again or dismiss?]
    P --> Q[Card returns with state restored]
```

**Dismiss source specifics:**

| Source | Behavior after commit |
| --- | --- |
| Feed / Tag view swipe left | Card collapses out; list below shifts up smoothly; Undo restores at original spot. |
| Favourites swipe left | Card leaves Favourites; Undo brings it back. |
| Card overflow menu → Dismiss | Same as swipe; no gesture needed. |
| Reader More → Dismiss | Reader closes to previous list, card removed there; Undo restores card without reopening reader. |
| Dismissed page swipe left | Contextual **Restore** instead of Dismiss (F-09). |

**Undo rules:** Undo available ~6s in snackbar. If the user navigated away within that window, Undo is no longer shown unless the restore action can still apply cleanly; Dismissed page always provides Restore. If Undo is pressed while offline, it reverts locally and cancels pending dismissal.

**Failure:** If dismissal cannot be saved while online, restore the card with a brief error toast: *"Couldn't dismiss that. Try again."* The card remains unread/unstarred as before. If offline, show as pending/saved locally and sync when possible; if it later fails, restore with explanation (F-15).

---

## F-08 — Star / unstar

```mermaid
flowchart TD
    A[Card or Reader] --> B{Trigger}
    B -- swipe right --> C{Currently starred?}
    B -- star button / menu --> C
    C -- no --> D[Star immediately; icon fills; optimistic save]
    C -- yes --> E[Unstar immediately; icon empties; optimistic save]
    D --> F{Context}
    E --> F
    F -- Feed/Tag/Dismissed --> G[Card stays in place; state visible]
    F -- Favourites unstar --> H[Card collapses out with Undo snackbar]
    F -- Reader --> I[Icon updates in header]
    G --> J{Save result}
    H --> J
    I --> J
    J -- success --> K[State persists/syncs]
    J -- offline --> L[Pending; syncs later]
    J -- failure --> M[Rollback icon/state + brief error]
```

- On Feed/Tag views, starring does not change list membership.
- On Favourites, unstarring removes the card with a ~6s Undo snackbar.
- On Dismissed, starring/unstarring changes the star icon only; card stays on Dismissed. If restored, it appears in Favourites if starred.
- Dismissing hides a starred card from Favourites too (DIS-03/FAV-04); star remains preserved.

---

## F-09 — Dismissed page & Restore

```mermaid
flowchart TD
    A[Open Dismissed page] --> B{Dismissed cards exist?}
    B -- no --> C[Empty state: Nothing dismissed yet<br/>Explain swipe left]
    B -- yes --> D[Show dismissed cards, newest dismissed first<br/>Show read defaults on]
    D --> E{Reader action}
    E -- Restore button/menu --> F[Restore optimistically]
    E -- swipe left contextual --> F
    F --> G[Card leaves Dismissed with Undo snackbar]
    G --> H[Card returns to Feed if unread or Show read on;<br/>Favourites if starred; states preserved]
    E -- Star/Unstar --> I[Update icon, stay on Dismissed]
    D --> J[Open card -> Reader; back returns to Dismissed]
```

- Dismissed cards can be starred/unstarred and opened in Reader (opening still marks read, which affects Show read on Dismissed).
- Restore returns previous read/star states unchanged.
- Undo after restore re-dismisses immediately.
- Dismissed page shares the same top bar controls as Feed (Show read, Tags, Add feed? Add feed can remain available) and bottom navigation.

---

## F-10 — Tags: tag chip, Tag view, Tags index

```mermaid
flowchart TD
    A[Card/Reader tag chip] --> B[Open Tag view S-07]
    C[Top bar tag icon] --> D[Open Tags sheet S-08]
    D --> E{Search or select tag}
    E -- select --> B
    D -- no match --> F[No tags match message]
    B --> G[Tag view: non-dismissed cards with tag,<br/>all feeds, same controls/Show read default off]
    G --> H[Card actions identical to Feed]
    G --> I[Back returns to previous screen]
    A -. tags arrive later .-> A2[Chips appear on card without moving it]
```

- Tag chips show up to two per card (no numeric overflow). Reader shows all tags.
- Tags index: alphabetical list, search field "Find a tag", no counts, dismissible sheet; keyboard focusable.
- Tag view title `#tagname`; empty state: "No articles with this tag right now." (if all dismissed or hidden by Show read, offer Show read).
- Dismissed articles never appear in Tag views; dismiss from Tag view removes card there and everywhere else.

---

## F-11 — Add feed: quick path (MVP)

```mermaid
flowchart TD
    A[Tap + / Add feed CTA] --> B[S-10 Enter website or feed address]
    B --> C{URL valid?}
    C -- no --> D[Inline validation message; stay on S-10]
    C -- yes --> E[Loading: Looking for a feed…]
    E --> F{Result}
    F -- one feed --> G[S-12 Preview & details]
    F -- multiple feeds --> H[S-11 Choose a feed]
    H --> G
    F -- none --> I[No feed found guidance<br/>Edit address · Try another]
    F -- already subscribed --> J[Already following this feed<br/>Done / Open Feed]
    F -- network/blocked --> K[Couldn't reach this site<br/>Try again · Edit address]
    G --> L{User actions}
    L -- More options --> M[Advanced path F-12]
    L -- Add feed --> N[Loading: Adding…]
    N --> O{Result}
    O -- success --> P[S-14 Feed added<br/>Done · Add another]
    O -- failure --> Q[Inline error; keep form values<br/>Try again]
    O -- duplicate --> J
    P -- Add another --> B
    P -- Done --> R[Feed page]
```

### Step details

**S-10 Enter address**
- Title: "Add a feed". Field: "Website or feed address" placeholder `example.com/feed`.
- Helper: "Paste a website address and we'll look for its feed, or paste the feed address directly."
- Actions: Cancel; Continue (disabled with empty; submits on Enter).
- No scheme required: `example.com` is accepted. Malformed input → inline "That doesn't look like a web address." and keep text.

**Discovery loading**
- Screen/overlay shows "Looking for a feed…" with a calm progress hint; Cancel returns to S-10 with typed address preserved.

**S-11 Choose a feed (multiple)**
- Heading: "We found more than one feed". Subtext: "Choose the one you want to follow."
- List rows: feed title, site domain, one-line description or latest item sample; tap selects → Preview. Back returns to S-10 with address retained.

**S-12 Preview & details**
- Preview card: feed title, website, feed address, description (if provided), and a "Recent articles" mini-list (1–3 titles) to build confidence.
- Editable name field (prefilled with detected title). Category picker (defaults Uncategorised; includes "+ New category…" inline; creation adds it and keeps it selected).
- "More options" disclosure (collapsed by default) → S-13/F-12.
- Primary: Add feed. Secondary/back: Back (returns to S-10 with address if no edits, or confirms discard if edited? See below).
- Notice: submitting does not navigate away until result; loading state "Adding…" disables Add button and prevents double-submit.

**Already subscribed state**
- "You're already following this feed." Shows feed name if known; actions Done / View in Feed; does not create duplicate. Back returns to edit address.

**None found / blocked**
- "We couldn't find a feed on that page." Helpful bullets: try the direct feed address; some sites hide their feed; if credentials are needed, More options (long-term) or contact admin. Actions: Edit address / Try again.
- Network failure: "We couldn't reach that site." + Try again / Edit address; keep input.

**S-14 Success**
- "Feed added" with feed title and category; actions: Done (returns to previous page/Feed) and Add another (returns to S-10 fresh, remembers category for convenience).
- No modal blocking; no unread count added.

---

## F-12 — Add feed: advanced path (long-term full parity)

Reached from S-12 "More options" → S-13. The user may jump into any section; unchanged options remain at defaults. The same form pattern is reused for editing an existing feed.

```mermaid
flowchart TD
    A[S-12 Preview] --> B[Expand More options -> S-13]
    B --> C[Sections: Details / Access & fetching /<br/>Refresh & archiving / Content & cleanup / Rules & tags]
    C --> D{Edit any section}
    D --> E[Inline validation & helper text]
    E --> F{Test/Preview available?}
    F -- Test access / Preview content --> G[Show result inline:<br/>success sample or error]
    F -- no test --> H[Continue editing]
    G --> H
    H --> I[Reset section/defaults optional]
    I --> J[Add feed]
    J --> K{Valid?}
    K -- no --> L[Field messages + summary near Add; keep all values]
    K -- yes --> M[Loading -> Success S-14<br/>or error preserved for retry]
```

### Sections and fields (vision for full parity; implementation not yet discussed)

1. **Feed details**
   - Feed name (prefilled, editable)
   - Website address and feed address (show; editable in advanced)
   - Category (choose or create inline)
   - Visibility: show in main Feed / category only / hidden (plain-language labels)
   - Importance / priority if applicable (plain-language: "Treat as important")
2. **Access & fetching**
   - HTTP username + password (with show/hide toggle; helper: "Some private feeds require a sign-in")
   - Test access action ("Check access")
   - Timeout; SSL certificate verification (with warning if disabled)
   - User agent; cookies; custom headers or request data where supported
   - Feed type / format when auto-detection is ambiguous: standard feed, HTML page scraping, plain text, etc.
3. **Refresh & archiving**
   - Mute/active for automatic refreshing
   - Refresh interval override
   - Archive/purge policy: use default (from category/global) or custom retention; clear explanation of what is deleted
4. **Content & cleanup**
   - Retrieve full article content when feed only provides a summary (on/off)
   - Article content CSS selector (with helper + "Preview extraction" action using a current/recent article)
   - Elements to remove selector (optional)
   - How retrieved content combines with feed content (replace / before / after)
   - Conditions for retrieval (which articles to fetch fully)
   - Fetch-specific cookies/user agent if different
5. **Rules & tags**
   - Simple filters for incoming articles: condition (keyword/title/author/tag/expression builder helper) → action (mark read, star, apply tag, auto-dismiss/hide from Feed? — future; not all actions may exist in first advanced release)
   - Preview matches from existing articles + optional apply-to-existing (confirmation required)
   - Auto-tag preferences if exposed by tagging capability (e.g., allow automatic tagging for this feed)
   - Note: fuller faceted rule builder is a separate future feature; this section provides full parity basics here.

**Validation & behavior rules**
- Errors appear next to the field and in a compact summary near Add feed for long forms; focus moves to first error.
- "Add feed" never partially subscribes on invalid input. If network fails mid-add, show retry with all values preserved.
- "Reset to defaults" resets changed fields in that section only, with undo or confirmation for large sections.
- Collapsed sections show a one-line summary when values differ from defaults (e.g., "Credentials added", "Content customised") so power users see what is set without opening every section.
- **Editing a feed:** same layout pre-populated; Save changes → success toast; destructive unsubscribe lives elsewhere with explicit confirmation.

---

## F-13 — Session expiry during use

```mermaid
flowchart TD
    A[User performs action or opens page] --> B{Session valid?}
    B -- yes --> C[Continue]
    B -- no --> D[Preserve current screen/input/scroll]
    D --> E[Show session expired dialog S-02:<br/>Sign in again to continue]
    E --> F{Reader choice}
    F -- Sign in --> G[Redirect to SSO S-01]
    G --> H{Success?}
    H -- yes --> I[Return to preserved context;<br/>retry failed action or confirm clearly]
    H -- cancel/error --> J[Return to dialog; cached screen stays visible;<br/>actions keep prompting]
    F -- Not now --> K[Close dialog; stay on screen read-only for synced actions]
```

- Cached content remains visible while the dialog is dismissed; any new sync action re-opens the prompt.
- Add-feed form input is preserved and restored after re-authentication (ADD-09).

---

## F-14 — Offline reading & queued actions

```mermaid
flowchart TD
    A[Device goes offline] --> B[Show slim banner:<br/>Offline — showing saved articles]
    B --> C[User reads cached cards / opens cached article]
    B --> D[User swipes/acts on cards]
    D --> E[Update UI optimistically<br/>Show subtle pending state]
    E --> F{Undo tapped?}
    F -- yes --> G[Undo locally; no pending action]
    F -- no --> H[Keep action queued]
    C --> I[Online returns]
    H --> I
    I --> J[Banner clears; sync queued actions]
    J --> K{Results}
    K -- all success --> L[Settle quietly]
    K -- some fail --> M[Rollback affected items + explain<br/>Try again / dismiss message]
```

- Cached content shows; uncached article opens metadata with "This article isn't available offline. Try again when connected." + Open original (when online).
- Pending indication is subtle (e.g., small cloud/pending glyph or dimmed status) and never a blocking spinner.
- Sign-out with pending changes is covered by F-02 and OQ-13.

---

## F-15 — Action failure & rollback

Applies to read, star, dismiss, restore, and add-feed requests.

1. Optimistic visual change happens immediately.
2. If saving fails while online:
   - Card/list state reverts to the last confirmed state (possibly with a brief, gentle animation).
   - A short message explains what happened: *"Couldn't dismiss that. Try again."* / *"Couldn't save your star. Try again."*
   - Retry is available via snackbar action where possible or by repeating the action; form fields are never cleared.
   - If the user attempts Undo after a failure, no-op.
3. If offline: do not roll back; mark pending and follow F-14.
4. Prevent double-submitting actions (e.g., rapid repeated dismiss/star) so repeated taps do not conflict or duplicate.
5. Ordering: if a later action on the same card contradicts an earlier pending action, the latest user intent wins and earlier pending action is replaced.

---

## F-16 — Future: customise swipe actions

1. Entry: future Settings → Swipe actions (not in MVP).
2. Two slots shown: left and right, with a visual card preview and current action names.
3. Tapping a slot opens a list of available actions; unavailable/context rules explained (Dismissed page left = Restore by default).
4. Selecting updates the preview and saves immediately; Reset restores Dismiss/Star defaults.
5. Cards use the mapping everywhere; non-gesture buttons remain available regardless.

---

## F-17 — Onboarding: Welcome → first feed → success

```mermaid
flowchart TD
    A[SSO success S-01] --> B{Has source feeds?}
    B -- yes --> C[Feed S-03 — no onboarding]
    B -- no --> D{Onboarding skipped or completed?}
    D -- yes --> E[Empty Feed S-03]
    D -- no --> F[S-17 Welcome]
    F -- Add your first feed --> G[Add feed S-10 → S-11/S-12]
    F -- Import feeds if in scope --> H[F-20 OPML import]
    F -- Maybe later --> I[Mark onboarding skipped; Empty Feed S-03]
    G -- feed added first time --> J[S-18 First-feed success]
    G -- error/none/duplicate --> G
    J -- optional choice Everything / First 5 / First 10 --> J
    J -- Start reading --> K[Feed S-03]
    J -- Add another feed --> G
    H -- imported with feeds --> C
    H -- cancel/error --> F
```

| Step | Screen / reader action | Behavior & feedback |
| --- | --- | --- |
| 1 | App checks onboarding state after SSO | If sources exist or onboarding already completed/skipped, go straight to Feed/empty Feed. No Welcome shown. |
| 2 | **S-17 Welcome** | One calm screen: headline "A quieter way to read", support line, three-point strip (No unread counts / Swipe left to dismiss / Swipe right to star). Primary **Add your first feed**; optional **Import feeds** secondary; **Maybe later** exit. No forms, themes, notifications, or carousel. |
| 3 | Reader taps **Add your first feed** | Opens normal Add feed at S-10 (F-11) within onboarding. Back/Close returns to Welcome; if URL entered, discard confirmation. Errors stay inline; Maybe later still available. |
| 4 | First feed added | Continue to **S-18 First-feed success** (instead of the standard Add feed success screen). |
| 5 | **S-18 First-feed success** | Confirmation: mark, "Your first feed is in.", feed title, "Articles will appear in your Feed as they arrive." (or "It's already got something for you." if items exist). One-time gesture hint rows (swipe left dismiss / swipe right star / tap read) + note "You can always use the buttons on each card instead." Optional content choice: **"How much from each feed?"** with Everything (preselected), First 5 per feed, First 10 per feed; helper explains older articles stay unread and available from source; note changable in Feed controls. |
| 6 | Reader chooses a limit option | Selecting updates the default/global First X per feed setting (CUR-02); Everything = All. No confirmation needed; helper text remains. |
| 7 | Reader taps **Start reading** | Onboarding marked completed; open Feed. If the first feed has no articles yet, show "Your feed is ready" empty state with Refresh / View Feed controls. |
| 8 | Reader taps **Add another feed** | Opens Add feed again (pre-filled none); on success return to S-18 with the newly added feed confirmed; category remembered per F-11. |
| 9 | Reader taps **Maybe later** on Welcome | Onboarding marked skipped; land on empty Feed with Add a feed CTA (and maybe Import feeds if in scope). No repeat Welcome later. |
| 10 | Reader adds first feed later after skipping | Normal Add feed success confirmation only (no full S-18); if gesture hint never seen, an optional quiet inline hint may appear (OQ-22). |

**Edge cases:** session expires during onboarding → preserve S-17/S-18/S-10 step and input, show S-02, resume after SSO. Offline on Welcome/Add feed → normal inline offline/error states; Maybe later works; S-18 works offline with cached/empty Feed. No counts in any copy. Back from Welcome after skip? N/A; Welcome has no back.

---

## F-18 — Feed controls & First X per feed

```mermaid
flowchart TD
    A[Sliders icon in list top bar] --> B[S-19 Feed controls sheet]
    B --> C{Section / action}
    C -- Reading toggle --> D[Only unread / Show read toggled;<br/>synchronized with top-bar toggle]
    C -- Newest per feed row --> E[Single-choice list:<br/>All / First 1 / First 3 / First 5 / First 10 / Custom…]
    E --> F{Selected}
    F -- preset --> G[Apply global default;<br/>sheet reflects new value]
    F -- Custom --> H[Numeric input; validate positive whole number]
    H -- invalid --> I[Inline error: Enter a whole number of 1 or more.<br/>Value not saved]
    H -- valid --> G
    C -- Your sources row --> J[Open Source view F-19 or Source controls S-20]
    C -- Reset presentation settings --> K[Confirmation dialog]
    K -- Cancel --> B
    K -- Reset --> L[Include in Feed on; limits/overrides back to All/default;<br/>read/star/dismiss/tags unchanged]
    G --> M[Close sheet: Feed updates calmly;<br/>toast Feed limit updated; no counts]
```

### Step details

| Step | Reader sees / does | Behavior |
| --- | --- | --- |
| 1 | Taps sliders icon in top bar of Feed, Favourites, Dismissed, or Tag view | Opens **S-19 Feed controls** bottom sheet (desktop: dialog). Focus moves into sheet; title "Feed controls". |
| 2 | **Reading** section | **Only unread / Show read** row mirrors the top-bar Show read toggle; toggling either updates both. Helper: "Off shows only unread articles in Feed, Tag views, and Source views." |
| 3 | **Each feed** section | **Newest per feed** row shows current global value (e.g., "All" or "First 5") + chevron. Tapping opens single-choice list with descriptions. Helper explains limits and that older articles stay unread and available from the source. |
| 4 | Chooses **First 5** | List closes; row shows "First 5"; setting applies globally at next list update. No count shown. |
| 5 | Chooses **Custom…** | Numeric input appears/opens (inputmode numeric) with label "Articles per source", validation: whole number 1 or more. Empty/zero/decimal shows inline error; saved only when valid. "Update" applies. |
| 6 | **Your sources** | Search field "Find a source" (when many) and list rows showing source name + summary (e.g., "First 5 · Included" or "Not in Feed"). No counts. Tapping a row opens Source controls (S-20) / Source view (F-19). Empty if no sources: "No sources yet. Add a feed to get started." |
| 7 | **Reset presentation settings** | Confirmation: "Reset Feed controls? Sources will be included again, and per-source and newest-per-feed limits return to All. Dismissed articles, stars, and read progress won't change." Cancel/Reset. |
| 8 | Closes sheet | Changes apply to Feed; brief toast "Feed limit updated" when a limit changed; focus returns to sliders icon; scroll anchored; no counts. If saving fails, setting reverts with explanation. |

**Behavior notes:** changes are per-reader and persist across sessions; they sync across devices when server-side user preferences are available (otherwise local per user on the device — see 12-backend-seam.md). Dismissing or reading cards does not backfill capped cards during the session — recalculation happens on next Feed load/refresh (CUR-05). Feed-only limit does not change Favourites, Dismissed, Tag views, or Source views. Empty Feed state when no sources included: *"No sources are included in Feed"* + **Open Feed controls**.

---

## F-19 — Source view & Source controls

```mermaid
flowchart TD
    A{Entry} --> B[Tap source name/favicon on a card]
    A --> C[Feed controls → Your sources → source]
    B --> D[S-21 Source view]
    C --> D
    D --> E[Show non-dismissed cards from source,<br/>newest first, no First X cap, Show read default off]
    E --> F[Same card actions: read/star/dismiss/overflow/tags]
    D --> G[Sliders icon → S-20 Source controls]
    G --> H[Toggle Include in Feed]
    G --> I[Newest per feed: Use default / All / First 1/3/5/10 / Custom]
    G --> J[Open source view]
    G --> K[Close: changes apply; notes update in Source view/Feed]
    D --> L[Inline note if limit active or source excluded]
    L --> M[Change / Include action]
    M --> G
```

| Step | Reader sees / does | Behavior |
| --- | --- | --- |
| 1 | Taps source name/favicon on a card (not the rest of the card) | Opens **S-21 Source view** for that source; Back returns to origin. Long-press/menu on card can offer "Open source view" as an accessible alternative. |
| 2 | Source view content | Non-dismissed cards from that source, newest-first, same card layout/actions/Show read toggle; Show read defaults off; no First X cap. Reading/dismissing here updates other lists normally; dismissing removes from all active lists. |
| 3 | If source has a Feed limit | Quiet inline note at top: *"Feed shows the newest 5 from this source. You're seeing everything here."* with **Change** action → Source controls. |
| 4 | If source is excluded from Feed | Quiet inline note: *"Not included in Feed"* with **Include** action → sets Include in Feed on (from Source controls). |
| 5 | Taps sliders icon | Opens **S-20 Source controls** bottom sheet/dialog: source name; Use/Include controls; Open source view. |
| 6 | Toggles **Include in Feed** off | Saved immediately; source removed from Feed at next Feed refresh/close; helper explains it stays available in Tag views, Favourites, Source view. |
| 7 | Chooses **Newest per feed** | Options: `Use default (<global value>)`, `All`, `First 1`, `First 3`, `First 5`, `First 10`, `Custom…`; validation as F-18. Override applies to Feed only for this source; persisted. |
| 8 | Closes controls/back | Feeds/source view reflect changes; no counts; toast optional "Source settings updated". |
| 9 | Source view empty state | If no visible cards: "No articles from this source right now." with Show read action if hiding read and read items exist; no counts. |

**Accessibility:** source name within card is a button with accessible label "Open source view: Field Notes"; nested action targets are at least 44px; sheets trap/return focus; notes are text, not colour-only; no counts.

---

## F-20 — OPML import (optional / later)

```mermaid
flowchart TD
    A[Welcome S-17 or Empty Feed] --> B[Tap Import feeds]
    B --> C[File picker for .opml/.xml]
    C -- cancel --> A
    C -- file chosen --> D[Processing: Importing your feeds…]
    D --> E{Result}
    E -- success --> F[Confirmation: Your feeds were imported<br/>Start reading]
    E -- some failed --> G[Partial result: list problem sources in plain language<br/>Continue · Retry]
    E -- none found/invalid --> H[We couldn't find any feeds in that file.<br/>Try another file · Add a feed manually]
    E -- network/session error --> I[Explain; Retry; input preserved<br/>Session expired → S-02 then resume]
    F --> J[Feed S-03]
    G -- Continue --> J
    G -- Retry --> D
    H -- Try another file --> C
    H -- Add a feed manually --> K[S-10 Add feed]
```

- **Scope:** Optional; included only if OQ-23 confirms it for first release. If not included, **Import feeds** is omitted from Welcome and empty Feed.
- **Presentation:** Same calm style as onboarding: one heading, plain explanation, file picker; no counts in confirmation/errors (avoid "N feeds imported"; use "Your feeds were imported" and a list/link if helpful).
- **Errors:** Invalid file/no feeds found/partial failures are explained in plain language; successful feeds stay imported; retry or manual add offered; no dead end.
- **Accessibility:** file picker button labelled; processing status announced politely; errors focusable and linked to Try again; reduced motion.
- **Onboarding interplay:** Importing feeds counts as having sources → skip first-feed success (S-18); land in Feed. If imported feeds are empty of articles, normal waiting state handles it.
