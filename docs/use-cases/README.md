# Use cases, personas, journeys, and flows

Use cases are the parent layer for behaviour. Each use case has its own folder with `use-case.md`, `mocks.md`, and — where they exist — `journeys/` and `flows/`.

> **Epoch 1 deferred:** **UC-13** (Add feed quick), **UC-14** (advanced Add feed), **UC-18** (first-run onboarding), **UC-21** (OPML import) and their journeys/flows/mocks are deferred to Epoch 1 (OQ-09 resolved). Their designs are retained in their feature folders; Epoch 0 reads sources already present on the backend. **M-27** (first-list gesture hint) remains Epoch 0.

## How the layers relate

- **Use case** — goal-level contract between an actor and the system: preconditions, main scenario, extensions, postconditions.
- **User journey** — experience over time for a persona, usually spanning several use cases; carries emotional arc and design implications.
- **User flow** — screen-by-screen behaviour and decision branches for a task; closest to interaction specs and mocks.

## Personas

### Maya — the calm daily reader

- **Context:** 35–50 subscriptions, checks the app for 5–10 minutes with coffee and once in the evening. Phone-first, installs the PWA to her home screen.
- **Goal:** See what is new, read a couple of things, dismiss the noise, save the occasional gem, and close the app without feeling behind.
- **Frustrations:** Unread counts turn reading into a chore. A flat river of posts from high-volume feeds buries personal blogs. She does not want to manage folders or filter rules.
- **What she needs from Calmfeed:** No numbers; a quiet card list; one-swipe dismissal that sticks; a clear difference between "read", "in progress", "read later", "favourite", and "not interested".
- **Success moment:** She dismisses a noisy "weekly roundup" card and it is simply gone — and never returns.

### Jonas — the heavy self-hoster

- **Context:** Runs FreshRSS and the identity provider; subscribes to 150+ feeds, including authenticated feeds, sites with truncated feeds, and niche sources that publish irregularly.
- **Goal:** Keep his reading setup powerful and accurate; add and configure feeds without hunting through settings; trust that state is consistent across devices.
- **Frustrations:** Feed settings are powerful but buried; most alternative frontends are either too slow, too bloated, or give up control to the client.
- **What he needs from Calmfeed:** SSO that just works; a fast reader; full access to feed settings behind progressive disclosure; state that lives durably and synchronises.
- **Success moment:** He pastes a blog URL, sees the right feed candidate, opens *More options* to add HTTP credentials and a content selector, tests it, and adds it — without opening the old FreshRSS interface.

### Sam — the occasional reader

- **Context:** Opens the app once a week or after a holiday. Has 20 subscriptions that are mostly quiet.
- **Goal:** Catch up on the few interesting things without being confronted by a backlog.
- **Frustrations:** Seeing "238 unread" makes them close the app immediately. Articles they know they skipped keep coming back every time they open it.
- **What she needs from Calmfeed:** No unread counts; dismissal that permanently removes things she has already judged; a simple main list that shows what is recent and interesting.
- **Success moment:** She returns after two weeks, sees a calm list of recent unread cards, dismisses a handful, reads two, and leaves without guilt.

---

## Actors

- **Reader** — authenticated person using the app.
- **Administrator** — manages FreshRSS and the identity provider; not a role inside the reader UI.
- **System** — background capabilities the reader relies on: single sign-on, syncing state, and fetching new articles.

---

## Use cases

Each use case is written from the reader's point of view. Main success scenarios are also detailed as flow diagrams in [User flows](README.md).

