# Decisions and open questions

## Settled value choices

| Choice | Evidence / rationale | Decision |
| --- | --- | --- |
| No unread counts | Existing RSS surveys value counts; no direct evidence counts harm wellbeing; badge evidence mixed; dots-vs-numbers untested (see [Research](research.md)) | Keep no counts anywhere; test awareness/pressure |
| No notifications | Interruptions/alerts cost attention; notification-off trials mixed (sometimes more FOMO/anxiety) | Keep no notifications; no wellbeing-cure claim |
| Manual-only refresh | Autonomy guidance supports user-initiated change; platform norms expect auto-refresh; pull-only risks WCAG | No auto-refresh; visible Refresh + `r` + status |
| Read later & progress | Read-it-later research supports deliberate save; hidden queues rarely retrieved; progress/resume valued; exact model untested | Explicit Later + three-state reading + quiet resume; OQ-42 validation |
| Warm low-chroma visuals | Low chroma/complexity calm; warm backgrounds help reading; warm hues can be arousing; monochrome preference varies | Warm low-chroma direction; validate contrast/dark mode |
| Word count/read time | Utility metadata; estimates can pressure; no direct test | Quiet metadata on cards/Reader; no countdowns/time-left/stats |
| Reading settings | E-reader demand for presets + accessible spacing/fonts + progress visibility | Account Reading settings live preview + accessible options |
| Tags | Tags confuse; algorithmic tags subjective/biased; cross-feed coherence unsupported | Removed initial design (OQ-08); Post-Version 0 research-first (OQ-44) |

## OQ-01 — Product and repo name (resolved)

