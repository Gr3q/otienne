# Use cases, personas, journeys, and flows

Use cases are the parent layer for behaviour. Each use case has its own folder with `use-case.md`, `mocks.md`, `mocks.html`, and — where they exist — `journeys/` and `flows/`. Journey docs link their step-by-step mock storyboard (`journeys/<journey>-mocks.html`).

> **Post-Version 0 deferred:** **UC-13** (Add feed quick), **UC-14** (advanced Add feed), **UC-18** (first-run onboarding), **UC-21** (OPML import) and their journeys/flows/mocks are deferred to Post-Version 0. Designs retained in feature folders; Version 0 reads sources already present on backend. **M-27** (first-list hint) remains Version 0.

## How the layers relate

- **Use case** — goal-level contract: preconditions, main scenario, extensions, postconditions.
- **User journey** — experience over time for a persona across use cases; emotional arc + design implications.
- **User flow** — screen/steps behaviour and branches; closest to interaction specs and mocks.

## Personas

### Maya — the calm daily reader
- **Context:** 35–50 subscriptions; checks 5–10 min with coffee and once evening; phone-first, installs the app.
- **Goal:** See new things, read a couple, dismiss noise, save occasional gem, close without feeling behind.
- **Frustrations:** Unread counts turn reading into a chore; flat river buries personal blogs; doesn't want folders/filter rules.
- **Needs:** no numbers; quiet list; sticky one-swipe dismissal; clear difference read/in progress/read later/favourite/not interested.
- **Success moment:** dismisses noisy "weekly roundup"; gone and never returns.

### Jonas — the heavy self-hoster
- **Context:** Runs FreshRSS with SSO/HTTP auth; 150+ feeds incl. authenticated, truncated, irregular/niche. Plain FreshRSS connects through the GReader backend; the FreshRSS ClientAuth bridge extension supports native Form/HTTP auth and direct OIDC/SSO, while the FreshRSS (extension) service requires both the ClientAuth bridge and the CalmColumn FreshRSS extension (full CalmColumn HTTP backend: reader data, server-side state/preferences); the CalmColumn extension currently implements the pre-release v1 read-only API (paginated sources, view-filtered sparse summaries, delta sync, conditional reads, refresh) while full server-side state/preferences remain deferred.
- **Goal:** Keep setup powerful/accurate; configure feeds without hunting; trust state consistent across devices.
- **Frustrations:** Feed settings powerful but buried; alternatives slow/bloated/give up control.
- **Needs:** GReader API-password sign-in that works with plain FreshRSS regardless of its web access mode; fast reader; full feed settings behind progressive disclosure; durable synced state; FreshRSS-specific SSO/redirect through the FreshRSS ClientAuth bridge extension or self-hosted backend.
- **Success moment (Post-Version 0):** pastes blog URL, sees right candidate, More options credentials/content selector, tests, adds without old FreshRSS UI.

### Sam — the occasional reader
- **Context:** Opens weekly/after holiday; 20 mostly quiet subscriptions.
- **Goal:** Catch up on few interesting things without backlog confrontation.
- **Frustrations:** "238 unread" makes them close app; skipped articles keep returning.
- **Needs:** no unread counts; permanent dismissal of judged items; simple recent/interesting list.
- **Success moment:** returns after two weeks, calm recent list, dismisses a handful, reads two, leaves without guilt.

---

## Actors

- **Reader** — authenticated person using app.
- **Administrator** — manages the reader server/IdP; no role inside reader UI.
- **System** — background capabilities: backend connection/sign-in, state sync, fetching new articles.

---

## Use cases

Each use case is from reader's view; main scenarios detailed as flow diagrams in flows.