| Use case | Journeys | Flows | Mocks |
| --- | --- | --- | --- |
| [UC-01](sign-in/use-case.md) Sign in with SSO | — | [F-01](sign-in/flows/app-launch-and-sso.md) | [M-01](sign-in/mocks.md) |
| [UC-02](sign-out/use-case.md) Sign out on a shared device | — | [F-02](sign-out/flows/sign-out.md) | — |
| [UC-03](browse-feed/use-case.md) Browse the Feed calmly | [J1](browse-feed/journeys/daily-calm-read.md), [J2](browse-feed/journeys/return-after-break.md) | [F-03](browse-feed/flows/browse-and-refresh.md) | [M-02](browse-feed/mocks.md), [M-03](browse-feed/mocks.md), [M-04](browse-feed/mocks.md), [M-05](browse-feed/mocks.md), [M-06](browse-feed/mocks.md), [M-16](browse-feed/mocks.md), [M-17](browse-feed/mocks.md), [M-24](browse-feed/mocks.md), [M-27](onboarding/mocks.md), [M-34](browse-feed/mocks.md) |
| [UC-04](show-read/use-case.md) Show or hide read articles | [J1](browse-feed/journeys/daily-calm-read.md), [J2](browse-feed/journeys/return-after-break.md) | [F-04](show-read/flows/show-hide-read.md) | [M-06](show-read/mocks.md) |
| [UC-05](read-article/use-case.md) Read an article | [J1](browse-feed/journeys/daily-calm-read.md), [J2](browse-feed/journeys/return-after-break.md) | [F-05](read-article/flows/read-and-return.md) | [M-09](read-article/mocks.md), [M-25](read-article/mocks.md), [M-29](read-article/mocks.md) |
| [UC-06](mark-unread/use-case.md) Mark an article read or unread | [J1](browse-feed/journeys/daily-calm-read.md) | [F-06](mark-unread/flows/mark-unread.md) | [M-06](show-read/mocks.md), [M-30](read-later/mocks.md) |
| [UC-07](dismiss-article/use-case.md) Dismiss a card with a swipe | [J1](browse-feed/journeys/daily-calm-read.md), [J2](browse-feed/journeys/return-after-break.md), [J3](dismiss-article/journeys/mistake-and-recovery.md), [J6](offline-reading/journeys/offline-commute.md) | [F-07](dismiss-article/flows/dismiss-and-undo.md) | [M-03](dismiss-article/mocks.md), [M-05](dismiss-article/mocks.md), [M-08](dismiss-article/mocks.md) |
| [UC-08](undo-dismissal/use-case.md) Undo a dismissal immediately | [J1](browse-feed/journeys/daily-calm-read.md), [J3](dismiss-article/journeys/mistake-and-recovery.md) | [F-07](dismiss-article/flows/dismiss-and-undo.md) | [M-05](undo-dismissal/mocks.md) |
| [UC-09](dismissed-articles/use-case.md) Browse and restore dismissed articles | [J3](dismiss-article/journeys/mistake-and-recovery.md), [J8](favourites/journeys/favourites-as-shelf.md) | [F-09](dismissed-articles/flows/dismissed-page-and-restore.md) | [M-08](dismissed-articles/mocks.md) |
| [UC-10](star-article/use-case.md) Star / unstar (Favourites) | [J1](browse-feed/journeys/daily-calm-read.md), [J8](favourites/journeys/favourites-as-shelf.md) | [F-08](star-article/flows/star-unstar.md) | [M-02](browse-feed/mocks.md) |
| [UC-11](favourites/use-case.md) Use Favourites | [J1](browse-feed/journeys/daily-calm-read.md), [J8](favourites/journeys/favourites-as-shelf.md) | [F-08](star-article/flows/star-unstar.md), [F-09](dismissed-articles/flows/dismissed-page-and-restore.md) | [M-07](favourites/mocks.md) |
| [UC-13](add-feed/use-case.md) Add a feed quickly (Epoch 1 — deferred) | [J4](add-feed/journeys/add-a-blog.md), [J9](onboarding/journeys/first-five-minutes.md) | [F-11](add-feed/flows/add-feed-quick.md) | [M-12](add-feed/mocks.md), [M-13](add-feed/mocks.md), [M-15](add-feed/mocks.md) |
| [UC-14](add-feed-advanced/use-case.md) Add a feed with advanced feed options (Epoch 1 — deferred) | [J5](add-feed-advanced/journeys/add-protected-feed.md) | [F-12](add-feed-advanced/flows/add-feed-advanced.md) | [M-14](add-feed-advanced/mocks.md) |
| [UC-15](offline-reading/use-case.md) Lose connection while reading | [J6](offline-reading/journeys/offline-commute.md) | [F-14](offline-reading/flows/offline-reading.md), [F-15](cross-cutting/flows/action-failure-and-rollback.md) | [M-17](offline-reading/mocks.md) |
| [UC-16](session-expiry/use-case.md) Session expires mid-task | — | [F-13](session-expiry/flows/session-expiry.md) | [M-18](session-expiry/mocks.md) |
| [UC-17](customise-swipe-actions/use-case.md) Customise swipe actions (future) | — | [F-16](customise-swipe-actions/flows/customise-swipe-actions.md) | — |
| [UC-18](onboarding/use-case.md) First-run onboarding (Epoch 1 — deferred) | [J9](onboarding/journeys/first-five-minutes.md) | [F-17](onboarding/flows/onboarding.md) | [M-19](onboarding/mocks.md), [M-20](onboarding/mocks.md), [M-27](onboarding/mocks.md) |
| [UC-19](feed-content-controls/use-case.md) Use controls to shape Feed content | [J10](feed-content-controls/journeys/taking-control-of-what-appears.md) | [F-18](feed-content-controls/flows/feed-controls.md) | [M-21](feed-content-controls/mocks.md), [M-26](feed-content-controls/mocks.md) |
| [UC-20](source-view/use-case.md) Find a capped or excluded article via Source view | [J10](feed-content-controls/journeys/taking-control-of-what-appears.md) | [F-19](source-view/flows/source-view-and-controls.md) | [M-22](source-view/mocks.md), [M-23](source-view/mocks.md) |
| [UC-21](import-feeds/use-case.md) Import feeds during onboarding (Epoch 1 — deferred if implemented) | [J9](onboarding/journeys/first-five-minutes.md) | [F-20](import-feeds/flows/opml-import.md) | — |
| [UC-22](read-later/use-case.md) Save for later and resume long reads | [J11](read-later/journeys/long-essay.md) | [F-21](read-later/flows/read-later-and-progress.md) | [M-04](read-later/mocks.md), [M-28](read-later/mocks.md), [M-29](read-later/mocks.md), [M-30](read-later/mocks.md) |
| [UC-23](reading-display/use-case.md) Adjust reading display and navigate a long article | — | [F-22](reading-display/flows/reading-settings-and-long-article.md) | [M-31](reading-display/mocks.md), [M-32](reading-display/mocks.md), [M-33](reading-display/mocks.md) |