**Decision:** Product name **Otienne**, coined from Latin *ōtium* ("leisure, free time; peace, quiet, repose, ease"; [Wiktionary](https://en.wiktionary.org/wiki/otium)). Local repo folder is `~/Projects/otienne`; remote repo naming follows the project name. Informal app/software clash check only; formal trademark/app-store check later; change spelling only if formal check collides.

## OQ-02 — Show read defaults per page (resolved)

**Decision:** Each list has its own Show read state/default: **off** Feed & Source view; **on** Later, Favourites, Dismissed. Off hides finished/read, keeps unread/in-progress; each page remembers toggle per reader/syncs where server prefs available.

## OQ-03 — Swipe directions and Dismissed-page contextual action (resolved)

**Decision:** Swipe left = **Dismiss**; on Dismissed = **Restore** (same slot contextual opposite). Swipe right = **Read later / Remove from Later**. Star/Unstar visible button/overflow/Reader star, not default swipe. RTL mirrors physical direction, same logical slots. Mapping needs usability testing (Dismissed/accidental gestures); long-press not primary.

## OQ-04 — Dismissed scope and restoration (resolved)

**Decision:** Dismissal hides article from **every** other list — Feed, Later, Favourites, Source view, future search — only Dismissed page shows it. Preserves reading state/progress/defer/star. Easy restore: immediate **Undo** + Dismissed page (Account → Dismissed articles) always Restore. Restore returns per eligibility: Feed if included/not deferred/Show read allows, Later if deferred, Favourites if starred, always Source view.

## OQ-05 — Naming: Dismissed vs Hidden, Favourites vs Starred (resolved)

**Decision:** Keep **Dismissed / Dismiss / Restore** and **Favourites / Star / Unstar** everywhere (pages, snackbars, empty states, account copy). "Dismissed" pairs with Restore and avoids "Show hidden" framing; Favourites names destination, Star action.

## OQ-06 — Reading state, progress timing, and card disappearance (resolved)

**Decision:** Three states **unread → in progress → read (finished)**. First meaningful scroll (~one viewport) moves unread→in progress; open/leave top stays unread (or read immediately if article fits without scrolling). In-progress stays in normal list position with quiet progress indicator on cards/Reader. Reaching end marks read; manual Mark read/unread available. Mark unread resets unread + clears progress. Read card stays in place dimmed + Read marker until next explicit refresh when Show read off — never disappears under reader's eyes. Position remembered/resumed on reopen.

## OQ-07 — Favourites page defaults (resolved)

**Decision:** Favourites own persisted Show read default **on** (OQ-02). Unstar removes immediately with **"Removed from favourites · Undo"**, preserving reading state/progress/read later/dismiss. Show read on: read cards dimmed + quiet Read marker; in-progress show progress line.

## OQ-08 — Tag presentation and editing (resolved: removed from initial design)

**Decision:** Tags removed from initial design/first release. No automatic-tag UI, tag chips on cards, Reader tags, Tag views, Tags sheet, tag search, or tag editing in initial screens/flows/requirements/mocks. Follow-up under OQ-44 until research-backed direction for presentation/editing.

## OQ-09 — Add feed: what is MVP vs long-term? (resolved: Add feed moved to Post-Version 0)

**Decision:** **Entire Add feed flow moves to Post-Version 0** — quick + advanced + onboarding first-feed steps (S-10–S-15, S-17–S-18, F-11, F-12, F-17, ADD-01–10, ONB onboarding). Version 0 no Add feed entry points; sources assumed existing on backend; no-source accounts land empty Feed:
- **"No sources yet"** / *"Feeds available to your account will appear here after you refresh."* / **Refresh** (primary) · **Feed controls** (text).
- No Add CTA/top-bar `+`/Welcome/S-18 Version 0.

**Deferred designs retained:** `docs/use-cases/add-feed/`, `add-feed-advanced/`, `onboarding/`, S-10–S-15/S-17–S-18, M-12–M-15/M-19–M-20. Deferred quick path: URL → discovery → preview (title/site/feed address/description/1–3 sample titles) → editable name → Add → success. **Category picker removed from quick path** (categories/feed management OQ-20 later). Sample titles stay. Advanced More options/S-13 Post-Version 0 parity.

**Direct feed filtering (Post-Version 0 direction):** inspect feed's own items, surface concrete selectable options (authors, feed categories/tags, recurring title phrases, link domains, etc.) with plain-language rules/preview instead of raw query syntax — "like FreshRSS filter actions, but better". Rules explicit reader action, visible/editable/reversible, apply explicit refresh only; filtered-out semantics/action model designed with CUR-12 (avoid silent auto-dismiss).

## OQ-10 — Empty state wording (resolved)

**Decision:** Keep Show-read-off empty copy:
> **You're all caught up**
> Nothing new right now. Take a break, or look back at what you've read.
> [Show read]

No Add a feed Version 0. Separate no-sources state defined by OQ-09.

## OQ-11 — Dismissing from the Reader (resolved)

**Decision:** Dismiss from Reader closes back to previous list, removes card there, shows **"Dismissed · Undo"** snackbar. Undo restores card previous place/state without reopening Reader. Reading state/progress/read-later/star preserved.

## OQ-12 — Navigation model (resolved)

**Decision:** Bottom nav three destinations: **Feed / Later / Favourites**. **Dismissed** is a secondary page reached from the Account menu (**Dismissed articles** row at the top). Tags removed initial design (OQ-08/OQ-44); no Tag views/Tags sheet. Source view pushed page with Back and bottom nav preserving origin; Dismissed pushed page with compact Back and origin tab selected.

## OQ-13 — Signing out with pending offline changes (resolved)

**Decision:** Pending queued changes at sign-out: confirmation explicitly lists what hasn't synced, grouped by type naming affected article/preference (e.g. "Reading progress · <title>", "Read later · <title>", "Dismissed · <title>", "Favourite · <title>", "Reading settings · Text size"); scrollable if long; no counts/numeric badges. Copy: *"These changes haven't synced yet. If you sign out now, they'll be discarded on this device."* Choices: **Keep me signed in** (safe default focus; cancels sign-out/keeps queue) and **Sign out anyway** (discards queued changes, clears local cache, signs out). No silent loss/forced block; normal confirm if none pending.

## OQ-14 — Visible pending/rollback behavior offline (resolved)

**Decision:** **No per-item pending marker** normal offline use. Actions apply locally immediately; slim banner explains: *"Offline — showing saved articles. Changes will sync when you're back online."* Reconnect syncs queued actions silently. Failed queued action reverts affected card/state + plain explanation + **Try again**. Undo cancels pending action locally. No reduced-opacity cue (ambiguous with read dimming), no pending counts/badges. Offline/rollback announced polite live region.

## OQ-15 — Card visuals: thumbnails, excerpts, density (resolved)

**Decision:** Version 0 text-first cards, no thumbnails: source line, publication time, compact reading time/word count, title (up to 3 lines), optional 2-line excerpt when provided, star button, overflow menu, quiet progress line for in-progress. Excerpts stay 2 lines. Tag chips removed (OQ-08). **Optional thumbnails** Post-Version 0 exploration (setting, not default); card layouts don't depend on them.

## OQ-16 — Refresh behavior and auto-refresh (resolved)

**Decision:** No automatic content refresh. Open/resume restores exact feed as left; only explicit refresh fetches. No freshness cue. If explicit refresh finds new articles while scrolled down: text-only "New articles" pill (no number) scrolls top; no numbers anywhere. Refresh control/scope/status in OQ-38.

## OQ-17 — Time display (resolved)

**Decision:** Cards relative publication time ("2h ago", "Yesterday", "Mon"). Reader exact localised date/time. Cards expose exact timestamp to assistive tech via accessible label; desktop hover/focus may tooltip; no long-press requirement. Show read never changes ordering. Default relative; optional relative-vs-absolute setting later.

## OQ-18 — PWA share target for Add feed

**Proposed for later:** Register installed PWA as share target so sharing URL from browser opens Add feed with address prefilled. Add feed Post-Version 0 (OQ-09); stays later Post-Version 0 decision, not Version 0.

## OQ-19 — Automatic tagging controls (deferred with tags)

**Deferred:** Tags removed initial design (OQ-08). Automatic-vs-manual tagging, correction/editing, provenance, rule/tag settings part of future OQ-44 direction, not first release.

## OQ-20 — Feed management and categories

**Proposed:** Add feed/feed management incl. categories deferred Post-Version 0 (OQ-09). Category picker removed from deferred quick path. Version 0 no category navigation/feed browser/editing/unsubscribing. Confirm Post-Version 0 category/feed-management scope later.

## OQ-21 — Onboarding: optional First X per feed choice (resolved)

**Decision (deferred with onboarding Post-Version 0):** No content-limit question in onboarding. When onboarding/Add feed ship Post-Version 0, S-18 stays confirmation + Start reading; **How much from each feed?** lives Feed controls (S-19), global default All (OQ-26).

## OQ-22 — Gesture hint placement (resolved)

**Decision:** No gesture hint on S-18 (deferred Post-Version 0), no Welcome principle strip. Single quiet dismissible inline hint on first populated card list: *"Swipe left to dismiss, right to read later — or use the buttons and card menu."* Once per account, never modal, recallable Help. Existing readers with feeds see it only first populated list if not shown. Remains Version 0 behavior.

## OQ-23 — OPML import in onboarding (resolved: deferred to Post-Version 0)

**Decision:** OPML import deferred **Post-Version 0, if ever**. Version 0 no **Import feeds** on Welcome/empty Feed; no OPML backend requirement. Import-flow specs remain deferred design notes only.

## OQ-24 — Welcome exit wording (resolved)

**Decision (deferred with onboarding Post-Version 0):** Welcome exit link **"Skip for now"**; marks onboarding skipped, lands empty Feed; never auto-shows again; no nagging. Version 0 no Welcome; goes straight Feed/no-sources empty state.

## OQ-25 — Label: "Show read" vs "Only unread" (resolved)

**Decision:** Keep single control labelled **Show read**. Off hides finished/read and keeps unread/in-progress; on shows read dimmed + Read marker. Retire "Only unread" (in-progress remains visible when off). Helper: *"Off hides finished articles. Unread and in-progress articles stay visible."*

## OQ-26 — Default for First X per feed (resolved for Version 0)

**Decision:** Version 0 global default **All (no limit)**; nothing hidden without explicit choice. First X set in Feed controls (OQ-21). **Post-Version 0 investigation:** whether Feed controls/Source view visible/discoverable enough for high-volume readers; revisit default only if evidence shows control not found and firehose persists.

## OQ-27 — First X presets and scope (resolved)

**Decision:** Presets **All / First 1 / First 3 / First 5 / First 10 / Custom**, Custom whole **1–100** (no zero; All clearer above 100). Applies **Feed only**, after Dismissed/Read later/Show read. Later/Favourites/Dismissed/Source view show all eligible without cap. Per-source overrides same presets/custom.

## OQ-28 — Include in Feed semantics (resolved)

**Decision:** Per-source Include in Feed on default; off excludes source from **main Feed only**. Source remains subscribed/visible in Feed controls → Your sources and Source view; starred still Favourites; deferred still Later. No unsubscribe/mute/mark read/hide state changes. All sources off → empty Feed + **Open Feed controls**. Unsubscribe/mute separate later controls.

## OQ-29 — Limit recalculation timing (resolved)

**Decision:** First X applies initial Feed load + explicit refresh. Dismissing/deferring/finishing does **not** pull next capped card during same session; list calm. Opening/in-progress doesn't remove card from Feed. Next explicit refresh recomputes window. Changing limit updates Feed when sheet closes with brief "Feed limit updated". No immediate backfill.

## OQ-30 — Source view entry, defaults, and access (resolved)

**Decision (kept for now; revisit if better entry emerges):** Tap source name/favicon on card opens Source view; rest of card opens Reader. Also Feed controls → Your sources (Source controls → Open source view); overflow/accessible action can offer. Shows all non-dismissed eligible source cards newest-first, **no First X cap**, **Show read default off** (unread/in-progress stay; toggle available). Quiet inline notes limits ("Feed shows the newest 5 from this source. You're seeing everything here." + Change) and exclusions ("Not included in Feed" + Include). Back returns origin/scroll.

## OQ-31 — Feed controls surface in the top bar (resolved)

**Decision:** Top bars:
- **Feed:** title · Refresh · Show read · Feed controls (sliders) · Account. No Add feed `+`.
- **Later/Favourites:** title · Show read · Feed controls · Account. No Refresh/Add feed.
- **Dismissed:** Back · title Dismissed · Show read · Account. No Refresh/Feed controls/Add feed. Entry: Account menu → Dismissed articles.
- **Source view:** Back · source name · Refresh · Show read · Source controls.
Feed controls sheet: Reading (Show read), Each feed (First X), Your sources, Reset presentation settings. No **Add a feed** row Version 0 (Add feed Post-Version 0, OQ-09). Sliders accessible labels/tooltips; no FAB/top-bar overflow.

## OQ-32 — Future content-control priorities

**Directions proposed [Content controls](experience/content-controls.md):** Tier 2 feed-derived direct filtering/faceted per-feed rules from feed data (authors, feed categories/tags, recurring title phrases, link domains, length, cadence) with plain-language rules/previews/suggestions — no raw query syntax; Tier 3 subscription levels (batching/digest, quiet, important-only, bookmark-only), mute updates. OQ-09 adds feed-derived direct filtering to Post-Version 0 feed-add/content-control work. Choose next after first release review.

## OQ-33 — Preferences storage and FreshRSS extension (resolved)

**Decision:** **Version 0** no required FreshRSS extension; preferences local per user device, durable; Account shows quiet *"Preferences are saved on this device."* when device-local; no badge/banner/onboarding warning; normal error feedback on save failure.

**Post-Version 0** optional FreshRSS extension for server-side sync. Design preferences sync-capable now: when extension active (or server-side backend), preferences sync server-side per user, no noisy badge, omit device-local note.

**Migration path (Version 0 local → Post-Version 0 server):**
- Server has no preferences for user → migrate local prefs atomically to server; keep local cache; remove device-local note (no "synced" badge).
- Server has prefs and local has no customizations → adopt server prefs (new device doesn't overwrite account settings).
- Both server/local customized and differ → do not silently overwrite; one-time calm Account/Settings choice **Use settings from this device** or **Use account settings** with short difference summary.
- Migration fails offline/error → keep local prefs untouched, keep *"Preferences are saved on this device."*, quiet explanation + **Try again**; retry later; no silent loss.
- While active: server per-user source of truth; all existing preference keys migrate; changes sync across devices; local cache offline; migration idempotent/per-user.
- Extension removed/disabled → keep last-synced local copy per user, revert device-local note, edits stay local; extension returns → reconcile same rules (one-time choice only on real conflict).
- Sign-out → local cache/prefs clear per user; extension active sign-in pulls server prefs; no cross-user leakage.
- No notifications/badges/counts during migration.

## OQ-34 — Sign-in and user switching for future local/self-hosted backends

**Direction:** Every backend has users from start; sign-in/user-switching UX for future fully local and fully self-hosted backends designed when those backends in scope; no FreshRSS auth assumptions in app.

## OQ-35 — Accent roles, colours, and frequency (resolved)

**Decision:** Adopt both sparse functional accents: **Caution** destructive/errors/warnings (Reset presentation settings, sign-out confirmation, future destructive confirmations, refresh-failure banner) and **Attention** rare flow nudge/transient emphasis (Post-Version 0 onboarding primary action, one-time hint, "New articles"). Small elements only (icon/label/hairline/soft tint), never large surfaces/body text; max one accented element/screen; always paired with text/icon/shape. Muted clay (Caution)/ochre (Attention) provisional; exact values must pass AA contrast (4.5:1 text/3:1 UI) + calmness validation before locking. No routine chrome/links/large surfaces.

## OQ-36 — Article content typeface direction (resolved)

**Decision:** Sans-serif UI chrome; article titles/body default distinct **serif-direction** reading face (as mocks). Reading settings offer serif/sans/accessibility choices with live preview. Final faces chosen/tested later mobile light/dark. Legibility guaranteed by measure/size/leading/spacing/contrast/no light/ultralight weights, not serif-vs-sans category (research inconclusive).

## OQ-37 — Appearance setting placement and behaviour (resolved)

**Decision:** **Appearance: System / Light / Dark** in Account/Settings. **System** default follows OS live; Light/Dark override per user (local Version 0; sync-capable/Post-Version 0 extension). No onboarding theme question. Calm theme changes (short crossfade/instant reduced motion), apply before first paint, update status bar/PWA theme colour.

## OQ-38 — Refresh control accessibility and status feedback (resolved)

**Decision:** Refresh manual/explicit only, available only where new items arrive: **Feed** and **Source view**. Later/Favourites/Dismissed no refresh.
- Visible top-bar **Refresh** control "Refresh articles" (desktop tooltip/label) + desktop `r` shortcut; pull-to-refresh optional; contextual empty-state Refresh retained.
- While refreshing: cards stay, control busy, polite live "Refreshing…". New cards at top settle calmly; if scrolled away keep position + text-only "New articles" pill (no count) scrolls top; zero-result transient "Up to date"; errors "Couldn't refresh. Showing saved articles." + Try again.
- No freshness cue/timestamp/auto-refresh/infinite list reset; Holiday/offline reconnect does not auto-fetch.

## OQ-39 — Read later and reading progress model (resolved)

**Decision:** Explicit Later queue (bottom-nav tab; **Read later** + **In progress** sections; no duplicates/counts/Refresh) + three-state reading unread/in progress/read with quiet progress/resume. Track reading position only once article in progress; no percentages/numbers; later settings/visual progress/word-count metadata options toggled as defined (READ-06/OQ-36 etc). Reading progress deterministic personal state only; never recommendations/ranking/notifications/engagement. Full details requirements READ/LATER and interaction/content docs.

## OQ-40 — Curated starter feed list (resolved: Post-Version 0 direction)

**Decision:** Post-Version 0 exploration (not Version 0): optional editorial (not algorithmic), non-personalised, no counts/popularity numbers, no ads/paid placement/tracking, broad neutral categories, periodic review of broken feeds. Entry inside Add feed/Your sources; URL entry always available; onboarding stays minimal. Exact curation/sourcing/frequency/ship-with-app-vs-backend Post-Version 0 research.

## OQ-41 — Feed health and reading-quality features (resolved: Post-Version 0 exploration bucket)

**Decision:** Post-Version 0 exploration bucket; nothing committed Version 0/no order:
- Feed health/broken-feed quiet status in Your sources/Source controls; manual retry via Refresh; no notifications/alerts.
- Highlights/notes with export (no social/popular-highlight layer).
- Search within articles/across saved/Later/Favourites; user-initiated; no search analytics.
- Full-text extraction (advanced feed/content option).
- Tables/faster-reading/other reading-quality candidates exploratory.
**Guardrails:** all user-initiated/calm; no alerts/ranking/progress-based recommendations. Version 0 already includes reading typography/layout settings, word count/read time, immersive mode, outline/Contents, footnote handling, reading-position memory.

## OQ-42 — Reading-start and finish detection calibration (important validation)

**Context:** Three-state model relies on start/finish detection; must feel predictable/trustworthy, not hidden rule. Current: in-progress after first meaningful scroll (~one viewport), not open/timer; open/leave top stays unread/no progress; end or content fitting marks read; manual Mark read/unread overrides; Mark unread clears progress; no percentages/timers/time tracking/hidden monitoring.

**Validation needed:** usability tests start detection, resume accuracy, completion detection, comprehension of In progress; keyboard/screen-reader/reduced-motion users. Edge cases: very short/long posts, images/fonts/layout shifts, footnotes/endnotes, tables/code, text-size/width changes, restored scroll (programmatic not false finish/start), keyboard/assistive scrolling, offline, reduced motion. One-viewport value tunable; principle not.

**Proposed validation criteria:** open/close top → unread/no progress; small accidental scroll below threshold no unexpected in-progress (tune); meaningful scroll → in progress/line/Later In progress/stays Feed; reopen in-progress restores without premature read; end → read; short fit → read; manual works; layout shifts/images/footnotes no false completion; keyboard/screen-reader predictable.

**Data basis (open; store signals separately):** store reading signals separate from detection heuristic so heuristic amended without losing state: e.g. last opened/read timestamp, first opened timestamp, progress position/tracker + update time, current state, completion/manual-override source; add signals after validation. Per-user reading-state data used only for resume, ordering (In progress most recently read first), detection; never engagement analytics/recommendations/notifications/behavioural profiling. OQ-42 stays open until validated.

## OQ-43 — Link-only feeds (resolved: Post-Version 0 exploration only)

**Decision:** Link-only feeds Post-Version 0 exploration only. Version 0 does not handle differently — no special card/Reader treatment/extraction/link-only fallback. Keep word count/read time rule (show only when content available; never guess). Post-Version 0 can revisit presentation, external-link reading state, optional extraction, aggregator/multi-link posts.

## OQ-44 — Tags direction (resolved: Post-Version 0 research-first exploration)

**Decision:** Tags/auto-tagging remain removed Version 0 (OQ-08) and sit Post-Version 0 research-first exploration. No tag UI/partial auto-tagging until research-backed presentation/editing model approved; keep research on tag confusion/bias/provenance/cross-feed semantics as starting point.

**Future research questions:** Is auto-tagging valuable enough? How present on cards/Reader? Automatic/manual/both; can readers add/remove/correct? Provenance/accuracy/bias/cross-feed semantics? Evidence for presentation/editing model?

---

## Summary of assumptions waiting on confirmation

All previous assumptions resolved except **OQ-42** (open validation). Resolved decisions are recorded in the OQ entries above; remaining open items: **OQ-18, OQ-19, OQ-20, OQ-32, OQ-34, OQ-42**.
