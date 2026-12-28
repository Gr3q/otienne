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
| Read later is unread | Under review | Read-it-later research challenges conflation with unread; see OQ-39. |

## OQ-01 — Working title and repo name

Current: **Calmfeed**, repo `~/Projects/calmfeed`. Open to a better name before code or public docs use it.

## OQ-02 — Show read defaults per page

**Proposed:** Show read defaults to **off** on Feed and Tag views, and **on** on Favourites and Dismissed. Each page remembers its own toggle state per reader.

**Alternative:** one shared global toggle for all list pages (simpler, but either hides read favourites by default or includes read articles in Feed by default).

**Why it matters:** Library pages (Favourites/Dismissed) normally should show everything you saved, while Feed is calmer with read articles hidden. Confirm or pick the global alternative.

## OQ-03 — Swipe directions and Dismissed-page contextual action

**Proposed:** Swipe left = Dismiss; swipe right = Star/Unstar. On the Dismissed page, swipe left = **Restore** (same slot, contextual opposite action). RTL mirrors physical directions while keeping the same logical slots.

**Alternative:** swipe left = Star, swipe right = Dismiss; or keep swipe left = Dismiss on Dismissed page as a no-op and only use a Restore button. Current docs assume the proposed version.

## OQ-04 — Dismissed: "never shown" scope and interaction with Favourites

**Proposed:** Dismissal excludes an article from **every** active list including Favourites and all Tag views; the Dismissed page is the only place it appears. Star state and read state are preserved and visible there. Restoring returns it to Feed (if applicable) and Favourites (if starred).

**Check:** Is it correct that dismissing a starred card also removes it from Favourites? Or should starred items be immune to dismissal / remain in Favourites? The docs assume dismissal wins everywhere for a calm "not for me" signal.

## OQ-05 — Naming: Dismissed vs Hidden, Favourites vs Starred

Current reader-facing labels: **Favourites**, **Dismissed**, **Star** (verb), **Dismiss** (verb), **Restore**.

**Alternative:** "Hidden" instead of "Dismissed"; "Starred" instead of "Favourites". "Dismissed" pairs well with "restore"; confirm wording for tabs, snackbars, empty states and account copy.

## OQ-06 — Mark read timing and card disappearance

**Proposed:** Opening the Reader marks the article read immediately. Going back keeps the card in place, dimmed with a Read marker, until the next explicit refresh. If Show read is off, it disappears only after that refresh — never while the reader is looking at it.

**Alternatives:** mark read only after scrolling/reading time; or remove the card immediately on return when Show read is off (more current behavior in some apps, but jarring). Current docs assume immediate mark-on-open + hold-in-place.

## OQ-07 — Favourites page defaults

Covered partly by OQ-02. Additionally: should unstarring on Favourites show an Undo snackbar (proposed yes) and should Favourites show a subtle "Read" marker in metadata (proposed yes)? Confirm.

## OQ-08 — Tag presentation and editing

**Proposed:** Cards show at most two tag chips, no "+N" count; Reader shows all tags; tapping a chip opens a Tag view; Tags sheet lists all tags alphabetically/searchable without counts. No manual tag editing in first release.

**Questions:**
- Is two chips right for mobile density, or should cards show all tags (wrap) / one chip?
- Should readers be able to remove or add tags manually in the first release, or leave tags entirely automatic? (Recommendation: automatic only first; add corrections later.)
- Should tag chips appear on Dismissed cards too? (Current docs say yes, same card layout.)

## OQ-09 — Add feed: what is MVP vs long-term?

**Proposed MVP:** URL entry → discovery (one/many/none/duplicate/error) → preview (title, site, address, description, sample items) → editable name + category grab/create → Add → success. Advanced options documented as S-13 for later parity.

**Questions:**
- Is basic category selection part of the first add-feed release, or should even that be deferred?
- Should the preview include sample article titles? (Proposed yes, 1–3, for confidence.)
- Long-term "More options" section list in S-13: anything missing or too much for the first advanced release?
- Should editing existing feeds share this flow immediately when advanced options ship, or be a later step?

## OQ-10 — Empty state wording