| Use case | Journeys | Flows | Mocks |
| --- | --- | --- | --- |
| [UC-01](sign-in/use-case.md) Connect to a reader and sign in | — | [F-01](sign-in/flows/app-launch-and-sign-in.md) | [M-01](sign-in/mocks.html#M-01), [M-92](sign-in/mocks.html#M-92), [M-93](sign-in/mocks.html#M-93), [M-94](sign-in/mocks.html#M-94), [M-109](sign-in/mocks.html#M-109), [M-164](sign-in/mocks.html#M-164), [M-165](sign-in/mocks.html#M-165), [M-166](sign-in/mocks.html#M-166), [M-167](sign-in/mocks.html#M-167), [M-168](sign-in/mocks.html#M-168) |
| [UC-02](sign-out/use-case.md) Sign out on a shared device | — | [F-02](sign-out/flows/sign-out.md) | [M-91](sign-out/mocks.html#M-91) |
| [UC-03](browse-feed/use-case.md) Browse the Feed calmly | [J1](browse-feed/journeys/daily-calm-read.md), [J2](browse-feed/journeys/return-after-break.md) | [F-03](browse-feed/flows/browse-and-refresh.md) | [M-02](browse-feed/mocks.html#M-02), [M-16](browse-feed/mocks.html#M-16), [M-24](browse-feed/mocks.html#M-24), [M-34](browse-feed/mocks.html#M-34); related [M-03](dismiss-article/mocks.html#M-03), [M-04](read-later/mocks.html#M-04), [M-05](undo-dismissal/mocks.html#M-05), [M-06](show-read/mocks.html#M-06), [M-17](offline-reading/mocks.html#M-17), [M-18](session-expiry/mocks.html#M-18), [M-27](onboarding/mocks.html#M-27), [M-30](read-later/mocks.html#M-30), [M-31](reading-display/mocks.html#M-31) |
| [UC-04](show-read/use-case.md) Show or hide read articles | J1, J2, J12, J14 | [F-04](show-read/flows/show-hide-read.md) | [M-06](show-read/mocks.html#M-06) |
| [UC-05](read-article/use-case.md) Read an article | J1, J2, J15, J17–J20 (J17–J20 proposed — OQ-42 validation) | [F-05](read-article/flows/read-and-return.md) | [M-09](read-article/mocks.html#M-09), [M-25](read-article/mocks.html#M-25); related [M-29](read-later/mocks.html#M-29), [M-33](reading-display/mocks.html#M-33) |
| [UC-06](mark-unread/use-case.md) Mark an article read or unread | J1, J13 | [F-06](mark-unread/flows/mark-unread.md) | Related: [M-06](show-read/mocks.html#M-06), [M-30](read-later/mocks.html#M-30) |
| [UC-07](dismiss-article/use-case.md) Dismiss a card with a swipe | J1–J3, J6, J15 | [F-07](dismiss-article/flows/dismiss-and-undo.md) | [M-03](dismiss-article/mocks.html#M-03); related [M-05](undo-dismissal/mocks.html#M-05), [M-08](dismissed-articles/mocks.html#M-08) |
| [UC-08](undo-dismissal/use-case.md) Undo a dismissal immediately | J1, J3 | F-07 | [M-05](undo-dismissal/mocks.html#M-05); related [M-03](dismiss-article/mocks.html#M-03), [M-08](dismissed-articles/mocks.html#M-08) |
| [UC-09](dismissed-articles/use-case.md) Browse and restore dismissed articles | J3, J8 | [F-09](dismissed-articles/flows/dismissed-page-and-restore.md) | [M-08](dismissed-articles/mocks.html#M-08); related [M-03](dismiss-article/mocks.html#M-03), [M-05](undo-dismissal/mocks.html#M-05), [M-91](sign-out/mocks.html#M-91) |
| [UC-10](star-article/use-case.md) Star / unstar (Favourites) | J1, J8, J15 | [F-08](star-article/flows/star-unstar.md) | Related: [M-02](browse-feed/mocks.html#M-02), [M-07](favourites/mocks.html#M-07) |
| [UC-11](favourites/use-case.md) Use Favourites | J1, J8, J15 | F-08, F-09 | [M-07](favourites/mocks.html#M-07); related [M-02](browse-feed/mocks.html#M-02) |
| [UC-13](add-feed/use-case.md) Add a feed quickly (Post-Version 0 — deferred) | [J4](add-feed/journeys/add-a-blog.md), [J9](onboarding/journeys/first-five-minutes.md) | [F-11](add-feed/flows/add-feed-quick.md) | [M-12](add-feed/mocks.html#M-12), [M-13](add-feed/mocks.html#M-13), [M-15](add-feed/mocks.html#M-15); related [M-14](add-feed-advanced/mocks.html#M-14) |
| [UC-14](add-feed-advanced/use-case.md) Add a feed with advanced options (Post-Version 0 — deferred) | [J5](add-feed-advanced/journeys/add-protected-feed.md) | [F-12](add-feed-advanced/flows/add-feed-advanced.md) | [M-14](add-feed-advanced/mocks.html#M-14); related [M-12](add-feed/mocks.html#M-12), [M-13](add-feed/mocks.html#M-13), [M-15](add-feed/mocks.html#M-15) |
| [UC-15](offline-reading/use-case.md) Lose connection while reading | [J6](offline-reading/journeys/offline-commute.md), [J16](offline-reading/journeys/offline-in-progress.md) | [F-14](offline-reading/flows/offline-reading.md), [F-15](cross-cutting/flows/action-failure-and-rollback.md) | [M-17](offline-reading/mocks.html#M-17) |
| [UC-16](session-expiry/use-case.md) Session expires mid-task | — | [F-13](session-expiry/flows/session-expiry.md) | [M-18](session-expiry/mocks.html#M-18) |
| [UC-17](customise-swipe-actions/use-case.md) Customise swipe actions (future) | — | [F-16](customise-swipe-actions/flows/customise-swipe-actions.md) | Related: [M-03](dismiss-article/mocks.html#M-03), [M-04](read-later/mocks.html#M-04), [M-08](dismissed-articles/mocks.html#M-08) |
| [UC-18](onboarding/use-case.md) First-run onboarding (Post-Version 0 — deferred) | [J9](onboarding/journeys/first-five-minutes.md) | [F-17](onboarding/flows/onboarding.md) | [M-19](onboarding/mocks.html#M-19), [M-20](onboarding/mocks.html#M-20), [M-27](onboarding/mocks.html#M-27); related [M-12](add-feed/mocks.html#M-12), [M-13](add-feed/mocks.html#M-13), [M-15](add-feed/mocks.html#M-15), [M-21](feed-content-controls/mocks.html#M-21) |
| [UC-19](feed-content-controls/use-case.md) Use controls to shape Feed content | [J10](feed-content-controls/journeys/taking-control-of-what-appears.md) | [F-18](feed-content-controls/flows/feed-controls.md) | [M-21](feed-content-controls/mocks.html#M-21), [M-26](feed-content-controls/mocks.html#M-26); related [M-22](source-view/mocks.html#M-22), [M-23](source-view/mocks.html#M-23), [M-34](browse-feed/mocks.html#M-34) |
| [UC-20](source-view/use-case.md) Find a capped/excluded article via Source view | J10, J14 | [F-19](source-view/flows/source-view-and-controls.md) | [M-22](source-view/mocks.html#M-22), [M-23](source-view/mocks.html#M-23); related [M-21](feed-content-controls/mocks.html#M-21), [M-34](browse-feed/mocks.html#M-34) |
| [UC-21](import-feeds/use-case.md) Import feeds during onboarding (Post-Version 0 — deferred if implemented) | J9 | [F-20](import-feeds/flows/opml-import.md) | Related: [M-19](onboarding/mocks.html#M-19) |
| [UC-22](read-later/use-case.md) Save for later and resume long reads | [J11](read-later/journeys/long-essay.md), [J12](read-later/journeys/resume-in-progress.md), J15 | [F-21](read-later/flows/read-later-and-progress.md) | [M-04](read-later/mocks.html#M-04), [M-28](read-later/mocks.html#M-28), [M-29](read-later/mocks.html#M-29), [M-30](read-later/mocks.html#M-30); related [M-02](browse-feed/mocks.html#M-02), [M-09](read-article/mocks.html#M-09) |
| [UC-23](reading-display/use-case.md) Adjust reading display & navigate long article | J12 | [F-22](reading-display/flows/reading-settings-and-long-article.md) | [M-31](reading-display/mocks.html#M-31), [M-32](reading-display/mocks.html#M-32), [M-33](reading-display/mocks.html#M-33); related [M-09](read-article/mocks.html#M-09), [M-29](read-later/mocks.html#M-29), [M-30](read-later/mocks.html#M-30) |

## Journey index

| Journey | Title | Step mocks |
| --- | --- | --- |
| [J1](browse-feed/journeys/daily-calm-read.md) | Maya's morning coffee (the daily calm read) | [M-35–M-41](browse-feed/journeys/daily-calm-read-mocks.html) |
| [J2](browse-feed/journeys/return-after-break.md) | Sam returns after two weeks away | [M-42–M-46](browse-feed/journeys/return-after-break-mocks.html) |
| [J3](dismiss-article/journeys/mistake-and-recovery.md) | Maya dismisses something by mistake | [M-47–M-50](dismiss-article/journeys/mistake-and-recovery-mocks.html) |
| [J4](add-feed/journeys/add-a-blog.md) | Jonas adds a blog from his phone (Post-Version 0 — deferred) | [M-51–M-57](add-feed/journeys/add-a-blog-mocks.html) |
| [J5](add-feed-advanced/journeys/add-protected-feed.md) | Jonas adds a protected, full-content feed (long-term) | [M-58–M-64](add-feed-advanced/journeys/add-protected-feed-mocks.html) |
| [J6](offline-reading/journeys/offline-commute.md) | Offline commute | [M-65–M-69](offline-reading/journeys/offline-commute-mocks.html) |
| [J8](favourites/journeys/favourites-as-shelf.md) | Favourites as a shelf, not a queue | [M-70–M-74](favourites/journeys/favourites-as-shelf-mocks.html) |
| [J9](onboarding/journeys/first-five-minutes.md) | Maya's first five minutes (onboarding — Post-Version 0 deferred) | [M-75–M-79](onboarding/journeys/first-five-minutes-mocks.html) |
| [J10](feed-content-controls/journeys/taking-control-of-what-appears.md) | Sam takes control of what appears | [M-80–M-85](feed-content-controls/journeys/taking-control-of-what-appears-mocks.html) |
| [J11](read-later/journeys/long-essay.md) | A long essay across two sessions | [M-86–M-90](read-later/journeys/long-essay-mocks.html) |
| [J12](read-later/journeys/resume-in-progress.md) | Maya resumes from Later → In progress | [M-110–M-117](read-later/journeys/resume-in-progress-mocks.html) |
| [J13](mark-unread/journeys/manual-read-unread.md) | Maya corrects and restarts an in-progress read | [M-118–M-122](mark-unread/journeys/manual-read-unread-mocks.html) |
| [J14](source-view/journeys/source-view-reading.md) | Sam reads from Source view | [M-123–M-127](source-view/journeys/source-view-reading-mocks.html) |
| [J15](read-article/journeys/in-progress-through-actions.md) | Maya keeps an in-progress article through other actions | [M-128–M-133](read-article/journeys/in-progress-through-actions-mocks.html) |
| [J16](offline-reading/journeys/offline-in-progress.md) | Maya reads in progress offline and reconnects | [M-134–M-139](offline-reading/journeys/offline-in-progress-mocks.html) |
| [J17](read-article/journeys/fit-viewport-proposed.md) | Maya opens a short article that fits the screen (proposed — OQ-42 validation) | [M-140–M-147](read-article/journeys/fit-viewport-proposed-mocks.html) |
| [J18](read-article/journeys/external-link-only-proposed.md) | Sam follows a link-only article outside the app (proposed — OQ-42 validation) | [M-148–M-153](read-article/journeys/external-link-only-proposed-mocks.html) |
| [J19](read-article/journeys/media-only-proposed.md) | Maya plays a media-only item (proposed — OQ-42 validation) | [M-154–M-157](read-article/journeys/media-only-proposed-mocks.html) |
| [J20](read-article/journeys/excerpts-and-read-in-calmcolumn-proposed.md) | Maya meets excerpts, unavailable content, and Read in CalmColumn (proposed — OQ-42 validation) | [M-158–M-163](read-article/journeys/excerpts-and-read-in-calmcolumn-proposed-mocks.html) |

## Flow index

| Flow | Title |
| --- | --- |
| [F-01](sign-in/flows/app-launch-and-sign-in.md) | App launch, backend connection & sign-in |
| [F-02](sign-out/flows/sign-out.md) | Sign out |
| [F-03](browse-feed/flows/browse-and-refresh.md) | Browse Feed & refresh |
| [F-04](show-read/flows/show-hide-read.md) | Show/hide read |
| [F-05](read-article/flows/read-and-return.md) | Read article & return |
| [F-06](mark-unread/flows/mark-unread.md) | Mark article read / unread |
| [F-07](dismiss-article/flows/dismiss-and-undo.md) | Dismiss + Undo |
| [F-08](star-article/flows/star-unstar.md) | Star / unstar |
| [F-09](dismissed-articles/flows/dismissed-page-and-restore.md) | Dismissed page & Restore |
| [F-11](add-feed/flows/add-feed-quick.md) | Add feed: quick path (Post-Version 0 — deferred) |
| [F-12](add-feed-advanced/flows/add-feed-advanced.md) | Add feed: advanced path (Post-Version 0 — deferred) |
| [F-13](session-expiry/flows/session-expiry.md) | Session expiry during use |
| [F-14](offline-reading/flows/offline-reading.md) | Offline reading & queued actions |
| [F-15](cross-cutting/flows/action-failure-and-rollback.md) | Action failure & rollback |
| [F-16](customise-swipe-actions/flows/customise-swipe-actions.md) | Future: customise swipe actions |
| [F-17](onboarding/flows/onboarding.md) | Onboarding: Welcome → first feed → success (Post-Version 0 — deferred) |
| [F-18](feed-content-controls/flows/feed-controls.md) | Feed controls & First X per feed |
| [F-19](source-view/flows/source-view-and-controls.md) | Source view & Source controls |
| [F-20](import-feeds/flows/opml-import.md) | OPML import (Post-Version 0 — deferred if implemented) |
| [F-21](read-later/flows/read-later-and-progress.md) | Read later and reading progress |
| [F-22](reading-display/flows/reading-settings-and-long-article.md) | Reading settings & long-article navigation |

## Journey-to-feature map

| Journey | Features exercised | Requirements |
| --- | --- | --- |
| J1 Morning coffee | Feed, reader, swipe dismiss, swipe read later, star button, undo, progress | FEED, GEST, DIS, FAV, READ, LATER |
| J2 Returning after break | No counts, calm list, dismissal | FEED-01, FEED-02, DIS |
| J3 Mistake & recovery | Undo, Dismissed page, Restore, read-state independence | DIS-02, DIS-07–09 |
| J4 Add blog (Post-Version 0) | Add feed quick flow, discovery chooser, preview | ADD-01–06 |
| J5 Advanced feed (Post-Version 0) | More options, full feed settings, test/preview, rules, feed-derived filtering | ADD-07–10, CUR-12 |
| J6 Offline commute | Offline banner, cached reading, queued actions, rollback | PLAT-02, PLAT-04, FEED-10 |
| J8 Favourites shelf | Favourites page, Show read default, star-button unstar, dismissed exclusion, reading states | FAV-01–05, DIS-03, READ-01–07 |
| J9 First five minutes (Post-Version 0) | Welcome, first feed, success, Start reading; first-list hint remains Version 0 | ONB-01–10 |
| J10 Taking control | Feed controls, First X, Include in Feed, Source controls/view, Reset | CUR-01–11 |
| J11 Long essay | Later sections, Read later, in progress, resume, progress line, no counts | READ-01–08, LATER-01–08 |
| J12 Resume from Later → In progress | In-progress resume after pause/restart, settings live, progress hidden, immersive, Show read off, explicit refresh, finish | READ-01–08, LATER-01–08 |
| J13 Correct and restart reading | Reader More, Mark read/unread, progress cleared, explicit refresh, re-read, keyboard/assistive scroll | READ-01–08 |
| J14 Reading from Source view | Source view, first user-driven scroll, keyboard/assistive, Show read off, explicit refresh, resume | READ-01–08, CUR-01–11 |
| J15 In-progress through actions | Defer/un-defer, star/unstar, dismiss/restore preserve progress/state | READ-01–08, LATER-01–08, FAV-01–05, DIS-02, DIS-07–09 |
| J16 Offline in progress | Cached reading, offline resume, session expiry, queued sync, reconnect, rollback | PLAT-02, PLAT-04, READ-08, AUTH-04 |
| J17 Fit viewport (proposed — OQ-42) | Proposed fit flow, leave prompt, no-scroll indicator open, auto-read threshold, reclassification, manual overrides | OQ-42 (proposed; current canonical READ-01 content-fits rule unchanged) |
| J18 External/link-only (proposed — OQ-42) | Proposed candidate links, Open original in progress, active-return confirmation, background/kill, comments candidate | OQ-42 (proposed) |
| J19 Media-only (proposed — OQ-42) | Proposed explicit Play, verified natural end/manual finish, background/kill | OQ-42 (proposed) |
| J20 Excerpts/unavailable/extraction (proposed — OQ-42) | Proposed excerpt/unavailable/loading rules, explicit Read in CalmColumn candidate choice, success/failure fallback | OQ-42 (proposed) |

## Original use-case index

| Use case | Flow | Key screens |
| --- | --- | --- |
| UC-01 Connect & sign in | F-01 | S-01 |
| UC-02 Sign out | F-02 | S-09 |
| UC-03 Browse Feed | F-03 | S-03 |
| UC-04 Show/hide read | F-04 | S-03, S-04, S-05, S-23, S-21 |
| UC-05 Read article | F-05 | S-06 |
| UC-06 Mark read/unread | F-06 | S-06, S-03 |
| UC-07 Dismiss | F-07 | S-03, S-23, S-04, S-05, S-06, S-21 |
| UC-08 Undo dismiss | F-07 | Snackbar on any list |
| UC-09 Dismissed page | F-09 | S-05 |
| UC-10 Star/unstar | F-08 | S-03, S-04, S-06 |
| UC-11 Favourites | F-08, F-09 | S-04 |
| UC-13 Add feed (Post-Version 0) | F-11 | S-10–S-12, S-14 |
| UC-14 Add feed advanced (Post-Version 0) | F-12 | S-10–S-14 |
| UC-15 Offline | F-14, F-15 | Cross-cutting |
| UC-16 Session expiry | F-13 | S-02 |
| UC-17 Custom swipe (future) | F-16 | Future settings screen |
| UC-18 First-run onboarding (Post-Version 0) | F-17 | S-17, S-18, S-10–S-14 |
| UC-19 Shape Feed content | F-18 | S-19, S-20 |
| UC-20 Source view access | F-19 | S-20, S-21 |
| UC-21 OPML import (Post-Version 0 if ever) | F-20 | S-17, S-03 |
| UC-22 Read later & progress | F-21 | S-23, S-06, S-03 |
| UC-23 Reading display & long articles | F-22 | S-24, S-06, S-03 |
