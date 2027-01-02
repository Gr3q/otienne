# Content controls

> **Direction:** reader choice over shown content; nothing hidden silently; nothing deleted except deliberate dismissal; every state change recoverable/reversible.

Evidence: [experience research](research/README.md#triage-content-controls-tags-and-gestures).

State and reader-app preferences per-user durable; in Version 0 preferences stay local per user on device; cross-device preference sync is a deferred target ([Backend](../foundations/technical/design/backend.md)).

---

## Control model & precedence

Six layers determine each list: **Dismissed** (permanent hiding every active list), **Read later** (explicit later queue; Feed excluded only), **Include in Feed** (per source; Feed only), **Show read** (per list; unread/in-progress stay), **Newest per feed limit** (caps source's Feed contribution), **Starred/Source views/Later sections** (libraries/focused lists independent of Feed).

### Precedence rules

| Layer | Feed | Later | Favourites | Dismissed | Source view | Mutates article state? |
| --- | --- | --- | --- | --- | --- | --- |
| Dismissed | excluded | excluded | excluded | **shown** | excluded | yes (dismiss/restore) |
| Read later = yes | excluded | **Read later section** | unchanged | unchanged | unchanged | yes (read later toggle) |
| Include in Feed = off | excluded | unchanged | unchanged | unchanged | unchanged | no |
| Show read = off | read hidden; unread/in-progress stay | read hidden; unread/in-progress stay | read hidden per page default | read hidden per default | read hidden; unread/in-progress stay | no |
| Newest per feed limit | applies | no | no | no | no | **no** |
| Starred | no Feed effect | no | membership | star shown | no | yes (star toggle) |
| Reading state/progress | in-progress stays visible; finished only hidden by Show read | drives In progress/progress bar | unchanged | shown | unchanged | yes (deterministic state) |

**Global rule:** Dismissed always wins; excluded from Feed/Later/Favourites/Source; shown only Dismissed.

**No count rule:** no unread counts, hidden-item counts, or progress percentages in controls/copy/helper/toast/accessibility names. Plain setting values ("First 5", "Default (All)") allowed. Describe setting/where omitted items are ("Older articles stay unread and are available in the source view"), never "12 hidden"/"24 unread"/"40% read".

---

## Control catalog

| Control | Scope | Options & default | Applies | Release |
| --- | --- | --- | --- | --- |
| **Dismiss/Restore** | Article | Dismiss/Restore | Active lists vs Dismissed | P0 |
| **Read later/Remove from Later** | Article | Deferred/not | Later → Read later; Feed excluded only; bookmark/menu/right swipe | P0 |
| **Star/Unstar** | Article | Starred/not | Favourites; visible button/menu; no default swipe | P0 |
| **Show read** | Per list | On/off; defaults Feed off, Source off; Later/Favourites/Dismissed on | List pages | P0 |
| **First X per feed** | Global + per source | **All** default; First 1/3/5/10/Custom 1–100; per-source Use default/All/number | Feed only | P0 |
| **Include in Feed** | Per source | On default; off excludes Feed only | Feed only | P0 |
| **Feed controls** | Central sheet | Reading, Each feed, Your sources, Reset presentation | All | P0 |
| **Source controls** | Per source | Include, First X override, Open source view; Post-Version 0 Mute/Unsubscribe | Per source | P0 |
| **Source view** | Per source | One source, all non-dismissed eligible, no cap | Access capped/excluded | P0 |
| **Direct feed filtering/rules** | Source/cross-source | Feed-derived options, plain-language rules, preview, suggestions | Post-Version 0 | P1 |
| **Subscription levels/batching** | Per source | Show all/latest N/digest/important-only/quiet/bookmark-only | Future | P2 |

---

## Detailed behavior

### Show read
Single top-bar filter; off hides finished/read, keeps **unread/in-progress** (progress line stays); on shows read dimmed + Read marker; label "Only unread" retired. Defaults above. Toggle immediate/no reload; anchors scroll nearest remaining card; never changes reading state; never shows dismissed outside Dismissed; per-page persisted locally per user. Empty after toggle → calm state with Show read action.

### First X per feed
At most **X** eligible non-dismissed non-deferred articles per source in Feed; eligibility after Dismissed/Read later/Show read: Show read off → newest X unread/in-progress eligible; on → newest X eligible regardless reading state; Feed merges included sources newest-first. Per-source cap; e.g. A First 5, B All, C First 3 → 5+all+3 merged.
**No state change:** beyond-cap items stay unread/in-progress; available Source view (all eligible no cap), Favourites if starred, controls. **No omitted counts.** **Recompute:** initial Feed load + explicit refresh only; dismiss/defer/finish does not pull next capped item in same session; opening/in-progress doesn't remove card; next explicit refresh recomputes; changing limit updates Feed on sheet close with brief "Feed limit updated". Default **All**; Post-Version 0 onboarding doesn't ask (Version 0 none); change in Feed controls. Presets All/First 1/3/5/10/Custom whole 1–100 (no 0; All above 100); invalid/empty inline help/no save. Per-source override inherits (`Use default (<value>)`) or All/number; Reset restores inheritance. Never applies Later/Favourites/Dismissed/Source view.

Examples: All default → all eligible filtered; First 5 on A (12 unread/in-progress)+B(2) → 5 A +2 B; Show read on First 5 → 5 newest non-dismissed/non-deferred regardless reading; C override All while global First 5 → C all; D Include off → none Feed, still controls/Source/Favourites if starred/Later if deferred; dismiss/read one of 5 → 4 shown, 6th arrives only next explicit refresh.

### Include in Feed (per source)
On default. Off excludes main Feed only; source stays subscribed/updates and accessible via Your sources, Source view, Favourites if starred, Later if deferred; doesn't unsubscribe/mute/mark read; Unsubscribe/Mute later controls with confirmations. All included off → Feed empty "No sources are included in Feed" + **Open Feed controls**. Toggling back on includes eligible items when controls close (explicit action), respecting Show read/First X; reopening app doesn't recompute.

### Source view & Source controls
**Source view (S-21):** pushed list, opened by source name/favicon on card (name/favicon region; elsewhere opens Reader) or Feed controls → Your sources row. Header Back, source name, Refresh, Show read, Source controls sliders. Content non-dismissed newest-first, no First X cap, Show read default off; same cards/actions. Excluded note *"Not included in Feed"* + Include/Source controls. Active limit note *"Feed shows the newest 5 from this source. You're seeing everything here."* + Change (setting value, no hidden count). Back returns previous screen/scroll.

**Source controls (S-20):** bottom sheet mobile/dialog desktop; source name + close; **Include in Feed** switch default on + helper *"When off, this source's articles won't appear in Feed. They stay available in Favourites, Later, and Source view."*; **Newest per feed** selector `Use global default (<value>)`/All/First 1/3/5/10/Custom + helper *"Applies to Feed only. Older articles stay unread and are always available here."* + validation as First X; **Open source view** row; Post-Version 0 Mute/Unsubscribe (confirm); no counts.

### Feed controls (S-19)
Entry: sliders icon in top bar of Feed/Later/Favourites (Source view own controls). Sheet/dialog:
- Header **Feed controls** + close.
- **Reading:** **Show read** row mirroring top bar + helper *"Off hides finished articles. Unread and in-progress articles stay visible."*
- **Each feed:** **Newest per feed** current value (`All`/`First 5`…) + chevron; single-choice list All/First 1/3/5/10/Custom descriptions; apply immediate; Custom numeric inline + error. Helper *"Limits how many of the newest eligible articles each source adds to Feed. Older articles stay unread and are always available from the source."*
- **Your sources:** search *"Find a source"* when long (~>8); rows source name + summary (`First 5 · Included`/`All · Included`/`Not in Feed`/`Default (All)`); tap opens S-20 with option open Source view; no sources shows **"No sources yet."** (no Add a feed row Version 0).
- **Reset presentation settings** text action: confirm *"Reset Feed controls?"* / *"Sources will be included again, and per-source and newest-per-feed limits return to All. Dismissed articles, read later, stars, reading state, and progress won't change."* [Cancel] [Reset].
- No counts. Limit selection closes selector; on sheet close Feed updates + optional toast "Feed limit updated" (no Undo needed).

### Interaction with other features
- **Dismiss:** removes from all active lists immediately incl. Later/capped; no count; Restore returns Feed next explicit refresh if eligible (included/not deferred/Show read/open/within cap), Later if deferred, Favourites if starred; capped is not error.
- **Read later:** independent; Feed removed only, Later Read later, Source/Favourites preserved; removing returns Feed next explicit refresh if eligible; other states unchanged.
- **Star:** independent; capped article starrable from Source/Favourites; appears Favourites regardless cap/include/defer; dismissed starred hidden Favourites until restore.
- **Reading state/progress:** opening → in progress; in-progress stays Feed; read stays until refresh; no cap backfill; progress never affects ordering/caps.
- **Source view:** all non-dismissed eligible no cap regardless Include; safety net makes caps safe.
- **Search:** lexical/semantic search not first release; future saved views/rules; not needed for caps because Source view covers access.

---

## Microcopy proposals

| Context | Copy |
| --- | --- |
| Feed controls entry/title | "Feed controls" |
| Reading title/helper | "Reading"; "Off hides finished articles. Unread and in-progress articles stay visible." |
| Each feed title / label | "Each feed"; "Newest per feed" |
| Newest helper | "Limits how many of the newest eligible articles each source adds to Feed. Older articles stay unread and are always available from the source." |
| Limit options | "All — Show every article from each source"; "First 1 — The newest article from each source"; "First 3"; "First 5"; "First 10"; "Custom…" |
| Custom label/error | "Articles per source"; "Enter a whole number from 1 to 100, or choose All." |
| Your sources/search | "Your sources"; placeholder "Find a source" |
| Source row summary | "First 5 · Included" / "All · Included" / "Not in Feed" / "Default (First 5)" |
| Source controls | "Include in Feed"; "When off, this source's articles won't appear in Feed. They stay available in Favourites, Later, and Source view."; "Newest per feed"; "Use default (First 5)"/"Use default (All)"; "Applies to Feed only. Older articles stay unread and are always available here."; "Open source view" |
| Source notes | "Feed shows the newest 5 from this source. You're seeing everything here."; "Not included in Feed" |
| Reset | "Reset presentation settings"; title "Reset Feed controls?"; body "Sources will be included again, and per-source and newest-per-feed limits return to All. Dismissed articles, read later, stars, reading state, and progress won't change." |
| Toast | "Feed limit updated" |
| Later | "Read later" / "In progress"; empty "Nothing in Later yet" / "Open an article to start it, or swipe right on a card to save it for later." |
| No included sources | "No sources are included in Feed" / "Turn a source back on in Feed controls to see its articles here." |

---

## Accessibility & feedback

Controls reachable via top-bar sheet accessible label "Feed controls"; traps/returns focus. Show read switch/checkbox state announced + helper; same state in top bar/sheet. Limit selectors single-choice radios keyboard operable; custom field inputmode numeric, validation linked/announced, valid saved on confirm/Done. Source rows buttons with name+summary; search labelled; no counts in accessible names. Immediate feedback; no modal for non-destructive changes; Reset confirmed. Limit changes preserve focus/scroll anchor; reduced motion honored.

---

## Future content-control directions (Post-Version 0 — not first release)

### Tier 2 — Feed-derived direct filtering and faceted rules
- **Direct feed filtering (Post-Version 0, /CUR-12):** inspect each source's own items for concrete options (authors, feed categories/tags, recurring title phrases, link domains, length/read time, media types, cadence); present plain-language per-source rules, not raw FreshRSS query syntax (`author:`/`intitle:`/`intext:`). Preview matches on sample/current items; transparent rules shown on cards/Source view, easy edit/delete.
- **Guardrails:** explicit reader creation only, never auto-created/learned silently; apply only on explicit refresh (no background fetch); reading progress never used to hide/rank/nudge; filtered-out items never silently marked read or populated into Dismissed; filtered semantics/actions designed Post-Version 0 (e.g. hide from Feed only while Source view access remains); transparent suggestions from repeated actions only on explicit acceptance.
- Cross-feed rules/community packs can build on same model; tags deferred.

### Tier 3 — Subscription levels (from the reference article)
Per-source "how this source participates": Show everything (default); Newest N per feed (First X); Batched/digest; Only best/important (algorithmic/filtered; opt-in/transparent); Quiet/secondary tab; Bookmark only/muted. Separate flows if pursued; First X/Include are first steps.

---

## Requirements & traceability

Ids in [Requirements](../requirements.md) **CUR-01–CUR-13**. Primary screens S-19 Feed controls, S-20 Source controls, S-21 Source view; mocks M-21, M-22, M-23; journey step mocks M-80–M-85. Related flows F-18, F-19. Open questions in [Decisions](../decisions.md).
