# Glossary

## Vocabulary

| Term | Definition |
| --- | --- |
| **Source feed** | A subscribed RSS/Atom/etc. feed (an individual subscription). |
| **Feed** | The main card list screen. Capitalised when referring to the screen. |
| **Card** | One article as displayed in a list. |
| **Article** | The content behind a card, opened in the Reader. |
| **Favourites** | The card list of starred, non-dismissed articles. |
| **Later** | The card list with two sections: **Read later** (explicitly deferred articles) and **In progress** (started, unfinished articles not explicitly deferred). |
| **Read later / Deferred** | An explicit save state independent of reading, star, and dismiss. Deferring removes an article from Feed only; it stays in Source and Favourites where eligible and appears in Later. |
| **Dismissed** | The card list of dismissed articles. The only place dismissed cards are shown. |
| **Source view** | A card list filtered to one source feed; shows all eligible items regardless of Feed limits (subject to Show read and Dismissed exclusion). |
| **Read state** | Three values: **Unread** (not meaningfully started), **In progress** (meaningfully scrolled into, not finished), **Read** (finished). An article stays unread at the top until a meaningful scroll (about one viewport); reaching the end (or content fitting without scrolling) or manual Mark as read moves to read. Mark as unread resets to unread and clears saved progress. |
| **Reading progress** | Remembered position within an article, used only to resume and show a quiet progress indicator on started items. No percentages, timers, streaks, or recommendations. |
| **Starred** | Marked as a favourite. Independent of read state, progress, read later, and dismissed. |
| **Dismissed** | Hidden from all active lists including Later. Independent of read state, progress, read later, and starred. |
| **Show read** | A per-list view toggle. Off hides finished/read articles and keeps unread and in-progress ones; on includes read cards dimmed. Never shows dismissed cards outside the Dismissed page. |
| **First X per feed** | A content control limiting how many of the newest eligible articles each source contributes to Feed. Older items remain unread and accessible in Source view. |
| **Include in Feed** | Per-source toggle that removes a source's articles from Feed only, without unsubscribing or muting it. |
| **Privacy by design** | No tracking, no ads, no engagement optimisation, and no behavioural profiling; feeds, state, and progress stay with the chosen backend. |
| **Feed controls** | The sheet where Show read, First X per feed, Include in Feed, and source overrides are managed. Epoch 0 has no Add a feed row (Add feed is Epoch 1). |
| **Tags** | Deferred; removed from the initial design pending a research-backed direction (OQ-08 resolved, OQ-44). |
| **Onboarding** | Epoch 1 first-run experience (deferred with Add feed): Welcome, first feed, confirmation, and Start reading. Epoch 0 has no onboarding flow; the gesture hint appears on the first populated list and can be re-found in Help. |
