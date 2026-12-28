# Decisions and open questions

Each item has a current proposal so the docs are internally consistent. Mark decisions inline or respond with the OQ number. Defaults remain as proposed until changed.

---

## Settled value choices

These are deliberate product choices, not claims that research proves them universally. Sources and tradeoffs are in [Research](research.md).

| Choice | Status | Evidence note |
| --- | --- | --- |
| No unread counts | Kept as a personal/value choice | Direct RSS-user surveys show many readers value unread counts; no direct study shows counts harm wellbeing, and badge evidence is mixed. |
| No notifications | Kept as a personal/value choice | Evidence supports reducing interruptions, but notification-disabling trials did not automatically reduce checking and sometimes increased FOMO or anxiety. |
| Manual-only refresh | Kept; accessibility gap fixed | No automatic refresh. A non-gesture Refresh control and status feedback are now specified in OQ-38. |
| Warm low-chroma visual direction | Kept as a comfort/brand choice | Low chroma and light tones are better backed than warmth itself; warm colours skew high-arousal in emotion-association research. |
| Read later & reading progress | Decided (OQ-39) | Explicit Later queue; three-state reading (unread / in progress / read); quiet resume progress; no counts or pressure. |
| Privacy | Core promise | No tracking, no ads, no engagement optimisation; feeds, state, and progress stay with the chosen backend; quiet note in Account/Help. |
| Discovery | Focused first release | URL entry only in Epoch 0; OPML import deferred to Epoch 1 if implemented (OQ-23); curated starter list later (OQ-40); feed health and reading-quality features later (OQ-41). |
| Sharing | External share later only | Social feeds, comments, and shared discovery are non-goals; a simple external Share article action is later scope. |
| Word count & read time | Decided | Shown as quiet reading metadata on cards (compact, when it fits and content is available) and in Reader; never as countdowns, time-left claims, streaks, or reading statistics. |
| Reading display | Decided | Reader typography/layout settings live in Account with a live preview; includes accessible type/spacing presets, progress visibility, and configurable tap-to-toggle immersive mode. |

## OQ-01 — Working title and repo name (resolved)

