# Roadmap versions

Versions are ordering buckets, not dates or commitments. **Version 0** is the initial app with the approved features. **Post-Version 0** holds all deferred work for now; items may move to later versions as priorities become clearer. There is no fixed roadmap beyond Post-Version 0, and Version 0 is the current implementation scope.

---

## Version 0 — initial app (approved features)

- **Sign-in and session:** backend/SSO sign-in, session expiry, sign-out, offline launch with cached session, per-user state (AUTH).
- **First launch:** Version 0 has no first-run onboarding or Add feed flow; accounts open directly to Feed. A reader with no sources sees the calm **"No sources yet"** empty Feed state (Refresh / Feed controls). One dismissible first-populated-list gesture hint appears when cards are first visible; Help lives in Account (ONB-06, ONB-09, ONB-10).
- **Feed and reading states:** newest-first card list, no unread counts, explicit manual refresh (Feed and Source view), exact restore, three reading states (unread → in progress → read), quiet progress line and resume, Show read per list with each list's own default (FEED, READ, OQ-02, OQ-39).
- **Card and list actions:** visible star/Favourites, right swipe Read later / Remove from Later, left swipe Dismiss / Restore on Dismissed, Undo, Dismissed page restore, independent states, word count and estimated reading time (FEED, GEST, DIS, FAV, READ).
- **Later:** bottom-nav tab with **Read later** and **In progress** sections; no counts; no Refresh (LATER).
- **Reader:** three-state reading, resume position, Read later bookmark, Star, More; outline/Contents when headings exist; footnote/endnote handling; immersive tap-to-toggle controls; reading settings from Account with live preview (presets, text size, line spacing, page width, accessible typeface option, progress visibility); word count/read time; offline cached reading (READ, OQ-39, OQ-42 validation).
- **Content controls:** First X per feed (global + per-source overrides, default All), Include in Feed, Feed controls, Source controls/view, Reset presentation settings (CUR).
- **No Add feed in Version 0:** sources are expected to exist on the chosen backend; Add feed (quick + advanced) and onboarding are Post-Version 0 (OQ-09 resolved).
- **Accessibility, platform, privacy:** WCAG AA contrast, keyboard/screen-reader coverage, 44px targets, reduced motion, installable PWA shell, offline cache and queued actions; privacy by design (no tracking, no ads, no engagement optimisation); no notifications; no automatic refresh (A11Y, PLAT, FEED-10/11).
- **Preferences storage:** per-user durable preferences stored locally on the device in Version 0 (FreshRSS without the optional extension); quiet *"Preferences are saved on this device."* note in Account/Settings.

### Pending scope before Version 0 is final

- **Swipe mapping and refresh placement** — current choices carry validation notes (OQ-03, OQ-38, OQ-42).

Not in Version 0: **tags** and auto-tagging (removed from initial design; OQ-44).

---

## Post-Version 0 — deferred work for now

All items below are deferred; they may move to later versions and are not ordered by priority yet.

- **Tags and auto-tagging direction (research-first)** — OQ-44 resolved: Post-Version 0 research-first exploration only; no tag chips, Tag views, Tags sheet, tag editing, or partial auto-tagging until a research-backed presentation/editing direction is approved.
- **Highlights and notes with export** — deferred reading knowledge feature; no social or popular-highlight layer.
- **Search** — within articles and across saved/Later/Favourites items.
- **Read aloud / TTS, dictionary/translation, and other ebook-reader candidates** — exploratory only; not committed.
- **Optional FreshRSS extension for server-side preference sync + migration** — OQ-33 resolved for Post-Version 0; migrate Version 0 local preferences with conflict choice/fallback rules, omit the device-local note when active, no noisy badge.
- **OPML import (if ever implemented)** — OQ-23 resolved; no Version 0 Import feeds button or backend requirement.
- **Curated starter feed list** — OQ-40 resolved as Post-Version 0 exploration: optional editorial, non-personalised, no counts/ads/tracking, inside Add feed/Your sources; curation details researched in Post-Version 0.
- **Feed health and reading-quality features** — OQ-41 Post-Version 0 exploration bucket: broken-feed status (quiet, manual retry, no alerts), full-text extraction, tables, search-related retention work; user-initiated/calm only, no alerts/ranking/progress recommendations. Reading-position memory/outline/footnotes are already Version 0.
- **Link-only feeds** — OQ-43 Post-Version 0 exploration only; Version 0 does not handle them differently.
- **External Share article action** — OS share sheet / copy link; social feeds, comments, and shared discovery remain non-goals.
- **Add feed quick path + first-run onboarding (OQ-09 resolved):** Add feed entry points, first-run Welcome → first feed → First-feed success (S-10–S-12, S-14, S-17–S-18, F-11, F-17, ADD-01–06, ONB-01–05/08). Deferred designs retained in `docs/use-cases/add-feed/` and `docs/use-cases/onboarding/`. Quick path: URL → preview (title, site, feed address, description, 1–3 recent article titles) → editable name → Add → success; category picker dropped from quick path.
- **Full add-feed/feed-settings coverage** behind More options, editing existing feeds, feed management/unsubscribe, categories (S-13–S-15, ADD-07–10, OQ-20).
- **Direct feed filtering (OQ-09, CUR-12):** extract concrete filtering options from a feed's own items (authors, feed categories/tags, recurring title phrases, link domains, etc.) into plain-language per-source rules with preview — like FreshRSS filter actions but without raw query syntax; explicit, visible, editable, reversible, explicit-refresh only, no silent auto-dismiss.
- **Optional card thumbnails** — future setting only; Version 0 cards stay text-first.
- **Customisable swipe action mapping** (F-16 / UC-17).
- **Richer content controls** — faceted per-feed rules, transparent suggestions, subscription levels/batching, mute updates (CUR-12; tier 2/3 in [Content controls](experience/content-controls.md)).
- **Feed controls/Source view discoverability & First X default revisit** — OQ-26; only if evidence shows the control is not visible enough for high-volume feeds.
