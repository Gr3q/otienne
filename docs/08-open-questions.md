# 08 — Open questions for review

Each item has a current proposal so the docs are internally consistent. Mark decisions inline or respond with the OQ number. Defaults remain as proposed until changed.

---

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

**Proposed:** Opening the Reader marks the article read immediately. Going back keeps the card in place, dimmed with a Read marker, until the next natural list refresh. If Show read is off, it disappears only after that refresh/re-entry — never while the reader is looking at it.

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

## OQ-16 — Refresh behavior and auto-refresh

**Proposed:** Refresh on app open/resume when stale, plus manual pull-to-refresh/top-bar refresh. Never auto-poll while actively reading. If new articles arrive while scrolled down, show a text-only "New articles" pill (no number); tapping scrolls to top and inserts. No numbers ever.

Confirm whether resume auto-refresh is wanted (could feel like a slot machine if too eager) or manual-only. Current docs assume gentle refresh on open/resume when stale + manual.

## OQ-17 — Time display

**Proposed:** Relative times on cards ("2h ago", "Yesterday", "Mon"); exact localised date/time in Reader meta (with full timestamp accessible); Show read doesn't change ordering. Hover/long-press may reveal exact time on desktop/card if easy.

Confirm relative vs absolute preference; some readers prefer always absolute dates. Can offer a small setting later.

## OQ-18 — PWA share target for Add feed

**Proposed for later:** Register the installed PWA as a share target so sharing a URL from the browser lands directly on Add feed with the address prefilled. Not required for first add-feed release. Confirm if you want it earlier.

## OQ-19 — Scope of automatic tagging controls in the app

**Proposed:** First release shows auto-tags and exposes Tag views/index only; no rule editor or tagging settings in the app. Tag quality/taxonomy is managed outside the reader UI (administrator/backend); cross-feed/community tagging is an evolution of the backend with no UI change.

**Questions:** Should readers ever be able to correct a wrong tag or add/remove a tag manually? Should there be a link/hint anywhere that explains tags are automatic? (Current docs keep it implicit and quiet.)

## OQ-20 — Feed management and categories

**Proposed:** Categories are selectable/creatable when adding a feed for FreshRSS compatibility, but the first release does not include a category navigation or feed browser in Calmfeed; feed editing/unsubscribing (S-15) comes later. Confirm this is acceptable or whether category filtering should be in the first release.

---

## Summary of assumptions waiting on confirmation

| # | Assumption currently baked into docs |
| --- | --- |
| OQ-02 | Feed/Tag hide read by default; Favourites/Dismissed show read by default; per-page memory |
| OQ-03 | Left = Dismiss, right = Star; left on Dismissed = Restore |
| OQ-04 | Dismissal hides from Favourites and Tag views too; star/read preserved |
| OQ-06 | Read on open; held in place until natural refresh |
| OQ-08 | Max 2 tag chips on cards; automatic tags only; no manual editing |
| OQ-11 | Dismiss from Reader closes back to list + Undo |
| OQ-12 | Three bottom-nav tabs; Tags sheet + pushed Tag view |
| OQ-13 | Sign-out warns about pending offline changes |
| OQ-15 | Text-first cards without thumbnails; 2-line excerpt |
| OQ-16 | Gentle refresh on open/resume when stale + manual; "New articles" pill has no number |