## Journey index

| Journey | Title |
| --- | --- |
| [J1](browse-feed/journeys/daily-calm-read.md) | Maya's morning coffee (the daily calm read) |
| [J2](browse-feed/journeys/return-after-break.md) | Sam returns after two weeks away |
| [J3](dismiss-article/journeys/mistake-and-recovery.md) | Maya dismisses something by mistake |
| [J4](add-feed/journeys/add-a-blog.md) | Jonas adds a blog from his phone (Epoch 1 — deferred) |
| [J5](add-feed-advanced/journeys/add-protected-feed.md) | Jonas adds a protected, full-content feed (Epoch 1 — deferred) |
| [J6](offline-reading/journeys/offline-commute.md) | Offline commute |
| [J8](favourites/journeys/favourites-as-shelf.md) | Favourites as a shelf, not a queue |
| [J9](onboarding/journeys/first-five-minutes.md) | Maya's first five minutes (onboarding — Epoch 1 deferred) |
| [J10](feed-content-controls/journeys/taking-control-of-what-appears.md) | Sam takes control of what appears |
| [J11](read-later/journeys/long-essay.md) | Maya reads a long essay across two sessions |

## Flow index

| Flow | Title |
| --- | --- |
| [F-01](sign-in/flows/app-launch-and-sso.md) | App launch & SSO sign-in |
| [F-02](sign-out/flows/sign-out.md) | Sign out |
| [F-03](browse-feed/flows/browse-and-refresh.md) | Browse Feed & refresh |
| [F-04](show-read/flows/show-hide-read.md) | Show/hide read |
| [F-05](read-article/flows/read-and-return.md) | Read article & return |
| [F-06](mark-unread/flows/mark-unread.md) | Mark article read / unread |
| [F-07](dismiss-article/flows/dismiss-and-undo.md) | Dismiss + Undo |
| [F-08](star-article/flows/star-unstar.md) | Star / unstar |
| [F-09](dismissed-articles/flows/dismissed-page-and-restore.md) | Dismissed page & Restore |
| [F-11](add-feed/flows/add-feed-quick.md) | Add feed: quick path (Epoch 1 — deferred) |
| [F-12](add-feed-advanced/flows/add-feed-advanced.md) | Add feed: advanced path (Epoch 1 — deferred) |
| [F-13](session-expiry/flows/session-expiry.md) | Session expiry during use |
| [F-14](offline-reading/flows/offline-reading.md) | Offline reading & queued actions |
| [F-15](cross-cutting/flows/action-failure-and-rollback.md) | Action failure & rollback |
| [F-16](customise-swipe-actions/flows/customise-swipe-actions.md) | Future: customise swipe actions |
| [F-17](onboarding/flows/onboarding.md) | Onboarding: Welcome → first feed → success (Epoch 1 — deferred) |
| [F-18](feed-content-controls/flows/feed-controls.md) | Feed controls & First X per feed |
| [F-19](source-view/flows/source-view-and-controls.md) | Source view & Source controls |
| [F-20](import-feeds/flows/opml-import.md) | OPML import (deferred to Epoch 1 if implemented) |
| [F-21](read-later/flows/read-later-and-progress.md) | Read later and reading progress |
| [F-22](reading-display/flows/reading-settings-and-long-article.md) | Reading settings & long-article navigation |