**Proposed Feed empty (Show read off, no unread):**
> **You're all caught up**  
> Nothing new right now. Take a break, or look back at what you've read.
> [Show read] [Add a feed]

Check tone: is "You're all caught up" too close to inbox-zero language? Alternative: "Nothing new right now" as heading, with the rest as body. Pick what feels calmest and least guilt-adjacent.

## OQ-11 — Dismissing from the Reader

**Proposed:** Dismissing from the Reader closes it back to the previous list, removes the card there, and shows the "Dismissed · Undo" snackbar. Undo restores the card without reopening the Reader.

**Alternative:** keep the Reader open with a dismissed indicator, letting the user continue reading; Back removes card on return. Recommendation is current proposal (action completes and returns to the list), but confirm.

## OQ-12 — Navigation model and Tag views

**Proposed:** Bottom nav has exactly Feed / Favourites / Dismissed. Tags is a top-bar sheet and Tag views are pushed pages with a Back arrow. Tag views canvas uses same list shell; bottom nav stays visible (with origin section selected) so the reader can jump away; Back returns to origin.

**Questions:** Should Tags be a fourth bottom-nav destination instead of a sheet? Should Tag views appear as their own history entries when jumping via chip? Confirm mobile nav item budget (3 tabs + top bar icons).

## OQ-13 — Signing out with pending offline changes

**Proposed:** If offline changes are queued, sign-out confirmation reports that pending changes haven't synced and offers **Sign out anyway** (which discards them) or **Keep me signed in** (stay so they can sync later). No silent loss, no forced block.

Confirm exact behavior; OQ-13 is referenced by F-02.

## OQ-14 — Visible pending/rollback behavior offline

**Proposed:** Offline actions apply locally with a subtle pending marker; when back online they sync silently. If a queued action fails to save, the card reverts and an explanatory message with Try again appears. Undo cancels a pending action locally.

Check whether pending markers should be a small icon, reduced opacity, or no marker at all unless something fails. Calmness vs honesty trade-off.

## OQ-15 — Card visuals: thumbnails, excerpts, density

**Proposed:** No thumbnails in the first release — text-first cards with source, time, title, optional 2-line excerpt, tags, star/overflow. Calmer, faster, avoids broken images. Excerpt omitted if feed provides none.

**Questions:** Do you want optional thumbnails later? Is the excerpt desirable by default, or should cards be title + tags only for maximum calm/scan speed? Mock includes excerpts; easy to simplify.

## OQ-16 — Refresh behavior and auto-refresh (resolved)

**Decision:** No automatic content refresh of any kind. Opening or resuming the app restores the same feed exactly as left; only explicit reader refresh fetches new articles. No freshness cue is shown. If an explicit refresh finds new articles while scrolled down, show a text-only "New articles" pill (no number) that scrolls to top; no numbers anywhere. Refresh control, scope, and status feedback are defined in OQ-38.

## OQ-17 — Time display

**Proposed:** Relative times on cards ("2h ago", "Yesterday", "Mon"); exact localised date/time in Reader meta (with full timestamp accessible); Show read doesn't change ordering. Hover/long-press may reveal exact time on desktop/card if easy.

Confirm relative vs absolute preference; some readers prefer always absolute dates. Can offer a small setting later.

## OQ-18 — PWA share target for Add feed

**Proposed for later:** Register the installed PWA as a share target so sharing a URL from the browser lands directly on Add feed with the address prefilled. Not required for first add-feed release. Confirm if you want it earlier.

## OQ-19 — Scope of automatic tagging controls in the app

**Proposed:** First release shows auto-tags and exposes Tag views/index only; no rule editor or tagging settings in the app. Tagging stays automatic; cross-feed/community tagging improves without changing the UI.

**Questions:** Should readers ever be able to correct a wrong tag or add/remove a tag manually? Should there be a link/hint anywhere that explains tags are automatic? (Current docs keep it implicit and quiet.)

## OQ-20 — Feed management and categories

**Proposed:** Categories are selectable/creatable when adding a feed for FreshRSS compatibility, but the first release does not include a category navigation or feed browser in Calmfeed; feed editing/unsubscribing (S-15) comes later. Confirm this is acceptable or whether category filtering should be in the first release.

