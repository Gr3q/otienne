# Content controls

> **Direction:** User choice over shown content is paramount. The reader decides what appears. Nothing is hidden silently, nothing is deleted except a deliberate dismissal, and every state change is recoverable or reversible.

This document defines the app's content controls and their precedence. It focuses purely on user experience. Stateful settings and article states are per-user and durable; preferences sync across devices when server-side user preferences are available, otherwise they are stored locally per user on the device (see [Backend seam](../foundations/technical/seams/backend.md)).

---

## Control model & precedence

Five layers determine what appears in each list:

1. **Dismissed** — a permanent hiding state for every active list.
2. **Include in Feed** — per-source toggle for the main Feed only.
3. **Show read / Only unread** — read-visibility filter per list page.
4. **Newest per feed limit ("First X per feed")** — caps each source's contribution to the main Feed.
5. **Starred / Tags / Source views** — library and focused lists independent of Feed composition.

### Precedence rules

| Layer | Affects Feed | Affects Favourites | Affects Dismissed page | Affects Tag view | Affects Source view | Mutates article state? |
| --- | --- | --- | --- | --- | --- | --- |
| Dismissed | excluded | excluded | **shown** | excluded | excluded | yes (dismiss/restore) |
| Include in Feed = off | excluded | unchanged | unchanged | unchanged | unchanged (source view still works) | no |
| Show read = off (Only unread) | read hidden | read hidden per page default | read hidden per page default | read hidden | read hidden | no |
| Newest per feed limit | applies | does not apply | does not apply | does not apply | does not apply | **no** |
| Starred | no effect on Feed | membership | star shown | no effect | no effect | yes (star toggle) |
| Auto-tags | no direct effect | no direct effect | no direct effect | defines membership | no direct effect | no |

**Global rule:** Dismissed always wins. An article that is dismissed is excluded from Feed, Favourites, Tag views, and Source views regardless of any other setting, and is shown only on the Dismissed page.

**No count rule:** None of these controls shows unread counts. Do not write "12 articles hidden" or "24 unread". Describe the setting itself ("First 5 per feed") and where omitted articles can be found ("Older articles stay unread and are available in the source view"). Plain setting values such as "5" in "First 5 per feed" are not unread counts.

---

## Control catalog