## Journey-to-feature map

| Journey | Features exercised | Requirements |
| --- | --- | --- |
| J1 Morning coffee | Feed, reader, swipe dismiss, swipe read later, star button, undo, progress | FEED, GEST, DIS, FAV, READ, LATER |
| J2 Returning after break | No counts, calm list, dismissal | FEED-01, FEED-02, DIS |
| J3 Mistake & recovery | Undo, Dismissed page, Restore, read-state independence | DIS-02, DIS-07–09 |
| J4 Add blog (Epoch 1 deferred) | Add feed quick flow, discovery chooser, preview | ADD-01–06 |
| J5 Advanced feed (Epoch 1 deferred) | More options, full feed settings, test/preview, rules, feed-derived filtering | ADD-07–10, CUR-12 |
| J6 Offline commute | Offline banner, cached reading, queued actions, rollback | PLAT-02, PLAT-04, FEED-10 |
| J8 Favourites shelf | Favourites page, Show read default, star-button unstar, dismissed exclusion, reading states | FAV-01–05, DIS-03, READ-01–07 |
| J9 First five minutes (Epoch 1 deferred) | Welcome, first feed, success, Start reading; first-list gesture hint remains Epoch 0 | ONB-01–10 |
| J10 Taking control | Feed controls, First X per feed, Include in Feed, Source controls/view, Reset | CUR-01–11 |
| J11 Long essay | Later sections, Read later, in progress, resume, progress line, no counts | READ-01–08, LATER-01–08 |

## Original use-case index

| Use case | Flow | Key screens |
| --- | --- | --- |
| UC-01 Sign in | F-01 | S-01 |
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
| UC-13 Add feed (Epoch 1 — deferred) | F-11 | S-10–S-12, S-14 |
| UC-14 Add feed (Epoch 1 — deferred) | F-12 | S-10–S-14 |
| UC-15 Offline | F-14, F-15 | Cross-cutting |
| UC-16 Session expiry | F-13 | S-02 |
| UC-17 Custom swipe (future) | F-16 | Future settings screen |
| UC-18 First-run onboarding (Epoch 1 — deferred) | F-17 | S-17, S-18, S-10–S-14 |
| UC-19 Shape Feed content | F-18 | S-19, S-20 |
| UC-20 Source view access | F-19 | S-20, S-21 |
| UC-21 OPML import (Epoch 1 — deferred if implemented) | F-20 | S-17, S-03 |
| UC-22 Read later & progress | F-21 | S-23, S-06, S-03 |
| UC-23 Reading display & long articles | F-22 | S-24, S-06, S-03 |