## OQ-21 — Onboarding: optional First X per feed choice (resolved)

**Decision:** No content-limit question appears in onboarding. First-feed success (S-18) stays confirmation plus Start reading; **How much from each feed?** lives in Feed controls (S-19) and is available when the reader wants it. The global default remains All (OQ-26).

## OQ-22 — Gesture hint placement (resolved)

**Decision:** No gesture hint on S-18 and no Welcome principle strip. A single quiet, dismissible inline hint appears on the first populated card list where cards are visible: *"Swipe left to dismiss, right to star — or use the buttons on every card."* It is shown once per account, never as a modal, and can be re-found in Help. Existing readers with feeds see it only on their first populated list if it has not been shown yet.

## OQ-23 — OPML import in onboarding

**Proposed:** Offer **Import feeds** on Welcome (S-17) and the empty Feed as an optional alternate path (file picker, processing, plain-language success/partial-error states, landing in Feed). Open question: include in first release or treat as later scope? If later, omit the Import feeds button until available.

## OQ-24 — Welcome exit wording

**Proposed:** **"Maybe later"** as the Welcome exit link, a softer alternative to "Skip". Alternative: "Skip for now". Both lead to the empty Feed and mark onboarding skipped; no nagging on return.

## OQ-25 — Label: "Show read" vs "Only unread"

**Proposed:** Keep a single control labelled **Show read** (off = only unread), with helper text in Feed controls clarifying "Off shows only unread articles…". The semantics are the same; the label stays positive about revealing history.

**Alternative:** Label the default state **"Only unread"** (on by default for Feed). Check which is clearer to readers; changing it updates top bars, Feed controls, copy tables, and mocks.

## OQ-26 — Default for First X per feed

**Proposed:** Global default is **All (no limit)** so nothing is hidden without explicit choice. Onboarding optionally offers First 5 / First 10 with Everything preselected.

**Alternative:** Ship with a calm default such as First 5 per feed for everyone; the reader can change it. This hides older unread items from Feed immediately, though they remain in Source view — confirm whether that matches "user choice paramount".

## OQ-27 — First X presets and scope

**Proposed:** Presets All / First 1 / First 3 / First 5 / First 10 / Custom positive whole number (minimum 1; sensible upper bound to validate, no zero). Applies to **Feed only**, after Dismiss and Show read filtering; Tag views, Favourites, Dismissed, and Source views show all eligible items without this cap.

**Questions:** Are these the right presets? Should Tag views also honour per-feed limits, or is Feed-only correct? Should custom have a max (e.g., 50/100)?

## OQ-28 — Include in Feed semantics

**Proposed:** Include in Feed is per source, on by default; off excludes the source from the **main Feed only**. The source remains subscribed and visible in Feed controls, Source view, Tag views, and Favourites (if starred). Unsubscribe and mute are separate later controls. If all sources are off → empty Feed with Open Feed controls. Confirm this separation and that starred items from an excluded source still appear in Favourites.

## OQ-29 — Limit recalculation timing

**Proposed:** First X is applied on initial Feed load and explicit refresh. Dismissing or reading a card does **not** immediately pull in the next capped card from that source during the same session; the list stays calm. The next explicit refresh recomputes the window. Changing the limit setting updates Feed when the sheet closes with a brief "Feed limit updated" toast.

**Alternative:** Backfill immediately as soon as a dismiss/read removes a card from within the cap (more "full", but cards can keep appearing as you triage). Confirm.

## OQ-30 — Source view entry, defaults, and access

**Proposed:** Tapping the source name/favicon on any card opens Source view (the rest of the card opens Reader). Source view can also be opened from Feed controls → Your sources. It shows all non-dismissed eligible cards from that source, newest first, no First X cap, Show read default off (toggle available), and quiet notes when a limit or exclusion applies. Confirm default Show read and entry points.

## OQ-31 — Feed controls surface in the top bar

**Proposed:** Add a sliders icon for **Feed controls** to the list top bar between Show read and Tags. At 390px the row is: title · Show read pill · sliders · tag · + · avatar (fits; See M-21 and updated mocks). The sheet contains Reading, Each feed, Your sources, and Reset. Alternatives: combine Tags under the same sheet, move Add feed into a FAB, or use an overflow for lower-priority icons. Confirm the density.