| Control | Scope | Options & default | Applies to | First release |
| --- | --- | --- | --- | --- |
| **Dismiss / Restore** | Per article | Dismiss / Restore | All active lists vs Dismissed page | P0 |
| **Star / Unstar** | Per article | Starred / not | Favourites membership; icon everywhere | P0 |
| **Show read** (Only unread when off) | Per list page | On / off. Defaults: Feed off, Tag views off, Favourites on, Dismissed on, Source view off | Matching list pages (see [Precedence rules](#precedence-rules)) | P0 |
| **First X per feed** | Global default + per-source override | **All (no limit)** default; presets First 1, First 3, First 5, First 10, Custom positive whole number; per-source: Use default / All / number | Main Feed only (see [First X per feed](#first-x-per-feed)) | P0 design |
| **Include in Feed** | Per source | On by default; off excludes source from Feed only | Main Feed only | P0 design |
| **Tags filter** | Per tag | Tap tag chip or choose from Tags sheet | Tag view | P0 |
| **Feed controls** | Central sheet | Reading, Each feed, Your sources, Reset presentation settings | All controls | P0 design |
| **Source controls** | Per source | Include in Feed; First X override; Open source view | Per source | P0 design |
| **Source view** | Per source | Filters to that source; all non-dismissed items; no cap | Access capped/excluded source items | P0 design |
| **Mute updates** | Per source | On / off (stop the source from updating; manual refresh still possible) | P1 (feed settings/Source controls) | P1 |
| **Rule-based content controls** | Per source / cross-source | Rule builder, preview, transparency, suggested rules | Future tier | P2 |
| **Subscription levels / batching** | Per source | Show everything / latest N / digest / important only / quiet / bookmark-only | Future tier | P2 |

---

## Detailed behavior

### Show read / Only unread

- **What it is:** The same single filter presented in the top bar. "Only unread" is another way of saying "Show read is off". The visual control remains the **Show read** toggle defined in earlier documents; see OQ-25 for a label discussion.
- **Defaults (proposed):**
  - Feed: off (only unread).
  - Tag views: off.
  - Favourites: on (show all, including read).
  - Dismissed page: on (show all).
  - Source view: off (only unread; read items visible by toggling Show read).
- **Behavior:** Toggling updates the current list immediately without a full reload. Scroll anchors to the nearest remaining card when hiding read cards. Read state is never modified by the toggle. Dismissed cards are never shown because of this toggle.
- **Persistence:** Remembered per page per reader across sessions; synced across devices when server-side preferences are available, otherwise local per user on the device (see [Backend seam](../foundations/technical/seams/backend.md)).
- **Empty states:** When hiding read leaves nothing, show the calm "Nothing new right now" state with a Show read action (or "No articles with this tag right now" in Tag view).

### First X per feed

**Purpose:** Give the reader control over how much any single source can contribute to the Feed. A high-volume source no longer dominates; quiet sources keep their place. This is the "last N per feed" idea from the article made explicit and adjustable.

**Definition:**
- At most **X** eligible non-dismissed articles from each source are included in the main Feed.
- Eligibility is evaluated **after** dismissal and Show read filtering:
  - Show read off → eligible articles are the newest X unread, non-dismissed articles from that source.
  - Show read on → eligible articles are the newest X non-dismissed articles (read and unread), as displayed per Show read.
- The Feed then merges eligible cards from all included sources in newest-first order.
- **X applies separately to each source**, not globally. Example: Feed has Source A (publishes often) with limit First 5, Source B with default All, Source C with First 3. Feed shows 5 newest from A, all eligible from B, 3 newest from C, merged by date.
- **No state changes:** Articles beyond the limit are *not* marked read, dismissed, or altered in any way. They remain unread and available:
  - from the source's Source view (all eligible items, no cap),
  - in Tag views (no cap applied),
  - in Favourites if starred,
  - from Feed controls/Source controls.
- **No counts:** Never display how many articles are omitted. The Source view can explain the rule in plain language: *"Feed shows the newest 5 from this source."* with a Change action.
- **When it recomputes:** The limit is applied on initial Feed load and explicit refresh, not on app open or resume. Dismissing or reading a card does **not** immediately pull in the next capped card from that source; the list stays calm and predictable for the current session. The next explicit refresh recomputes the window. Changing the limit setting updates Feed when the sheet is closed, with a brief confirmation (e.g., "Feed limit updated") and no counts.
- **Default:** **All (no limit).** Nothing is hidden from the Feed unless the reader chooses a limit. Onboarding may offer an optional, explicit choice of First 5 / First 10 / Everything (see [Onboarding](onboarding.md); OQ-21).
- **Presets & custom:** First 1, First 3, First 5, First 10, All, Custom. Custom accepts a positive whole number (validate; no zero — use Include in Feed = off to exclude a source, or limit 1 minimum). Invalid/empty input shows inline help and does not save. Presets are discussed in OQ-27.
- **Per-source override:** Each source inherits the global limit (`Default — First 5`) unless overridden: `All` (no limit for this source), or a specific number. Reset to default restores inheritance.
- **No effect on other lists:** Favourites, Dismissed page, Tag views, and Source views show all eligible items regardless of the limit. This keeps saved/library content complete and makes omitted items easy to find.

**Examples:**

| Situation | Result in Feed |
| --- | --- |
| Limit = All (default) | All non-dismissed, read-filtered articles from all included sources, newest first. |
| Limit = First 5; Source A has 12 unread, Source B has 2 unread | 5 newest from A + all 2 from B, merged newest-first. 7 older A articles stay unread and are available in Source A's view and Tag views. |
| Limit = First 5; Show read on; A has 8 read and 4 unread non-dismissed | 5 newest non-dismissed from A regardless of read state (whatever their read status), plus B. |
| Source C overrides to All while global = First 5 | C contributes all eligible articles; other sources remain capped at 5. |
| Source D set Include in Feed = off | D contributes nothing to Feed; D still appears in Feed controls, Source view, Tag views, Favourites if starred. |
| Reader dismisses one of A's capped 5 | A shows 4 cards in the current list; the 6th article does not jump in until the next explicit refresh, then A contributes its newest 5 again. |

### Include in Feed (per source)

- **Default:** on.
- **Off:** The source's articles are excluded from the main Feed only. The source stays subscribed, still updates, and remains accessible via:
  - the Your sources list in Feed controls → Source controls/Source view,
  - Source view (by tapping a source name on any card, or from Feed controls),
  - Tag views (for its matching tags),
  - Favourites (if any of its articles are starred).
- Does **not** unsubscribe, mute, hide articles from Tag/Favourites, or mark anything read. Unsubscribe and Mute are separate, later controls with their own confirmations.
- **When all included sources are off / Feed empty:** Feed empty state explains *"No sources are included in Feed"* with an **Open Feed controls** action. No counts.
- Toggling back on includes eligible items from that source when controls close (an explicit action), respecting Show read and First X rules; reopening the app later does not recompute.

### Source view & Source controls

**Source view (S-21):** A pushed card-list page for one source feed.

- Opened by tapping the source feed name on any card (tap on the name/favicon region; tapping elsewhere on the card opens the article), or from Feed controls → Your sources → row.
- Header: Back, source feed name, Show read toggle, sliders icon (opens Source controls).
- Content: non-dismissed cards from that source, newest first, no First X cap, subject to Show read (default off). Same card layout and actions (read, star, dismiss, overflow, tags).
- If the source is excluded from Feed: a quiet inline note at top *"Not included in Feed"* with an Include action or link to Source controls.
- If a First X limit is active for this source: inline note *"Feed shows the newest 5 from this source. You're seeing everything here."* with Change action. (Use the setting value, not a count of hidden items.)
- Back returns to previous screen/scroll position.

**Source controls (S-20):** A bottom sheet (mobile) / dialog (desktop) for one source.

- Header: source name + close.
- **Include in Feed** switch (default on) with helper: *"When off, this source's articles won't appear in Feed. They stay available in Tag views, Favourites, and Source view."*
- **Newest per feed**: select: `Use global default (<value>)` / `All` / `First 1` / `First 3` / `First 5` / `First 10` / `Custom…`; helper: *"Applies to Feed only. Older articles stay unread and are always available here."*; validation as in [First X per feed](#first-x-per-feed).
- **Open source view** row.
- Later: Mute updates, Unsubscribe (separate confirm; S-15).
- No counts.

### Feed controls (S-19)

Central sheet for what appears in Feed and sources.

- Entry: **sliders icon** in the top bar of Feed/Tag/Favourites/Dismissed (always visible; on narrow screens it sits between Show read and Tags).
- Sheet layout (mobile bottom sheet with drag handle; desktop centered dialog):
  - Header: **Feed controls** + close.
  - **Reading** section:
    - **Only unread / Show read** row mirroring the top-bar toggle (same state, synchronized) with helper: *"Off shows only unread articles in Feed, Tag views, and Source views."*
  - **Each feed** section:
    - **Newest per feed** row showing current global value (`All`, `First 5`, …) and chevron. Tapping opens a single-choice list with descriptions: All / First 1 / First 3 / First 5 / First 10 / Custom…; selecting applies immediately; custom opens a numeric input inline; error text for invalid values.
    - Helper: *"Limits how many of the newest articles each source adds to Feed. Older articles stay unread and are always available from the source."*
  - **Your sources** section:
    - Search field "Find a source" (when more than ~8 sources).
    - List rows: source name, current summary (e.g., *"First 5 · Included"* or *"Not in Feed"* or *"Default (All)"* — words, no counts). Tapping opens Source controls (S-20). Optionally a trailing chevron.
    - If no sources: explanatory text *"No sources yet. Add a feed to get started."*
  - **Reset presentation settings** text action at bottom. Confirmation dialog: *"Reset Feed controls? Sources will be included again, per-source limits and the newest-per-feed limit return to All. Dismissed articles, stars, and read progress won't change."* [Cancel] [Reset].
- No counts anywhere. No "X articles hidden".
- Selecting a limit closes the selector; the sheet reflects the new value; on close, Feed updates and a small toast may confirm *"Feed limit updated"* (no Undo needed; reset/reopen to change back).

### Interaction with other features

- **Dismiss:** Always removes from every active list immediately, including capped lists. Dismissed count not shown. Restore from Dismissed returns to Feed if eligible (included source, read filter, within current cap at the next explicit refresh; if not within cap, it is still unread and available in Source view). No error if capped.
- **Star:** Independent; starring a capped article is possible if encountered in Source view/Tag view/Favourites; it appears in Favourites regardless of cap/include. Dismissing a starred article hides it from Favourites until restored.
- **Read / unread:** Opening marks read; if Show read is off, card stays in place until explicit refresh. No cap backfill during the session.
- **Tags:** Tag views show all non-dismissed articles with that tag regardless of First X or Include in Feed; Show read applies per page. Tapping a tag still works from any card.
- **Source view:** Always shows all non-dismissed eligible items from that source, no cap, regardless of Include in Feed. This is the escape hatch that makes caps safe.
- **Lexical/semantic search:** Not in first release; future controls may add saved views/rules. Not needed for caps because Source view + Tags cover access.

---

## Microcopy proposals

| Context | Copy |
| --- | --- |
| Feed controls entry label | "Feed controls" |
| Reading section title | "Reading" |
| Reading helper (Show read; label OQ-25) | "Off shows only unread articles in Feed, Tag views, and Source views." |
| Each feed title | "Each feed" |
| Newest per feed label | "Newest per feed" |
| Newest per feed helper | "Limits how many of the newest articles each source adds to Feed. Older articles stay unread and are always available from the source." |
| Limit options | "All — Show every article from each source" / "First 1 — The newest article from each source" / "First 3" / "First 5" / "First 10" / "Custom…" |
| Custom label | "Articles per source" (numeric input) |
| Custom invalid | "Enter a whole number of 1 or more." |
| Your sources title | "Your sources" |
| Source search placeholder | "Find a source" |
| Source row summary | "First 5 · Included" / "All · Included" / "Not in Feed" / "Default (First 5)" |
| Source controls: Include in Feed | "Include in Feed" |
| Include helper | "When off, this source's articles won't appear in Feed. They stay available in Tag views, Favourites, and Source view." |
| Source controls: Newest per feed | "Newest per feed" |
| Use default option | "Use default (First 5)" / "Use default (All)" |
| Source controls helper | "Applies to Feed only. Older articles stay unread and are always available here." |
| Open source view | "Open source view" |
| Source view cap note | "Feed shows the newest 5 from this source. You're seeing everything here." |
| Source view excluded note | "Not included in Feed" |
| Reset action | "Reset presentation settings" |
| Reset dialog title | "Reset Feed controls?" |
| Reset dialog body | "Sources will be included again, and per-source and newest-per-feed limits return to All. Dismissed articles, stars, and read progress won't change." |
| Limit updated toast | "Feed limit updated" |
| No included sources empty state | "No sources are included in Feed" / "Turn a source back on in Feed controls to see its articles here." |

---

## Accessibility & feedback

- Every control exists in a sheet/dialog reachable from the top bar with an accessible label ("Feed controls"); the sheet traps focus and returns focus to the sliders button on close.
- Show read/Only unread toggle uses a switch/checkbox role with state announced; same state in top bar and sheet.
- Limit selectors are native-feeling single-choice lists/radios, keyboard operable; custom field has inputmode numeric, validation message linked, error announced; valid value saved on confirm/Done.
- Source list rows are buttons with accessible names including source name and current summary; search has clear label; no counts in accessible names.
- Adjusting controls gives immediate visual/verbal feedback; no modal confirmation for non-destructive presentation changes. Reset is confirmed because it changes multiple settings.
- Changing a limit that hides cards should not move focus; preserve scroll anchor where possible.
- Reduced motion honored for list updates.

---

## Future content-control directions (not first release)

These are directions for later design; they should extend the model above without breaking it.

### Tier 2 — Faceted rules from feed data

- For each source, the app can learn the concrete options a feed actually has: recurring title patterns, authors, tags, link domains, content length/reading time, media types, posting cadence.
- A per-feed rule builder offers these facets plus preview ("Matches 7 of the last 10 posts"), with transparent rules shown on cards/source view and easy edit/delete.
- Suggested rules appear from repeated dismissal/read/star behaviour (e.g., "You dismissed 6 'Open Thread' posts from Common Room. Create a rule?"); never auto-created without consent.
- Actions: include/exclude from Feed, apply tag, mark read, auto-dismiss? For calmness, auto-dismiss rules must be explicit, previewed, reversible, and clearly explained; `Dismiss` remains a user action/state with rules able to apply it only when deliberately configured. (Open for later design.)
- Cross-feed rules and community rule packs/tag vocabularies can build on the same transparent model.

### Tier 3 — Subscription levels (from the reference article)

Per source, optional "how this source participates" presets:

- **Show everything** (default for a normal source)
- **Newest N per feed** (covered by First X now)
- **Batched / digest** (show a source's new items together periodically instead of continuously)
- **Only the best / important** (algorithmic/filtered; opt-in and transparent)
- **Quiet / secondary tab** (not in main Feed, accessible in a quieter place)
- **Bookmark only / muted** (subscribe for search/tags later, never in Feed)

These will be designed as separate flows if pursued; the First X per feed and Include in Feed controls are the first steps in this direction.

---

## Requirements & traceability

New requirements are added in [Requirements & acceptance criteria](../requirements.md) under **CUR-01 … CUR-12**. Primary screens: S-19 Feed controls, S-20 Source controls, S-21 Source view. Mocks: M-21 Feed controls, M-22 Source controls, M-23 Source view (see `mocks/index.html`). Related flows: F-18 Feed controls & First X per feed; F-19 Source view & Source controls.

Open questions for this area start at **OQ-25** in [Decisions and open questions](../decisions.md).
