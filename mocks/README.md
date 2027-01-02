# UI mocks

Open [`index.html`](index.html) in any browser — it is the directory and legend linking every mock page. Mock pages live with the behaviour they document: each use case owns its frames in `docs/use-cases/<use-case>/mocks.html`, and each journey has `docs/use-cases/<use-case>/journeys/<journey>-mocks.html` with one step frame per step. Component and block state designs live in `docs/foundations/visual/components/mocks.html` (M-95–M-108). Shared styles live in [`mock.css`](mock.css), which begins with a global base reset (border-box, zero default spacing/borders, unstyled headings/lists/controls, base UI sans and line-height) so mocks assume the same reset as the app; no external fonts, scripts, images, CDNs, or build step, so every page opens directly from disk.

Review Version 0 behavior and visual direction. **Post-Version 0 deferred:** M-12–M-15 (Add feed/More options), M-19–M-20 (onboarding), M-51–M-64 and M-75–M-79 (Post-Version 0 journey steps) are retained/marked deferred; Version 0 has no Add feed/onboarding, with no-sources state M-34. **Proposed for OQ-42 validation:** journey step mocks M-140–M-163 (J17–J20) are proposals pending validation, not approved canonical behavior or final UX copy; canonical content-fits-marks-read rules and approved requirements are unchanged. Names, copy, colours, and layout are Version 0 design references; visual direction [`../docs/foundations/visual/design-system.md`](../docs/foundations/visual/design-system.md): light aged-paper tint near white / warm charcoal dark, sparse provisional accents, content-only colour, HSL tokens in `mock.css`. Use **Preview dark theme** on any page; shared local styles cover every frame.

## Mock pages

- Directory/legend: [`index.html`](index.html)
- Use-case pages: `docs/use-cases/<use-case>/mocks.html` (canonical frames M-01–M-34, M-91–M-94, M-109, and M-164–M-168)
- Journey storyboards: `docs/use-cases/<use-case>/journeys/<journey>-mocks.html` (step frames M-35–M-90, M-110–M-163; M-140–M-163 are proposed — pending OQ-42 validation)
- Component state boards: [`docs/foundations/visual/components/mocks.html`](../docs/foundations/visual/components/mocks.html) (M-95–M-108; canonical HTML state designs for UI controls and blocks)

## Use-case mock index