## OQ-32 — Future content-control priorities

**Directions proposed in [Content controls](experience/content-controls.md):** Tier 2 faceted per-feed rules from feed data with transparent previews and suggestions; Tier 3 subscription levels (batching/digest, quiet, important-only, bookmark-only), mute updates. Which of these should be designed next after the first release is reviewed?

## OQ-33 — Communicating device-only preferences without the FreshRSS extension

**Context:** FreshRSS stores app user preferences server-side only when the optional extension is installed; otherwise preferences stay local per user on the device. OQ-33 is also referenced in the [Backend seam](foundations/technical/seams/backend.md).

**Proposed:** All features keep working without the extension; preferences are stored locally per user on the device. In Account/Settings show a quiet, plain note: *"Preferences are saved on this device."* When the extension is active (or on self-hosted backend), show/sync them server-side with no noisy badge. Confirm whether this needs any indicator at all or should stay silent unless preferences fail to save.

## OQ-34 — Sign-in and user switching for future local/self-hosted backends

**Proposed:** Every backend has users from the start. FreshRSS-first uses SSO (AUTH-01). The sign-in, local user creation/switching, and session UX for the future fully local and fully self-hosted backends will be designed when those backends enter scope; current screens and state remain per-user ready.

## OQ-35 — Accent roles, colours, and frequency

**Context:** Chrome is monochrome. Up to two sparse functional accents are proposed in [Visual design system](foundations/visual/design-system.md): **Caution** (destructive operations, errors/warnings) and **Attention** (a rare nudge in a flow, or a transient emphasis such as "New articles").

**Proposed:** Adopt both roles, applied only to small elements (icon, label, hairline border, soft tint), never large surfaces or body text; at most one accented element per screen; always paired with icon/text/shape. Mocks provisionally use a muted clay for Caution and a muted ochre for Attention (onboarding primary actions, Reset presentation settings, refresh-error banner). Exact hues should be validated for calmness and AA contrast before adoption.

**Questions:** Are both accent roles wanted? Should Caution cover all destructive confirmations only, and Attention be used for onboarding nudges and "New articles" only? What colour research should support the chosen hues?

## OQ-36 — Article content typeface direction

**Proposed:** Sans-serif for all interface text; article titles and reading body use a distinct, highly readable text face (serif direction shown in the mocks), selected and tested for sustained reading. Research does not establish a consistent serif-vs-sans legibility advantage; line length, size, leading, and contrast requirements carry the legibility guarantee (VIS-09–VIS-11). Confirm the serif reading direction; the specific typeface is chosen later and tested in light/dark and at mobile sizes.

## OQ-37 — Appearance setting placement and behaviour

**Proposed:** Add **Appearance: System / Light / Dark** to Account/Settings. System is the default and follows the OS setting live; the reader's override is stored per user and syncs with other preferences when available. No theme question appears during onboarding. Confirm placement and wording.

## OQ-38 — Refresh control accessibility and status feedback (resolved)

**Decision:** Refresh is manual and explicit, available only on lists where new items can arrive: **Feed**, **Tag view**, and **Source view**. Favourites and Dismissed do not offer refresh.

- **Non-gesture path:** a visible **Refresh** control in the list top bar with accessible label "Refresh articles" (desktop shows a tooltip/label), plus the desktop keyboard shortcut `r`. Pull-to-refresh remains an optional touch shortcut, and contextual empty states keep their existing **Refresh** action.
- **While refreshing:** existing cards stay; the control shows a busy state and ignores repeat triggers; a polite live region announces *"Refreshing…"*.
- **Result:** new cards at the top insert calmly; if scrolled away from the top, keep position and show the text-only *"New articles"* pill (no number), which scrolls to top and reveals them. Both are announced. If no new cards arrive, show a transient quiet *"Up to date"* status (visible briefly and announced).
- **Failure:** with cached cards, show the persistent inline banner *"Couldn't refresh. Showing saved articles."* with **Try again**; without cache, show the normal error state. Failures are announced.
- **Action-result feedback vs freshness cue:** transient status shown only as the result of an explicit refresh is feedback and is allowed. Ambient or persistent freshness information — last-updated timestamps, "new since last visit" markers, app-icon dots/badges, or automatic freshness text — is not allowed. Status messages are never stored as list metadata.
- **Placement follow-up:** test the mobile top-bar control with keyboard, screen-reader, and motor-impaired users. If Tag/Source top bars are too dense, move Refresh into a clearly labelled overflow menu with the same keyboard, screen-reader, and status behavior.

