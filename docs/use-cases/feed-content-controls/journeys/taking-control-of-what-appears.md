# J10 — Sam takes control of what appears

**Primary use case:** [UC-19](../use-case.md)

**Persona:** Sam, occasional reader · **Duration:** 2 minutes

1. Sam has a few favourite blogs and two very noisy feeds. The Feed feels mixed, so she taps the sliders icon in the top bar → **Feed controls** (S-19).
2. Under **Each feed**, she opens **Newest per feed** and chooses **First 5**. The helper explains that older articles stay unread and are always available from the source. She closes the sheet; after a brief "Feed limit updated", the Feed calmly shows at most 5 newest from each source. There are no numbers telling her what was "hidden".
3. In **Your sources**, she finds one noisy site and opens its Source controls (S-20). She turns **Include in Feed** off. Its articles disappear from Feed, but it remains subscribed and available from its Source view and Favourites where eligible.
4. She opens a quieter blog's Source view by tapping the blog name on one of its cards. Here she sees everything from that source, including older unread articles beyond any limit, with a note: "Feed shows the newest 5 from this source. You're seeing everything here."
5. Later, she decides she wants all articles from that quiet blog in Feed, so in Source controls she sets **Newest per feed** to **All**. Only that source changes.
6. When she wants to start fresh, she opens Feed controls → **Reset presentation settings**, confirms, and limits/inclusion return to defaults; her dismissed articles, stars, and reading progress are untouched.

**Emotional arc:** feeling crowded → agency (simple controls with plain explanations) → confidence that nothing was deleted or lost → calm Feed.

**Design implication:** First X per feed and Include in Feed must feel like presentation choices, not deletion; Source view is the safety net; every label explains the state; no hidden-item or unread counts.

---

## Journey-to-feature map

| Journey | Features exercised | Requirements |
| --- | --- | --- |
| J1 Morning coffee | Feed, reader, swipe dismiss, swipe read later, star button, undo, progress | FEED, GEST, DIS, FAV, READ, LATER |
| J2 Returning after break | No counts, calm list, dismissal | FEED-01, FEED-02, DIS |
| J3 Mistake & recovery | Undo, Dismissed page, Restore, read-state independence | DIS-02, DIS-07–09 |
| J4 Add blog (Epoch 1 deferred) | Add feed quick flow, discovery chooser, preview | ADD-01–06 |
| J5 Advanced feed (Epoch 1 deferred) | More options, full feed settings, test/preview, rules, feed-derived filtering | ADD-07–10, CUR-12 |
| J6 Offline commute | Offline banner, cached reading, queued actions, rollback | PLAT-02, PLAT-04, FEED-10 |
| J8 Favourites shelf | Favourites page, Show read default, unstar undo, dismissed exclusion | FAV-01–05, DIS-03 |
| J9 First five minutes (Epoch 1 deferred) | Welcome, first feed, success, Start reading; first-list gesture hint remains Epoch 0 | ONB-01–10 |
| J10 Taking control | Feed controls, First X per feed, Include in Feed, Source controls/view, Reset | CUR-01–11 |