| Mock | Owner page | What it demonstrates |
| --- | --- | --- |
| M-01 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-01) | S-01 redirect sign-in · SSO/OIDC/reverse-proxy handoff; waiting shows Open browser / Cancel; no fields |
| M-92 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-92) | S-01 Connect · fresh unselected Service placeholder, Continue disabled; service help + server address appear when selected |
| M-93 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-93) | S-01 credentials · username + API password; representation-supplied labels/help |
| M-94 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-94) | S-01 credential error · plain error, entered values kept (password masked) |
| M-109 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-109) | S-01 saved accounts · switch between saved accounts, Sign in needed, Add another account, per-account Remove; GReader, FreshRSS (extension), and local rows |
| M-164 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-164) | S-01 Connect · `On this device` selected, all-local help, no server address |
| M-165 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-165) | S-01 credentials · local username-only sign-in (provisional, no password) |
| M-166 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-166) | S-01 Connect · `FreshRSS (extension)` selected, all-server help + server address |
| M-167 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-167) | S-01 unreachable with local network access missing · Allow local network, Try again, Change server |
| M-168 | [UC-01 Connect to a reader and sign in](../docs/use-cases/sign-in/mocks.html#M-168) | S-01 unreachable with local network access blocked · Open settings, Try again, Change server |
| M-91 | [UC-02 Sign out on a shared device](../docs/use-cases/sign-out/mocks.html#M-91) | S-09 Account menu · Switch account, Dismissed articles row at top, Appearance, Reading settings, Help, preference note, Sign out; three-item nav |
| M-02 | [UC-03 Browse the Feed calmly](../docs/use-cases/browse-feed/mocks.html#M-02) | S-03 Feed default · calm newest-first list; Refresh; no unread counts; Show read off; star; three-item nav |
| M-16 | [UC-03 Browse the Feed calmly](../docs/use-cases/browse-feed/mocks.html#M-16) | S-03 Empty · "You're all caught up" when no unread/in-progress; Show read (no Add feed Version 0) |
| M-24 | [UC-03 Browse the Feed calmly](../docs/use-cases/browse-feed/mocks.html#M-24) | S-03 Feed dark theme · warm charcoal, reading states/progress, same monochrome logic |
| M-34 | [UC-03 Browse the Feed calmly](../docs/use-cases/browse-feed/mocks.html#M-34) | S-03 Empty no sources · "No sources yet", Refresh · Feed controls; no Welcome/Add feed (Version 0) |
| M-06 | [UC-04 Show or hide read articles](../docs/use-cases/show-read/mocks.html#M-06) | S-03 Show read on · read muted + Read marker; in-progress progress line |
| M-09 | [UC-05 Read an article](../docs/use-cases/read-article/mocks.html#M-09) | S-06 Reader · reading view; Read later bookmark, Star, More; opening stays unread until first user-driven scroll |
| M-25 | [UC-05 Read an article](../docs/use-cases/read-article/mocks.html#M-25) | S-06 Reader dark theme · reading typography, bookmark/progress, controls on charcoal |
| M-03 | [UC-07 Dismiss a card with a swipe](../docs/use-cases/dismiss-article/mocks.html#M-03) | S-03 Swipe left → **Dismiss** underlay (monochrome icon+label) |
| M-05 | [UC-08 Undo a dismissal immediately](../docs/use-cases/undo-dismissal/mocks.html#M-05) | S-03 After dismiss · card removed + **Dismissed · Undo** |
| M-08 | [UC-09 Browse and restore dismissed articles](../docs/use-cases/dismissed-articles/mocks.html#M-08) | S-05 Dismissed · opened from Account → Dismissed articles; Back; only place dismissed cards; states preserved; Restore/Read later |
| M-07 | [UC-11 Use Favourites](../docs/use-cases/favourites/mocks.html#M-07) | S-04 Favourites · starred non-dismissed; Show read on; unread/in-progress/read visible |
| M-12 | [UC-13 Add a feed quickly](../docs/use-cases/add-feed/mocks.html#M-12) | S-10 Add feed · **Post-Version 0 deferred** address entry |
| M-13 | [UC-13 Add a feed quickly](../docs/use-cases/add-feed/mocks.html#M-13) | S-12 Add feed · **Post-Version 0 deferred** preview sample items/editable name/More options; no category picker |
| M-15 | [UC-13 Add a feed quickly](../docs/use-cases/add-feed/mocks.html#M-15) | S-14 Add feed · **Post-Version 0 deferred** success Done/Add another; no category |
| M-14 | [UC-14 Add a feed with advanced options](../docs/use-cases/add-feed-advanced/mocks.html#M-14) | S-13 More options · **Post-Version 0 deferred** progressive advanced sections/Test access; feed-derived filtering separate Post-Version 0 direction (CUR-12) |
| M-17 | [UC-15 Lose connection while reading](../docs/use-cases/offline-reading/mocks.html#M-17) | S-03 Offline · Offline banner; queued reading/progress/later/star/dismiss |
| M-18 | [UC-16 Session expires mid-task](../docs/use-cases/session-expiry/mocks.html#M-18) | S-02 Session expired · in-place backend sign-in preserving context |
| M-19 | [UC-18 First-run onboarding](../docs/use-cases/onboarding/mocks.html#M-19) | S-17 Onboarding Welcome · **Post-Version 0 deferred** calm Welcome; Add your first feed/Skip for now; no principle strip/Import |
| M-20 | [UC-18 First-run onboarding](../docs/use-cases/onboarding/mocks.html#M-20) | S-18 First-feed success · **Post-Version 0 deferred** confirmation, Start reading, Add another; no hint/limit question |
| M-27 | [UC-18 First-run onboarding](../docs/use-cases/onboarding/mocks.html#M-27) | S-03 First populated list · one-time dismissible gesture hint; recallable Help |
| M-21 | [UC-19 Use controls to shape Feed content](../docs/use-cases/feed-content-controls/mocks.html#M-21) | S-19 Feed controls · Show read, Newest per feed, sources, Reset; no Add a feed row Version 0 |
| M-26 | [UC-19 Use controls to shape Feed content](../docs/use-cases/feed-content-controls/mocks.html#M-26) | S-19 Feed controls dark · Show read helper, sheet/scrim depth, provisional Caution Reset; no Add row |
| M-22 | [UC-20 Find a capped or excluded article via Source view](../docs/use-cases/source-view/mocks.html#M-22) | S-20 Source controls · Include in Feed switch, Newest override, Open source view |
| M-23 | [UC-20 Find a capped or excluded article via Source view](../docs/use-cases/source-view/mocks.html#M-23) | S-21 Source view · all eligible source items no cap; deferred stay; compact top bar |
| M-04 | [UC-22 Read later and reading progress](../docs/use-cases/read-later/mocks.html#M-04) | S-03 Swipe right → **Read later** underlay |
| M-28 | [UC-22 Read later and reading progress](../docs/use-cases/read-later/mocks.html#M-28) | S-23 Later · Read later + In progress sections; three-item nav; no counts/percentages |
| M-29 | [UC-22 Read later and reading progress](../docs/use-cases/read-later/mocks.html#M-29) | S-06 Reader progress · in-progress resume, quiet progress line, bookmark, star, More |
| M-30 | [UC-22 Read later and reading progress](../docs/use-cases/read-later/mocks.html#M-30) | S-03 Feed in progress · in-progress card with quiet line; finished hidden Show read off |
| M-31 | [UC-23 Reading settings and long articles](../docs/use-cases/reading-display/mocks.html#M-31) | S-03 Card reading metadata · compact reading time + word count when content available |
| M-32 | [UC-23 Reading settings and long articles](../docs/use-cases/reading-display/mocks.html#M-32) | S-24 Reading settings · live preview, presets, typography/spacing/width, accessible font, progress toggle, immersive |
| M-33 | [UC-23 Reading settings and long articles](../docs/use-cases/reading-display/mocks.html#M-33) | S-06 Reader Contents · Contents/outline sheet for long articles; no counts |

## Journey step mock index

| Mock | Journey storyboard | Step |
| --- | --- | --- |
| M-35 | [J1 Maya's morning coffee (the daily calm read)](../docs/use-cases/browse-feed/journeys/daily-calm-read-mocks.html#M-35) | Step 1 — Open — restored Feed with quiet progress |
| M-36 | [J1 Maya's morning coffee (the daily calm read)](../docs/use-cases/browse-feed/journeys/daily-calm-read-mocks.html#M-36) | Step 2 — Scan — newest-first cards with reading metadata |
| M-37 | [J1 Maya's morning coffee (the daily calm read)](../docs/use-cases/browse-feed/journeys/daily-calm-read-mocks.html#M-37) | Step 3 — Decide — Reader progress after first user-driven scroll |
| M-38 | [J1 Maya's morning coffee (the daily calm read)](../docs/use-cases/browse-feed/journeys/daily-calm-read-mocks.html#M-38) | Step 4 — Dismiss — swipe-left Dismiss underlay |
| M-39 | [J1 Maya's morning coffee (the daily calm read)](../docs/use-cases/browse-feed/journeys/daily-calm-read-mocks.html#M-39) | Step 5 — Save — swipe-right Read later underlay |
| M-40 | [J1 Maya's morning coffee (the daily calm read)](../docs/use-cases/browse-feed/journeys/daily-calm-read-mocks.html#M-40) | Step 6 — Wrap up — quiet end of list |
| M-41 | [J1 Maya's morning coffee (the daily calm read)](../docs/use-cases/browse-feed/journeys/daily-calm-read-mocks.html#M-41) | Step 7 — Return later — Later Read later with progress |
| M-42 | [J2 Sam returns after two weeks away](../docs/use-cases/browse-feed/journeys/return-after-break-mocks.html#M-42) | Step 1 — Open — no badge or count; recent cards |
| M-43 | [J2 Sam returns after two weeks away](../docs/use-cases/browse-feed/journeys/return-after-break-mocks.html#M-43) | Step 2 — Scroll older — calm older unread cards |
| M-44 | [J2 Sam returns after two weeks away](../docs/use-cases/browse-feed/journeys/return-after-break-mocks.html#M-44) | Step 3 — Triage — progress, dismiss Undo, read later |
| M-45 | [J2 Sam returns after two weeks away](../docs/use-cases/browse-feed/journeys/return-after-break-mocks.html#M-45) | Step 4 — Dismissed record — Dismissed page and Restore |
| M-46 | [J2 Sam returns after two weeks away](../docs/use-cases/browse-feed/journeys/return-after-break-mocks.html#M-46) | Step 5 — Close — Later Read later and In progress |
| M-47 | [J3 Maya dismisses something by mistake](../docs/use-cases/dismiss-article/journeys/mistake-and-recovery-mocks.html#M-47) | Step 1 — Slip — dismiss with Undo |
| M-48 | [J3 Maya dismisses something by mistake](../docs/use-cases/dismiss-article/journeys/mistake-and-recovery-mocks.html#M-48) | Step 2 — Undo — card restored with states intact |
| M-49 | [J3 Maya dismisses something by mistake](../docs/use-cases/dismiss-article/journeys/mistake-and-recovery-mocks.html#M-49) | Step 3 — Find it later — Dismissed page Restore |
| M-50 | [J3 Maya dismisses something by mistake](../docs/use-cases/dismiss-article/journeys/mistake-and-recovery-mocks.html#M-50) | Step 4 — Restored — card returns with states + Undo |
| M-51 | [J4 Jonas adds a blog from his phone (Post-Version 0 — deferred)](../docs/use-cases/add-feed/journeys/add-a-blog-mocks.html#M-51) | Step 1 — Copy site address in browser |
| M-52 | [J4 Jonas adds a blog from his phone (Post-Version 0 — deferred)](../docs/use-cases/add-feed/journeys/add-a-blog-mocks.html#M-52) | Step 2 — Feed controls → Add a feed (Post-Version 0) |
| M-53 | [J4 Jonas adds a blog from his phone (Post-Version 0 — deferred)](../docs/use-cases/add-feed/journeys/add-a-blog-mocks.html#M-53) | Step 3 — Paste address and load discovery |
| M-54 | [J4 Jonas adds a blog from his phone (Post-Version 0 — deferred)](../docs/use-cases/add-feed/journeys/add-a-blog-mocks.html#M-54) | Step 4 — Choose Posts/Posts feed |
| M-55 | [J4 Jonas adds a blog from his phone (Post-Version 0 — deferred)](../docs/use-cases/add-feed/journeys/add-a-blog-mocks.html#M-55) | Step 5 — Preview and editable name |
| M-56 | [J4 Jonas adds a blog from his phone (Post-Version 0 — deferred)](../docs/use-cases/add-feed/journeys/add-a-blog-mocks.html#M-56) | Step 6 — Add feed → success |
| M-57 | [J4 Jonas adds a blog from his phone (Post-Version 0 — deferred)](../docs/use-cases/add-feed/journeys/add-a-blog-mocks.html#M-57) | Step 7 — Done returns Feed; new posts on refresh |
| M-58 | [J5 Jonas adds a protected, full-content feed (long-term)](../docs/use-cases/add-feed-advanced/journeys/add-protected-feed-mocks.html#M-58) | Step 1 — Reach Preview |
| M-59 | [J5 Jonas adds a protected, full-content feed (long-term)](../docs/use-cases/add-feed-advanced/journeys/add-protected-feed-mocks.html#M-59) | Step 2 — Preview sign-in notice + More options |
| M-60 | [J5 Jonas adds a protected, full-content feed (long-term)](../docs/use-cases/add-feed-advanced/journeys/add-protected-feed-mocks.html#M-60) | Step 3 — Access & fetching credentials + Test access |
| M-61 | [J5 Jonas adds a protected, full-content feed (long-term)](../docs/use-cases/add-feed-advanced/journeys/add-protected-feed-mocks.html#M-61) | Step 4 — Content & cleanup selectors + preview |
| M-62 | [J5 Jonas adds a protected, full-content feed (long-term)](../docs/use-cases/add-feed-advanced/journeys/add-protected-feed-mocks.html#M-62) | Step 5 — Refresh & archiving interval/archive |
| M-63 | [J5 Jonas adds a protected, full-content feed (long-term)](../docs/use-cases/add-feed-advanced/journeys/add-protected-feed-mocks.html#M-63) | Step 6 — Rules title contains Open Thread → mark read |
| M-64 | [J5 Jonas adds a protected, full-content feed (long-term)](../docs/use-cases/add-feed-advanced/journeys/add-protected-feed-mocks.html#M-64) | Step 7 — Success with custom options saved |
| M-65 | [J6 Offline commute](../docs/use-cases/offline-reading/journeys/offline-commute-mocks.html#M-65) | Step 1 — Enter tunnel — offline banner + cached cards |
| M-66 | [J6 Offline commute](../docs/use-cases/offline-reading/journeys/offline-commute-mocks.html#M-66) | Step 2 — Read cached — finished card dimmed in place |
| M-67 | [J6 Offline commute](../docs/use-cases/offline-reading/journeys/offline-commute-mocks.html#M-67) | Step 3 — Act offline — Dismiss Undo, star fills |
| M-68 | [J6 Offline commute](../docs/use-cases/offline-reading/journeys/offline-commute-mocks.html#M-68) | Step 4 — Reconnect — banner clears, queued changes settle |
| M-69 | [J6 Offline commute](../docs/use-cases/offline-reading/journeys/offline-commute-mocks.html#M-69) | Step 5 — Failed sync restores card + Try again |
| M-70 | [J8 Favourites as a shelf, not a queue](../docs/use-cases/favourites/journeys/favourites-as-shelf-mocks.html#M-70) | Step 1 — Open Favourites — mixed reading states |
| M-71 | [J8 Favourites as a shelf, not a queue](../docs/use-cases/favourites/journeys/favourites-as-shelf-mocks.html#M-71) | Step 2 — States legible — Read marker, progress, contrast |
| M-72 | [J8 Favourites as a shelf, not a queue](../docs/use-cases/favourites/journeys/favourites-as-shelf-mocks.html#M-72) | Step 3 — Read without leaving shelf — in progress/read |
| M-73 | [J8 Favourites as a shelf, not a queue](../docs/use-cases/favourites/journeys/favourites-as-shelf-mocks.html#M-73) | Step 4 — Unstar with Undo |
| M-74 | [J8 Favourites as a shelf, not a queue](../docs/use-cases/favourites/journeys/favourites-as-shelf-mocks.html#M-74) | Step 5 — Dismissed keeps star until restored |
| M-75 | [J9 Maya's first five minutes (onboarding — Post-Version 0 deferred)](../docs/use-cases/onboarding/journeys/first-five-minutes-mocks.html#M-75) | Step 1 — Welcome after backend sign-in (Post-Version 0) |
| M-76 | [J9 Maya's first five minutes (onboarding — Post-Version 0 deferred)](../docs/use-cases/onboarding/journeys/first-five-minutes-mocks.html#M-76) | Step 2 — Add first feed URL → Preview |
| M-77 | [J9 Maya's first five minutes (onboarding — Post-Version 0 deferred)](../docs/use-cases/onboarding/journeys/first-five-minutes-mocks.html#M-77) | Step 3 — First feed success with Start reading |
| M-78 | [J9 Maya's first five minutes (onboarding — Post-Version 0 deferred)](../docs/use-cases/onboarding/journeys/first-five-minutes-mocks.html#M-78) | Step 4 — Feed with one quiet gesture hint |
| M-79 | [J9 Maya's first five minutes (onboarding — Post-Version 0 deferred)](../docs/use-cases/onboarding/journeys/first-five-minutes-mocks.html#M-79) | Step 5 — Adjust later in Feed controls |
| M-80 | [J10 Sam takes control of what appears](../docs/use-cases/feed-content-controls/journeys/taking-control-of-what-appears-mocks.html#M-80) | Step 1 — Open Feed controls |
| M-81 | [J10 Sam takes control of what appears](../docs/use-cases/feed-content-controls/journeys/taking-control-of-what-appears-mocks.html#M-81) | Step 2 — Choose Newest per feed → First 5 |
| M-82 | [J10 Sam takes control of what appears](../docs/use-cases/feed-content-controls/journeys/taking-control-of-what-appears-mocks.html#M-82) | Step 3 — Include in Feed off for noisy source |
| M-83 | [J10 Sam takes control of what appears](../docs/use-cases/feed-content-controls/journeys/taking-control-of-what-appears-mocks.html#M-83) | Step 4 — Open quieter Source view |
| M-84 | [J10 Sam takes control of what appears](../docs/use-cases/feed-content-controls/journeys/taking-control-of-what-appears-mocks.html#M-84) | Step 5 — Override source Newest per feed to All |
| M-85 | [J10 Sam takes control of what appears](../docs/use-cases/feed-content-controls/journeys/taking-control-of-what-appears-mocks.html#M-85) | Step 6 — Confirm Reset Feed controls |
| M-86 | [J11 A long essay across two sessions](../docs/use-cases/read-later/journeys/long-essay-mocks.html#M-86) | Step 1 — Read → In progress with quiet line |
| M-87 | [J11 A long essay across two sessions](../docs/use-cases/read-later/journeys/long-essay-mocks.html#M-87) | Step 2 — Bookmark + close; saved to Read later |
| M-88 | [J11 A long essay across two sessions](../docs/use-cases/read-later/journeys/long-essay-mocks.html#M-88) | Step 3 — Later shows Read later + In progress |
| M-89 | [J11 A long essay across two sessions](../docs/use-cases/read-later/journeys/long-essay-mocks.html#M-89) | Step 4 — Finish → Read stays under Read later |
| M-90 | [J11 A long essay across two sessions](../docs/use-cases/read-later/journeys/long-essay-mocks.html#M-90) | Step 5 — Remove from Later → Undo; returns on refresh |

| M-110 | [J12 Maya resumes from Later → In progress](../docs/use-cases/read-later/journeys/resume-in-progress-mocks.html#M-110) | Step 1 — Find the paused article under Later → In progress |
| M-111 | [J12 Maya resumes from Later → In progress](../docs/use-cases/read-later/journeys/resume-in-progress-mocks.html#M-111) | Step 2 — Open from In progress and resume the place |
| M-112 | [J12 Maya resumes from Later → In progress](../docs/use-cases/read-later/journeys/resume-in-progress-mocks.html#M-112) | Step 3 — Close the app, reopen later, and resume after the pause |
| M-113 | [J12 Maya resumes from Later → In progress](../docs/use-cases/read-later/journeys/resume-in-progress-mocks.html#M-113) | Step 4 — Adjust reading settings live without losing state |
| M-114 | [J12 Maya resumes from Later → In progress](../docs/use-cases/read-later/journeys/resume-in-progress-mocks.html#M-114) | Step 5 — Hide the visual progress line; state and resume remain |
| M-115 | [J12 Maya resumes from Later → In progress](../docs/use-cases/read-later/journeys/resume-in-progress-mocks.html#M-115) | Step 6 — Read in immersive mode |
| M-116 | [J12 Maya resumes from Later → In progress](../docs/use-cases/read-later/journeys/resume-in-progress-mocks.html#M-116) | Step 7 — In progress stays visible with Show read off; Refresh preserves it |
| M-117 | [J12 Maya resumes from Later → In progress](../docs/use-cases/read-later/journeys/resume-in-progress-mocks.html#M-117) | Step 8 — Read to the end and leave Later → In progress |
| M-118 | [J13 Maya corrects and restarts an in-progress read](../docs/use-cases/mark-unread/journeys/manual-read-unread-mocks.html#M-118) | Step 1 — Open More on an in-progress article |
| M-119 | [J13 Maya corrects and restarts an in-progress read](../docs/use-cases/mark-unread/journeys/manual-read-unread-mocks.html#M-119) | Step 2 — Mark as read from in progress |
| M-120 | [J13 Maya corrects and restarts an in-progress read](../docs/use-cases/mark-unread/journeys/manual-read-unread-mocks.html#M-120) | Step 3 — Mark as unread clears saved progress |
| M-121 | [J13 Maya corrects and restarts an in-progress read](../docs/use-cases/mark-unread/journeys/manual-read-unread-mocks.html#M-121) | Step 4 — Unread returns on explicit refresh with Show read off |
| M-122 | [J13 Maya corrects and restarts an in-progress read](../docs/use-cases/mark-unread/journeys/manual-read-unread-mocks.html#M-122) | Step 5 — Reading again starts in progress from the top |
| M-123 | [J14 Sam reads from Source view](../docs/use-cases/source-view/journeys/source-view-reading-mocks.html#M-123) | Step 1 — Open Source view |
| M-124 | [J14 Sam reads from Source view](../docs/use-cases/source-view/journeys/source-view-reading-mocks.html#M-124) | Step 2 — Start reading with keyboard or assistive scroll |
| M-125 | [J14 Sam reads from Source view](../docs/use-cases/source-view/journeys/source-view-reading-mocks.html#M-125) | Step 3 — Return to Source view; in progress stays visible |
| M-126 | [J14 Sam reads from Source view](../docs/use-cases/source-view/journeys/source-view-reading-mocks.html#M-126) | Step 4 — Explicit Refresh preserves state and progress |
| M-127 | [J14 Sam reads from Source view](../docs/use-cases/source-view/journeys/source-view-reading-mocks.html#M-127) | Step 5 — Resume from Source view; Back returns to the same place |
| M-128 | [J15 Maya keeps an in-progress article through other actions](../docs/use-cases/read-article/journeys/in-progress-through-actions-mocks.html#M-128) | Step 1 — Defer an in-progress article to Read later |
| M-129 | [J15 Maya keeps an in-progress article through other actions](../docs/use-cases/read-article/journeys/in-progress-through-actions-mocks.html#M-129) | Step 2 — Remove from Later (un-defer); progress stays |
| M-130 | [J15 Maya keeps an in-progress article through other actions](../docs/use-cases/read-article/journeys/in-progress-through-actions-mocks.html#M-130) | Step 3 — Star an in-progress article |
| M-131 | [J15 Maya keeps an in-progress article through other actions](../docs/use-cases/read-article/journeys/in-progress-through-actions-mocks.html#M-131) | Step 4 — Unstar; reading state and progress stay |
| M-132 | [J15 Maya keeps an in-progress article through other actions](../docs/use-cases/read-article/journeys/in-progress-through-actions-mocks.html#M-132) | Step 5 — Dismissing an in-progress article preserves its state |
| M-133 | [J15 Maya keeps an in-progress article through other actions](../docs/use-cases/read-article/journeys/in-progress-through-actions-mocks.html#M-133) | Step 6 — Restore returns it with progress and states intact |
| M-134 | [J16 Maya reads in progress offline and reconnects](../docs/use-cases/offline-reading/journeys/offline-in-progress-mocks.html#M-134) | Step 1 — Open a cached article offline; still unread at top |
| M-135 | [J16 Maya reads in progress offline and reconnects](../docs/use-cases/offline-reading/journeys/offline-in-progress-mocks.html#M-135) | Step 2 — First user-driven scroll starts In progress locally |
| M-136 | [J16 Maya reads in progress offline and reconnects](../docs/use-cases/offline-reading/journeys/offline-in-progress-mocks.html#M-136) | Step 3 — Reopen Later → In progress offline and resume |
| M-137 | [J16 Maya reads in progress offline and reconnects](../docs/use-cases/offline-reading/journeys/offline-in-progress-mocks.html#M-137) | Step 4 — Session expires on reconnect; place and progress preserved |
| M-138 | [J16 Maya reads in progress offline and reconnects](../docs/use-cases/offline-reading/journeys/offline-in-progress-mocks.html#M-138) | Step 5 — Reconnect and sync queued progress quietly |
| M-139 | [J16 Maya reads in progress offline and reconnects](../docs/use-cases/offline-reading/journeys/offline-in-progress-mocks.html#M-139) | Step 6 — Failed queued action rolls back without losing reading progress |
| M-140 | [J17 Maya opens a short article that fits the screen (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/fit-viewport-proposed-mocks.html#M-140) | Proposed — Step 1 — Open a fit-viewport article |
| M-141 | [J17 Maya opens a short article that fits the screen (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/fit-viewport-proposed-mocks.html#M-141) | Proposed — Step 2 — Immediate accidental Back stays unread |
| M-142 | [J17 Maya opens a short article that fits the screen (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/fit-viewport-proposed-mocks.html#M-142) | Proposed — Step 3 — Ambiguous dwell leave prompt |
| M-143 | [J17 Maya opens a short article that fits the screen (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/fit-viewport-proposed-mocks.html#M-143) | Proposed — Step 4 — Choose Mark in progress; no scroll offset |
| M-144 | [J17 Maya opens a short article that fits the screen (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/fit-viewport-proposed-mocks.html#M-144) | Proposed — Step 5 — Above confidence threshold auto-reads |
| M-145 | [J17 Maya opens a short article that fits the screen (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/fit-viewport-proposed-mocks.html#M-145) | Proposed — Step 6 — Background, lock, or kill never finishes |
| M-146 | [J17 Maya opens a short article that fits the screen (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/fit-viewport-proposed-mocks.html#M-146) | Proposed — Step 7 — Page becomes scrollable before the decision |
| M-147 | [J17 Maya opens a short article that fits the screen (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/fit-viewport-proposed-mocks.html#M-147) | Proposed — Step 8 — Manual overrides always work |
| M-148 | [J18 Sam follows a link-only article outside the app (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/external-link-only-proposed-mocks.html#M-148) | Proposed — Step 1 — Link-only item keeps separate candidates |
| M-149 | [J18 Sam follows a link-only article outside the app (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/external-link-only-proposed-mocks.html#M-149) | Proposed — Step 2 — Open original marks In progress |
| M-150 | [J18 Sam follows a link-only article outside the app (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/external-link-only-proposed-mocks.html#M-150) | Proposed — Step 3 — Active-session return asks once |
| M-151 | [J18 Sam follows a link-only article outside the app (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/external-link-only-proposed-mocks.html#M-151) | Proposed — Step 4 — Mark as read resolves the handoff |
| M-152 | [J18 Sam follows a link-only article outside the app (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/external-link-only-proposed-mocks.html#M-152) | Proposed — Step 5 — Keep in progress; background or kill never finishes |
| M-153 | [J18 Sam follows a link-only article outside the app (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/external-link-only-proposed-mocks.html#M-153) | Proposed — Step 6 — Choose the Comments candidate separately |
| M-154 | [J19 Maya plays a media-only item (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/media-only-proposed-mocks.html#M-154) | Proposed — Step 1 — Media-only opens unread; Play is explicit |
| M-155 | [J19 Maya plays a media-only item (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/media-only-proposed-mocks.html#M-155) | Proposed — Step 2 — Explicit Play starts In progress |
| M-156 | [J19 Maya plays a media-only item (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/media-only-proposed-mocks.html#M-156) | Proposed — Step 3 — Pause, background, lock, or kill stays In progress |
| M-157 | [J19 Maya plays a media-only item (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/media-only-proposed-mocks.html#M-157) | Proposed — Step 4 — Verified natural end or manual Mark read finishes |
| M-158 | [J20 Maya meets excerpts, unavailable content, and Read in CalmColumn (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/excerpts-and-read-in-calmcolumn-proposed-mocks.html#M-158) | Proposed — Step 1 — Excerpt or unknown-completeness item does not auto-finish |
| M-159 | [J20 Maya meets excerpts, unavailable content, and Read in CalmColumn (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/excerpts-and-read-in-calmcolumn-proposed-mocks.html#M-159) | Proposed — Step 2 — Loading content never auto-starts |
| M-160 | [J20 Maya meets excerpts, unavailable content, and Read in CalmColumn (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/excerpts-and-read-in-calmcolumn-proposed-mocks.html#M-160) | Proposed — Step 3 — Temporarily unavailable never auto-starts |
| M-161 | [J20 Maya meets excerpts, unavailable content, and Read in CalmColumn (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/excerpts-and-read-in-calmcolumn-proposed-mocks.html#M-161) | Proposed — Step 4 — Read in CalmColumn is explicit; choose candidate |
| M-162 | [J20 Maya meets excerpts, unavailable content, and Read in CalmColumn (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/excerpts-and-read-in-calmcolumn-proposed-mocks.html#M-162) | Proposed — Step 5 — Extraction succeeds; normal reading rules apply |
| M-163 | [J20 Maya meets excerpts, unavailable content, and Read in CalmColumn (proposed — OQ-42 validation)](../docs/use-cases/read-article/journeys/excerpts-and-read-in-calmcolumn-proposed-mocks.html#M-163) | Proposed — Step 6 — Extraction fails; fall back to Open original |
## Component state mock index

| Mock | Owner page | Spec | What it demonstrates |
| --- | --- | --- | --- |
| M-95 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-95) | [Buttons](../docs/foundations/visual/components/ui/buttons.md) | Button variants across rest, hover, pressed, focus, disabled, pending; full-width actions |
| M-96 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-96) | [Icon buttons](../docs/foundations/visual/components/ui/icon-buttons.md) | Top-bar/card/Reader icon actions; icon, star, bookmark, Restore states |
| M-97 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-97) | [Inputs](../docs/foundations/visual/components/ui/inputs.md) | Text fields rest/filled/hover/focus/error/disabled; password show/hide; search, select rows, numeric error |
| M-98 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-98) | [Switches](../docs/foundations/visual/components/ui/switches.md) | Switch rows off/on and states; top-bar Show read toggle pill states |
| M-99 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-99) | [Choices](../docs/foundations/visual/components/ui/choices.md) | Limit selector; choice states; radio options; preset pills; custom-value error |
| M-100 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-100) | [Banners](../docs/foundations/visual/components/ui/banners.md) | Offline and refresh-error banners; gesture and source inline notes; new-articles pill; transient status |
| M-101 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-101) | [Snackbars](../docs/foundations/visual/components/ui/snackbars.md) | Placement above bottom nav; Undo messages; focused Undo; no-action confirmation/failure |
| M-102 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-102) | [Cards](../docs/foundations/visual/components/blocks/cards.md) | Unread, in progress, read, starred, deferred, dismissed, compact metadata, combinations, focus/hover/pressed, swipe underlays |
| M-103 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-103) | [Card list](../docs/foundations/visual/components/blocks/card-list.md) | Loading skeleton; Later/Dismissed/Source contexts; offline and refresh-error banners; list empty states; load error; pull-to-refresh labels, Back to top, arrival motion |
| M-104 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-104) | [Top bar](../docs/foundations/visual/components/blocks/top-bar.md) | Feed Show read off/on, focus, Refresh busy; Later/Favourites; compact Source view and Dismissed |
| M-105 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-105) | [Bottom nav](../docs/foundations/visual/components/blocks/bottom-nav.md) | Feed/Later/Favourites selected; hover, pressed, focus |
| M-106 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-106) | [Sheets](../docs/foundations/visual/components/blocks/sheets.md) | Feed controls, Source controls (focus), Contents, Reading settings, Account open states |
| M-107 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-107) | [Dialogs](../docs/foundations/visual/components/blocks/dialogs.md) | Session expired, Reset confirmation, Sign out with pending changes; safe default focus |
| M-108 | [Component state designs](../docs/foundations/visual/components/mocks.html#M-108) | [Reader content](../docs/foundations/visual/components/blocks/reader-content.md) | Unread, in progress/resumed, progress hidden, offline cached/unavailable, load error, Reader skeleton, immersive, long-form body |

## Tags deferred

Tags/auto-tagging removed from Version 0. No tag chips, Tag view, or Tags sheet in initial mock set.

## Behaviors to verify while reviewing

1. **No unread counts anywhere** — top bars, nav, cards, empty states, copy, a11y names.
2. **Reading states distinct without pressure** — unread full contrast; in-progress quiet line/label no percentage (M-06/M-29/M-30); read dimmed + Read marker; never colour alone.
3. **States independent** — dismiss/read later/reading state/progress/star visually + behaviorally separate; dismiss/defer/star don't mark read/change progress. Chrome monochrome + sparse functional accents.
4. **Dismissed terminal for active lists** — vanishes Feed/Favourites/Later (M-05); only Dismissed page (M-08), reached from Account → Dismissed articles (M-91); three-item bottom nav.
5. **Undo immediate; Restore later** — snackbar vs Dismissed page.
6. **Gestures have alternatives** — star button, overflow, Reader bookmark, desktop/keyboard equivalents; right swipe = Read later not Star.
7. **Show read** — off hides read, keeps unread/in-progress; per-list state; defaults Feed/Source off, Later/Favourites/Dismissed on.
8. **Add feed (M-12–M-15, Post-Version 0 deferred)** — Version 0 no entry/top-bar +/empty CTA; deferred quick path URL → preview → editable name → Add (no category); More options advanced; feed-derived direct filtering Post-Version 0 direction (CUR-12); journey steps M-51–M-64 show the storyboards.
9. **System states** — offline, empty, session expiry designed.
10. **First launch Version 0 & onboarding Post-Version 0 (M-19–M-20)** — Version 0 direct Feed; no sources "No sources yet" (M-34); one-time hint remains Version 0 on first populated list (M-27), Help in Account; deferred onboarding minimal/skippable; journey M-75–M-79.
11. **Content controls (M-21/M-22/M-23/M-34)** — sliders opens Feed controls; Version 0 Your sources no Add a feed row; no sources M-34; First X caps each source Feed contribution (First 5 example); Include in Feed excludes Feed only; Source view all eligible no cap. No hidden/unread counts; controls never change reading state/progress/later/star/dismiss; never delete; Reset only presentation settings; journey M-80–M-85.
12. **Visual system (all mocks; M-24–M-26 dark)** — light aged-paper tint near white / warm charcoal monochrome; HSL tokens in `mock.css`; filled star monochrome; favicons/article images only regular colour; Attention accent only deferred Post-Version 0 onboarding primary actions; Caution only Reset/refresh error (roles adopted; hues provisional pending contrast/calm validation); light/dark same hierarchy/cues. Top-right preview switch compares themes.
13. **Refresh works without a gesture (M-02/M-23)** — visible Feed/Source Refresh; pull-to-refresh at list top on touch; status, zero-result "Up to date", "New articles", errors announced. Later/Favourites/Dismissed no Refresh.
14. **Later and reading progress (M-28/M-29/M-30)** — Later Read later + In progress sections, no duplicates/counts; in-progress starts on first user-driven scroll, quiet line, resumes, no percentages/timers/pressure; journey M-86–M-90.
15. **Reading comfort/metadata (M-31/M-32/M-33)** — cards compact reading time + word count when available; Reading settings Account with live preview/accessible presets/progress visibility/immersive; Contents for long articles; no countdowns/time-left claims/stats/streaks.
16. **Journey storyboards (M-35–M-90, M-110–M-163)** — one frame per step under its journey, with deferred Post-Version 0 journeys marked and proposed J17–J20 frames clearly marked proposed — pending OQ-42 validation; canonical J12–J16 cover approved reading behavior and each step is cross-checked against its use-case frames and behaviour docs.
17. **Component state designs (M-95–M-108)** — canonical HTML states for every UI control and block in the component catalogue, including empty/loading/error states tied to their blocks; light/dark preview works across all boards; no counts anywhere.

## Review links

- [Open questions](../docs/decisions.md)
- [Onboarding](../docs/experience/onboarding.md)
- [Content controls](../docs/experience/content-controls.md)
- [Interaction rules](../docs/experience/interaction-spec.md)
- [Screen specifications](../docs/experience/screen-specs.md)
- [Visual design system](../docs/foundations/visual/design-system.md)
- [Research and evidence](../docs/README.md#research-and-evidence)