## OQ-39 — Read later model

**Context:** Research on read-it-later tools and email triage challenges "read later = unread": deliberate deferral is a save mental model with its own retrieval problems; opening an article accidentally marks it read and removes it from Feed on the next explicit refresh when Show read is off; and First X per feed can hide unread items from Feed. Keeping read later as unread avoids a separate queue and matches evidence that hidden bookmark queues are rarely retrieved.

**Options under discussion:**
- Keep "read later = unread" and add safety nets: a visible **Keep unread** / undo path around accidental opening, clear explanation of First X caps, and an easy **Mark unread** action. Preserves the no-queue ethos.
- Add an explicit **Defer / Read later** state or view. More faithful to deferral research, but adds another queue to maintain and conflicts with the current non-goal.
- Treat **Star / Favourites** as the only save state and make its relationship to reading explicit.

**Decision pending.** Current docs still describe read later = unread.

---

## OQ-40 — Curated starter feed list

**Direction:** Later, offer a curated list of good RSS feeds people can choose from in Add feed/onboarding to reduce the "where do I find feeds?" barrier. Not in the first release. Requires decisions on curation, freshness, categories, and neutrality; URL entry and OPML remain the first-release paths.

---

## Summary of assumptions waiting on confirmation

| # | Assumption currently baked into docs |
| --- | --- |
| OQ-02 | Feed/Tag/Source hide read by default; Favourites/Dismissed show read by default; per-page memory |
| OQ-03 | Left = Dismiss, right = Star; left on Dismissed = Restore |
| OQ-04 | Dismissal hides from Favourites and Tag views too; star/read preserved |
| OQ-06 | Read on open; held in place until explicit refresh |
| OQ-08 | Max 2 tag chips on cards; automatic tags only; no manual editing |
| OQ-11 | Dismiss from Reader closes back to list + Undo |
| OQ-12 | Three bottom-nav tabs; Tags sheet + pushed Tag view |
| OQ-13 | Sign-out warns about pending offline changes |
| OQ-15 | Text-first cards without thumbnails; 2-line excerpt |
| OQ-21 | Resolved: no limit choice in onboarding; First X lives in Feed controls |
| OQ-22 | Resolved: one dismissible inline hint on first populated list; re-find in Help |
| OQ-23 | OPML import offered on Welcome/empty Feed if in scope |
| OQ-24 | Welcome exit says "Maybe later" (alternative "Skip for now") |
| OQ-25 | Single Show read control; "Only unread" = Show read off |
| OQ-26 | First X global default All; explicit choice in onboarding possible |
| OQ-27 | Presets 1/3/5/10/Custom; cap applies Feed only |
| OQ-28 | Include in Feed excludes from Feed only; still in Tags/Favourites/Source |
| OQ-29 | No immediate cap backfill on dismiss/read; recompute on refresh |
| OQ-31 | Sliders icon in top bar opens Feed controls sheet |
| OQ-33 | Preferences without FreshRSS extension are device-local per user; subtle "saved on this device" note in Account/Settings |
| OQ-35 | Two sparse functional accents (Caution, Attention) with provisional muted warm hues; chrome stays monochrome |
| OQ-36 | Sans UI; distinct readable text face (serif direction) for article titles/reading |
| OQ-37 | Appearance: System / Light / Dark in Account/Settings; System default follows OS live |
| OQ-38 | Resolved: Refresh control on Feed/Tag/Source top bars; pull-to-refresh optional; `r` shortcut; status feedback; no refresh on Favourites/Dismissed |
| OQ-39 | Under discussion: read later = unread vs explicit defer state |
| OQ-40 | Later direction: curated starter feed list in Add feed/onboarding |