**Decision:** Product name is **Otienne**, coined from Latin *ōtium* ("leisure, free time; peace, quiet, repose, ease"; [Wiktionary](https://en.wiktionary.org/wiki/otium)). It replaces the working title Calmfeed. The local repository folder remains `~/Projects/calmfeed` for now; rename the git repo/remote when practical. Naming was checked informally for app/software clashes (no exact app/software found for Otienne); formal trademark and app-store checks remain for later. Change the spelling only if it collides in a formal check.

## OQ-02 — Show read defaults per page (resolved)

**Decision:** Each list has its own Show read state and default: **off** on Feed and Source view; **on** on Later, Favourites, and Dismissed. Off hides finished/read articles while unread and in-progress stay visible. Each page remembers its own toggle state per reader across sessions (synced when server-side preferences are available; otherwise local per user on the device).

## OQ-03 — Swipe directions and Dismissed-page contextual action (resolved)

**Decision:** Swipe left = **Dismiss**; on the Dismissed page, swipe left = **Restore** (same slot, contextual opposite action). Swipe right = **Read later / Remove from Later** on lists. Star/Unstar moves to the visible star button, card overflow, and Reader star; it is not a default swipe action. RTL mirrors physical directions while keeping the same logical slots. The mapping still needs usability testing, especially on the Dismissed page and with accidental gestures; long-press is not a primary path.

## OQ-04 — Dismissed scope and restoration (resolved)

**Decision:** Dismissal hides an article from **every** other list — Feed, Later, Favourites, Source view, and future search — and only the **Dismissed** page shows it. Dismissing preserves reading state, reading progress, read-later/defer state, and star state. It must remain easy to restore: immediate **Undo** after dismissal, and the Dismissed page always provides Restore. Restoring returns the article according to eligibility: Feed if included/not deferred/Show read allows, Later if deferred, Favourites if starred, plus Source view.

## OQ-05 — Naming: Dismissed vs Hidden, Favourites vs Starred (resolved)

**Decision:** Keep **Dismissed / Dismiss / Restore** and **Favourites / Star / Unstar** as the reader-facing labels everywhere (tabs, snackbars, empty states, account copy). "Dismissed" pairs directly with Restore and avoids the "Show hidden" framing; Favourites names the destination while Star names the action.

## OQ-06 — Reading state, progress timing, and card disappearance (resolved)

**Decision:** Reading has three states: **unread → in progress → read (finished)**. A first meaningful scroll (about one viewport into the article) moves it from unread to in progress; opening and leaving at the top leaves it unread (or to read immediately if the whole article fits without scrolling). In-progress articles remain in Feed and other lists in their normal position, with a quiet progress indicator on cards and in Reader. Reaching the end marks read; manual Mark as read / Mark as unread is available in card and Reader menus. Mark as unread resets to unread and clears saved progress. A card that becomes read stays in place, dimmed with a Read marker, until the next explicit refresh when Show read is off — never disappears under the reader's eyes. Reading position is remembered and resumes on reopen.

## OQ-07 — Favourites page defaults (resolved)

**Decision:** Favourites uses its own persisted Show read state, default **on** (OQ-02). Unstarring on Favourites removes the card immediately with a **"Removed from favourites · Undo"** snackbar, preserving reading state, progress, read-later, and dismiss state. When Show read is on, read cards are dimmed with the quiet **Read** marker; in-progress cards show their quiet progress line, consistent with other lists.

## OQ-08 — Tag presentation and editing (resolved: removed from initial design)

**Decision:** Tags are removed from the initial design and first release. No automatic-tag UI, tag chips on cards, Reader tags, Tag views, Tags sheet, tag search, or tag editing appear in the initial screens, flows, requirements, or mocks. Follow-up direction is deferred under OQ-44 until there is a clear research-backed direction for presentation and editing.

## OQ-09 — Add feed: what is MVP vs long-term? (resolved: Add feed moved to Epoch 1)

**Decision:** The **entire Add feed flow moves to Epoch 1** — quick add and advanced add, plus onboarding's first-feed steps (S-10–S-15, S-17–S-18, F-11, F-12, F-17, ADD-01–10, ONB onboarding steps). Epoch 0 has no Add feed entry points and assumes sources already exist on the reader's backend; accounts with no sources land on the empty Feed state:
- Heading **"No sources yet"**
- Copy *"Feeds available to your account will appear here after you refresh."*
- Actions **Refresh** (primary) and **Feed controls** (text).
- No Add feed CTA, no top-bar `+`, no Welcome/S-18 in Epoch 0.

**Retained deferred designs:** keep the mocks and designs in `docs/use-cases/add-feed/`, `docs/use-cases/add-feed-advanced/`, and `docs/use-cases/onboarding/` plus S-10–S-15/S-17/S-18 and M-12–M-15/M-19/M-20 as Epoch 1 proposals. For the deferred quick path: URL → discovery → preview (title, site, feed address, description, 1–3 sample recent article titles) → editable feed name → Add → success. **Category picker is removed from the quick path** (categories/feed management remain future work under OQ-20). Sample titles stay in preview. Advanced **More options**/S-13 remains Epoch 1 parity work.

**Direct feed filtering (Epoch 1 direction):** include filtering as part of Epoch 1 feed-add/content-control work: inspect the feed's own items and surface concrete, selectable filtering options (e.g., authors, feed categories/tags, recurring title phrases, link domains) with plain-language rules and preview instead of raw query syntax — "like FreshRSS filter actions, but better". Rules are created only by explicit reader action, visible/editable/reversible, and apply only on explicit refresh; filtered-out article semantics and action model (avoiding silent auto-dismiss) are designed with CUR-12 in Epoch 1.

## OQ-10 — Empty state wording (resolved)

**Decision:** Keep the current Show-read-off empty state:

> **You're all caught up**  
> Nothing new right now. Take a break, or look back at what you've read.  
> [Show read]

No Add a feed action in Epoch 0. The separate no-sources empty state is defined by OQ-09 ("No sources yet" · Refresh / Feed controls).

## OQ-11 — Dismissing from the Reader (resolved)

**Decision:** Dismissing from the Reader closes it back to the previous list, removes the card there, and shows the **"Dismissed · Undo"** snackbar. Undo restores the card to its previous place/state without reopening the Reader. Reading state, progress, read-later state, and star state are preserved.

## OQ-12 — Navigation model (resolved)

**Decision:** Bottom nav has four destinations: **Feed / Later / Favourites / Dismissed**. Tags are removed from the initial design (OQ-08 resolved; OQ-44); no Tag views or Tags sheet exist in initial navigation. Source view remains a pushed page with Back and bottom nav preserving origin.

## OQ-13 — Signing out with pending offline changes (resolved)

**Decision:** If changes are still queued, sign-out confirmation explicitly lists what has not synced yet so the reader can make an informed choice. The dialog groups pending changes by type and names the affected article or preference (e.g., "Reading progress · <title>", "Read later · <title>", "Dismissed · <title>", "Favourite · <title>", "Reading settings · Text size"); the list is scrollable if long, with no unread counts or numeric badges. Copy: *"These changes haven't synced yet. If you sign out now, they'll be discarded on this device."* Two choices: **Keep me signed in** (safe default focus; cancels sign-out and keeps queued changes so they can sync later) and **Sign out anyway** (discards queued changes, clears local cache, signs out). No silent loss and no forced block. If nothing is pending, the normal sign-out confirmation appears.

## OQ-14 — Visible pending/rollback behavior offline (resolved)

**Decision:** **No per-item pending marker** in normal offline use. Offline actions apply locally immediately; the slim offline banner explains the state and promise: *"Offline — showing saved articles. Changes will sync when you're back online."* On reconnect, queued actions sync silently. If a queued action fails to save, the affected card/state reverts with a plain-language explanation and **Try again**. Undo cancels a pending action locally. No reduced-opacity cue (ambiguous with read dimming), no pending counts or badges. Offline and rollback messages are announced via a polite live region.

## OQ-15 — Card visuals: thumbnails, excerpts, density (resolved)

**Decision:** Epoch 0 uses text-first cards with no thumbnails: source line, publication time, compact reading time/word count, title (up to 3 lines), optional 2-line excerpt when the feed provides one, star button, overflow menu, and quiet progress line for in-progress items. Excerpts stay at 2 lines. Tag chips are removed with tags (OQ-08 resolved). **Optional thumbnails** are tracked as an Epoch 1 exploration (setting, not default); card layouts do not depend on them.

## OQ-16 — Refresh behavior and auto-refresh (resolved)

**Decision:** No automatic content refresh of any kind. Opening or resuming the app restores the same feed exactly as left; only explicit reader refresh fetches new articles. No freshness cue is shown. If an explicit refresh finds new articles while scrolled down, show a text-only "New articles" pill (no number) that scrolls to top; no numbers anywhere. Refresh control, scope, and status feedback are defined in OQ-38.

## OQ-17 — Time display (resolved)

**Decision:** Cards show relative publication time ("2h ago", "Yesterday", "Mon"). Reader meta shows the exact localised date/time. Cards expose the exact timestamp to assistive tech via an accessible label, and desktop hover/focus may reveal it as a tooltip; no long-press requirement. Show read never changes ordering. Relative time remains the default; an optional relative-vs-absolute setting is deferred to later.

## OQ-18 — PWA share target for Add feed

**Proposed for later:** Register the installed PWA as a share target so sharing a URL from the browser lands directly on Add feed with the address prefilled. Add feed is Epoch 1 (OQ-09 resolved); this stays a later Epoch 1 decision, not Epoch 0.

## OQ-19 — Automatic tagging controls (deferred with tags)

**Deferred:** Tags are removed from the initial design (OQ-08 resolved). Automatic-vs-manual tagging, correction/editing, provenance, and any rule/tag settings are part of the future tag direction (OQ-44), not the first release.

## OQ-20 — Feed management and categories

**Proposed:** Add feed/feed management, including categories, is deferred to Epoch 1 (OQ-09 resolved). The category picker is removed from the deferred quick add path. Epoch 0 has no category navigation, feed browser, editing, or unsubscribing. Confirm the Epoch 1 category/feed-management scope later.

## OQ-21 — Onboarding: optional First X per feed choice (resolved)

**Decision (deferred with onboarding to Epoch 1):** No content-limit question appears in onboarding. When onboarding/Add feed ship in Epoch 1, first-feed success (S-18) stays confirmation plus Start reading; **How much from each feed?** lives in Feed controls (S-19) and is available when the reader wants it. The global default remains All (OQ-26).

## OQ-22 — Gesture hint placement (resolved)

**Decision:** No gesture hint on S-18 (deferred with onboarding to Epoch 1) and no Welcome principle strip. A single quiet, dismissible inline hint appears on the first populated card list where cards are visible: *"Swipe left to dismiss, right to read later — or use the buttons and card menu."* It is shown once per account, never as a modal, and can be re-found in Help. Existing readers with feeds see it only on their first populated list if it has not been shown yet. This hint remains Epoch 0 behavior.

## OQ-23 — OPML import in onboarding (resolved: deferred to Epoch 1)

**Decision:** OPML import is deferred to **Epoch 1, if ever implemented**. Epoch 0 shows no **Import feeds** action on Welcome or empty Feed and does not require OPML capability from the backend. The existing import-flow specs remain as deferred design notes only.

## OQ-24 — Welcome exit wording (resolved)

**Decision (deferred with onboarding to Epoch 1):** Welcome exit link says **"Skip for now"**. It marks onboarding skipped and lands on the empty Feed; Welcome is never shown again automatically. No nagging on return. In Epoch 0 there is no Welcome screen; accounts go straight to Feed/the no-sources empty state.

## OQ-25 — Label: "Show read" vs "Only unread" (resolved)

**Decision:** Keep the single control labelled **Show read**. Off hides finished/read articles and keeps unread and in-progress articles visible; on shows read cards dimmed with the Read marker. Retire "Only unread" as a label because in-progress articles now remain visible when Show read is off. Helper text: *"Off hides finished articles. Unread and in-progress articles stay visible."*

## OQ-26 — Default for First X per feed (resolved for Epoch 0)

**Decision:** Epoch 0 global default is **All (no limit)**, so nothing is hidden without explicit reader choice. First X is set in Feed controls (OQ-21 resolved). **Epoch 1 investigation:** whether Feed controls and Source view are visible/discoverable enough for readers with high-volume feeds; revisit the default only if evidence shows the control is not found and the firehose problem persists.

## OQ-27 — First X presets and scope (resolved)

**Decision:** Presets are **All / First 1 / First 3 / First 5 / First 10 / Custom**, with Custom accepting a whole number **1–100** (no zero; "All" is the clearer choice above 100). It applies to **Feed only**, after Dismissed, Read later, and Show read filtering; Later, Favourites, Dismissed, and Source view show all eligible items without this cap. Per-source overrides use the same presets/custom.

## OQ-28 — Include in Feed semantics (resolved)

**Decision:** Include in Feed is per source, on by default; off excludes the source from the **main Feed only**. The source remains subscribed and visible in Feed controls → Your sources and Source view; starred articles still appear in Favourites; deferred articles still appear in Later. It does not unsubscribe, mute, mark read, dismiss, or change reading state. If all sources are off → empty Feed with **Open Feed controls**. Unsubscribe and mute remain separate later controls.

## OQ-29 — Limit recalculation timing (resolved)

**Decision:** First X applies on initial Feed load and explicit refresh. Dismissing, deferring to Later, or finishing a card does **not** immediately pull in the next capped card from that source during the same session; the list stays calm. Opening/in-progress does not remove a card from Feed. The next explicit refresh recomputes the window. Changing the limit setting updates Feed when the controls sheet closes, with a brief "Feed limit updated" toast. No immediate backfill.

## OQ-30 — Source view entry, defaults, and access (resolved)

**Decision:** Keep the current model for now (revisit if a clearer entry emerges during review):
- Tapping the **source name/favicon** on any card opens Source view; the rest of the card opens Reader. Source view is also reachable from **Feed controls → Your sources** (Source controls → Open source view); card overflow/accessible action can offer it too.
- Shows all non-dismissed eligible cards from that source, newest first, **no First X cap**.
- **Show read default off** (unread and in-progress stay visible; toggle available).
- Quiet inline notes for active limits ("Feed shows the newest 5 from this source. You're seeing everything here." + Change) and exclusions ("Not included in Feed" + Include).
- Back returns to origin and scroll state.

## OQ-31 — Feed controls surface in the top bar (resolved)

**Decision:** Top bars:
- **Feed:** title · Refresh icon · Show read pill · Feed controls (sliders) · Account. No Add feed `+` in the top bar.
- **Later / Favourites:** title · Show read pill · Feed controls (sliders) · Account. No Refresh, no Add feed.
- **Dismissed:** title · Show read pill · Account. No Feed controls, no Add feed.
- **Source view:** Back · source name · Refresh · Show read · Source controls (sliders).

Feed controls sheet contains Reading (Show read), Each feed (First X), Your sources, and Reset presentation settings. In Epoch 0 there is no **Add a feed** row; Add feed moved to Epoch 1 (OQ-09 resolved; its entry points return with that deferred flow). Sliders are icon buttons with accessible labels/tooltips; no FAB or top-bar overflow needed.

## OQ-32 — Future content-control priorities

**Directions proposed in [Content controls](experience/content-controls.md):** Tier 2 feed-derived direct filtering and faceted per-feed rules from feed data (authors, feed categories/tags, recurring title phrases, link domains, length, cadence) with plain-language rules, previews, and suggested rules — no raw query syntax needed; Tier 3 subscription levels (batching/digest, quiet, important-only, bookmark-only), mute updates. OQ-09 adds direct feed filtering as part of Epoch 1 feed-add/content-control work. Which of these should be designed next after the first release is reviewed?

## OQ-33 — Preferences storage and FreshRSS extension (resolved)

**Decision:** **Epoch 0** ships without requiring the optional FreshRSS extension; preferences are stored locally per user on the device (per-user, durable). In Account/Settings show the quiet note *"Preferences are saved on this device."* when preferences are device-local; no badge, banner, or onboarding warning. Normal error feedback applies if saving fails.

**Epoch 1** will include the optional FreshRSS extension for server-side preference sync. Design preferences to be sync-capable now: when the extension is active (or on a server-side backend), preferences sync server-side with no noisy badge and the device-local note is omitted. Epoch 1 work should implement the extension with this model in mind.

**Migration path (Epoch 0 local → Epoch 1 server-side):**
- **Server has no preferences for this user:** migrate the device's local preferences atomically to the server; keep a local cache; the Account note is removed (no "synced" badge).
- **Server has preferences and local has no customizations:** adopt server preferences, so a new device does not overwrite account settings.
- **Both server and local have differing customized preferences:** do not silently overwrite; show a one-time calm choice in Account/Settings — **Use settings from this device** or **Use account settings** — with a short summary of what differs.
- **Migration fails offline/error:** keep local preferences untouched, keep *"Preferences are saved on this device."*, and show a quiet explanation + **Try again**; retry later, no silent loss.
- **While active:** server is the per-user source of truth; all existing preference keys migrate; changes sync across devices; local cache remains for offline use; migration is idempotent and per-user.
- **Extension removed/disabled:** keep the last-synced local copy per user, revert to the device-local note, and keep edits local; when active again, reconcile with the same rules (one-time choice only if values genuinely conflict).
- **Sign-out:** local cache/preferences clear per user as before; when the extension is active, signing in again pulls the user's server preferences; no cross-user leakage.
- **No notifications, badges, or counts** accompany migration.

## OQ-34 — Sign-in and user switching for future local/self-hosted backends

**Proposed:** Every backend has users from the start. FreshRSS-first uses SSO (AUTH-01). The sign-in, local user creation/switching, and session UX for the future fully local and fully self-hosted backends will be designed when those backends enter scope; current screens and state remain per-user ready.

## OQ-35 — Accent roles, colours, and frequency (resolved)

**Decision:** Adopt both sparse functional accent roles from [Visual design system](foundations/visual/design-system.md): **Caution** for destructive operations and error/warning emphasis (Reset presentation settings, sign-out confirmation, future destructive confirmations, refresh-failure banner) and **Attention** for rare flow nudges or transient emphasis (onboarding primary action, one-time hint, "New articles"). Apply only to small elements (icon, label, hairline border, soft tint), never large surfaces or body text; at most one accented element per screen; always pair with icon/text/shape. Muted clay (Caution) and muted ochre (Attention) remain provisional candidate hues; exact values must pass AA contrast (4.5:1 text / 3:1 UI) and calmness validation before locking. Do not expand accents to routine chrome, links, or large surfaces.

## OQ-36 — Article content typeface direction (resolved)

**Decision:** Sans-serif for all interface chrome; article titles and reading body use a distinct **serif-direction** reading face as the default (as shown in mocks). Reading settings expose serif / sans / accessibility-oriented choices with live preview. Final specific typefaces are chosen and tested later at mobile sizes in light and dark. Legibility is guaranteed by measure, size, leading, spacing, contrast, and avoiding light/ultralight weights — not by serif-vs-sans category, since research does not establish a consistent legibility advantage.

## OQ-37 — Appearance setting placement and behaviour (resolved)

**Decision:** **Appearance: System / Light / Dark** lives in Account/Settings. **System** is the default and follows the OS setting live; Light/Dark override is stored per user (local in Epoch 0; sync-capable/Epoch 1 extension). No theme question appears during onboarding. Theme changes are calm (short crossfade or instant with reduced motion), apply before first paint, and update status bar/PWA theme colour.

## OQ-38 — Refresh control accessibility and status feedback (resolved)

**Decision:** Refresh is manual and explicit, available only on lists where new items can arrive: **Feed** and **Source view**. Later, Favourites, and Dismissed do not offer refresh.

- **Non-gesture path:** a visible **Refresh** control in the list top bar with accessible label "Refresh articles" (desktop shows a tooltip/label), plus the desktop keyboard shortcut `r`. Pull-to-refresh remains an optional touch shortcut, and contextual empty states keep their existing **Refresh** action.
- **While refreshing:** existing cards stay; the control shows a busy state and ignores repeat triggers; a polite live region announces *"Refreshing…"*.
- **Result:** new cards at the top insert calmly; if scrolled away from the top, keep position and show the text-only *"New articles"* pill (no number), which scrolls to top and reveals them. Both are announced. If no new cards arrive, show a transient quiet *"Up to date"* status (visible briefly and announced).
- **Failure:** with cached cards, show the persistent inline banner *"Couldn't refresh. Showing saved articles."* with **Try again**; without cache, show the normal error state. Failures are announced.
- **Action-result feedback vs freshness cue:** transient status shown only as the result of an explicit refresh is feedback and is allowed. Ambient or persistent freshness information — last-updated timestamps, "new since last visit" markers, app-icon dots/badges, or automatic freshness text — is not allowed. Status messages are never stored as list metadata.
- **Placement follow-up:** test the mobile top-bar control with keyboard, screen-reader, and motor-impaired users. If Tag/Source top bars are too dense, move Refresh into a clearly labelled overflow menu with the same keyboard, screen-reader, and status behavior.

## OQ-39 — Read later and reading progress model (resolved)

**Decision:** Read later is an explicit state, independent of reading state, progress, star, and dismiss. Reading has three states: **unread → in progress → read (finished)**.

- **Deferring / Read later:** available from the Reader bookmark, card overflow menu, and right swipe. Deferring removes an article from the main Feed only; it remains in Source view and Favourites where eligible, and appears in **Later**. Removing from Later returns it to Feed on the next explicit refresh if eligible (included source, Show read/open, within First X); otherwise it remains available in Source/Favourites.
- **Later page:** fourth bottom-nav tab. Two sections: **Read later** (explicitly deferred; includes unread, in-progress, and read items) and **In progress** (started, unfinished, not explicitly deferred). No item appears in both sections. Show read defaults on; no Refresh; no counts. Read later is sorted newest saved first; In progress is sorted most recently read first.
- **Reading state:** a first meaningful scroll (about one viewport into the article) moves unread to in progress; opening and leaving at the top leaves it unread. Reaching the end, or content that fits without scrolling, marks it read. Manual Mark as read / Mark as unread is available. Mark as unread clears saved progress. In-progress articles stay in Feed and other lists in normal position; Show read off hides only finished/read articles.
- **Reading progress:** store position per article to resume where the reader stopped. Card shows a quiet thin progress line only on in-progress items; Reader shows a progress indicator and restores position. No percentages, timers, streaks, notifications, rankings, recommendations, or engagement optimisation.
- **Swipe mapping:** left = Dismiss (Restore on Dismissed); right = Read later / Remove from Later. Star/Unstar stays on the visible star button, card overflow, and Reader star; long-press is not a primary control.
- **Independence:** deferring does not mark read, star, or dismiss. Dismissing preserves read state, progress, star, and defer state; dismissed articles appear only on Dismissed and never in Later. Restoring returns them according to eligibility (Feed if eligible and not deferred, Later if still deferred, Favourites if starred).
- **Offline/durability:** reading state, reading progress, and defer state are durable per user, sync when backend state sync is available, and queue offline like other actions.

**Research note:** This replaces "read later = unread" because read-it-later research describes deliberate deferral as a save mental model, and progress/resume is a commonly valued reading feature. Netflix-style engagement tracking is explicitly not copied: progress serves resume only.

---

---

## OQ-40 — Curated starter feed list (resolved: Epoch 1 direction)

**Decision:** Add a curated starter feed list as an **Epoch 1 exploration** (not Epoch 0): optional, editorial (not algorithmic), non-personalised, no counts/popularity numbers, no ads/paid placement, no tracking, with broad neutral categories and periodic review of broken feeds. Entry lives inside Add feed / Your sources with URL entry always available; onboarding stays minimal. Exact curation, sourcing, frequency, and whether it ships with the app or chosen backend remain Epoch 1 research.

---

## OQ-41 — Feed health and reading-quality features (resolved: Epoch 1 exploration bucket)

**Decision:** Confirm this as an **Epoch 1 exploration bucket** — nothing in it is committed to Epoch 0 and no order is fixed. Items:
- **Feed health / broken-feed status** — quiet visibility in Your sources / Source controls; manual retry via Refresh; no notifications/alerts.
- **Highlights and notes with export** — deferred feature; no social/popular-highlight layer.
- **Search** — within articles and across saved / Later / Favourites; user-initiated, no search analytics/tracking.
- **Full-text extraction** — advanced feed/content option, aligned with deferred advanced Add feed.
- **Tables / faster reading and other reading-quality candidates** — exploratory only.

**Guardrails:** All later implementation stays user-initiated and calm: no alerts, ranking, or progress-based recommendations. Epoch 0 already includes reading typography/layout settings, word count/read time, immersive mode, outline/Contents, footnote handling, and reading-position memory.

---

## OQ-42 — Reading-start and finish detection calibration (important validation)

**Decision direction:** In-progress starts after a first meaningful scroll (about one viewport into the article), not on open and not by a timer. Reaching the end (or content fitting without scrolling) marks read; manual Mark as read/unread overrides.

**Why it is important:** This is the core of the three-state reading model. It must be tested against real article layouts, short posts, images loading, footnotes, long reading times, accessibility scrolling, and accidental scrolls. The exact threshold (one viewport vs a smaller distance/percentage, and what counts as "end" with footers/footnotes) is deliberately tunable, but the principle is fixed: no time tracking, no hidden attention monitoring, and opening + backing out at the top must leave an article unread.

**Validation needed:** usability tests for start detection, resume accuracy, completion detection, and comprehension of In progress; confirm with keyboard/screen-reader and reduced-motion users.

**Data basis (open; store signals separately):** Keep the underlying reading signals separate from the current detection heuristic so the heuristic can be amended without losing state: e.g., last opened/read timestamp, first opened timestamp, progress position/tracker (and progress-updated time), current reading state, and completion/manual-override source. Additional signals may be added after validation. These are per-user reading-state data used only for resume, ordering (In progress most recently read first), and detection; they are never engagement analytics, recommendations, notifications, or behavioral profiling. Keep OQ-42 open until validated.

---

## OQ-43 — Link-only feeds (resolved: Epoch 1 exploration only)

**Decision:** Link-only feeds are an **Epoch 1 exploration only**. Epoch 0 does not handle them differently — no special card/Reader treatment, no extraction, no additional link-only fallback work. Keep the existing word count/read time rule (show only when content is available; never guess). Future Epoch 1 research can revisit link-only presentation, external-link reading state, optional extraction, and aggregator/multi-link posts.

---

## OQ-44 — Tags direction (resolved: Epoch 1 research-first exploration)

**Decision:** Tags and automatic tagging remain removed from Epoch 0 (OQ-08 resolved) and sit in **Epoch 1 as research-first exploration**. Do not reintroduce tag UI or partial auto-tagging until a research-backed presentation and editing model is approved. Keep the existing research on tag confusion, bias, provenance, and cross-feed semantics as the starting point.

**Future research questions:** Is automatic tagging valuable enough to readers? How should tags be presented on cards and in Reader, if at all? Automatic, manual, or both; can readers add/remove/correct tags? How should provenance, accuracy, bias, and cross-feed semantics work? What evidence supports the presentation/editing model?

---

## Summary of assumptions waiting on confirmation

| # | Assumption currently baked into docs |
| --- | --- |
| OQ-01 | Resolved: product name **Otienne** (from Latin *otium*); local repo folder stays `~/Projects/calmfeed` for now |
| OQ-02 | Resolved: each list has its own Show read state/default; Feed and Source view off, Later/Favourites/Dismissed on |
| OQ-03 | Resolved: left = Dismiss/Restore; right = Read later / Remove from Later; Star visible |
| OQ-04 | Resolved: Dismissed hides from every other list; reading state, progress, defer, and star preserved; Undo + Dismissed restore |
| OQ-05 | Resolved: keep Dismissed / Dismiss / Restore and Favourites / Star / Unstar |
| OQ-07 | Resolved: Favourites Show read on; unstar Undo snackbar; quiet Read marker on read cards |
| OQ-09 | Resolved: entire Add feed flow moves to Epoch 1 (category picker dropped from quick path; designs retained); Epoch 0 no Add feed/onboarding, no-sources empty state; feed-derived direct filtering included in Epoch 1 direction |
| OQ-10 | Resolved: keep "You're all caught up / Nothing new right now" heading; Show read action; no Add feed |
| OQ-14 | Resolved: no per-item pending marker; offline banner explains queued sync; failures roll back with Try again; Undo local |
| OQ-17 | Resolved: relative time on cards, exact date/time in Reader and accessible label; Show read doesn't change ordering; format setting later |
| OQ-30 | Resolved (for now): source name/favicon and Feed controls open Source view; no First X cap; Show read default off; limit/exclusion notes with actions |
| OQ-06 | Resolved: unread → in progress → read; resume position; progress bar on started items |
| OQ-08 | Resolved: tags removed from initial design; follow-up under OQ-44 |
| OQ-11 | Resolved: Dismiss from Reader closes back to list + Undo; states preserved; does not reopen Reader |
| OQ-12 | Resolved: Feed / Later / Favourites / Dismissed; no Tags destination in initial design |
| OQ-13 | Resolved: sign-out lists unsynced changes explicitly; Keep me signed in / Sign out anyway; no forced block |
| OQ-15 | Resolved: text-first cards, no thumbnails in Epoch 0, 2-line excerpt; optional thumbnails tracked in Epoch 1 |
| OQ-21 | Resolved (deferred with onboarding to Epoch 1): no limit choice in onboarding; First X lives in Feed controls |
| OQ-22 | Resolved: one dismissible inline hint on first populated list; re-find in Help (remains Epoch 0) |
| OQ-23 | Resolved: OPML import deferred to Epoch 1 if ever implemented; no Epoch 0 Import feeds action |
| OQ-24 | Resolved (deferred with onboarding to Epoch 1): Welcome exit says "Skip for now" |
| OQ-25 | Resolved: Show read off hides read/finished; unread + in progress stay |
| OQ-26 | Resolved for Epoch 0: First X default All in Feed controls; Epoch 1 investigates control/Source visibility |
| OQ-27 | Resolved: presets All/1/3/5/10/Custom 1–100; cap applies Feed only |
| OQ-28 | Resolved: Include in Feed excludes from Feed only; still in Favourites/Later/Source view/Feed controls |
| OQ-29 | Resolved: no immediate cap backfill on dismiss/defer/finish; recompute on refresh/limit change |
| OQ-31 | Resolved: sliders opens Feed controls; no top-bar +; no Add a feed row/empty-state CTA in Epoch 0 (Add feed moved to Epoch 1) |
| OQ-33 | Resolved: Epoch 0 local-only preferences + quiet note; Epoch 1 optional FreshRSS extension with explicit local→server migration and conflict/fallback rules |
| OQ-35 | Resolved: both sparse accents (Caution, Attention); muted clay/ochre provisional pending contrast/calm validation |
| OQ-36 | Resolved: Sans UI; default serif-direction reading face; Reading settings offer serif/sans/accessibility choices; final faces tested later |
| OQ-37 | Resolved: Appearance System/Light/Dark in Account; System default follows OS live; no onboarding theme question |
| OQ-38 | Resolved: Refresh control on Feed/Source top bars; pull-to-refresh optional; `r` shortcut; status feedback; no refresh on Later/Favourites/Dismissed |
| OQ-39 | Resolved: explicit Later queue + three-state reading + quiet progress/resume |
| OQ-40 | Resolved: Epoch 1 optional editorial curated starter feed list in Add feed/Your sources; no counts/ads/tracking |
| OQ-41 | Resolved: Epoch 1 exploration bucket (feed health, highlights/export, search, full text, tables/faster reading); no alerts/ranking |
| OQ-42 | Open validation: one-viewport threshold/finish detection; store raw signals separately from heuristic (open/read timestamps, progress, state, override) |
| OQ-43 | Resolved: Epoch 1 exploration only; Epoch 0 does not handle link-only feeds differently |
| OQ-44 | Resolved: Epoch 1 research-first tags direction; no tag UI/auto-tagging until research-backed model approved |
