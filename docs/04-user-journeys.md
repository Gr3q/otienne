# 04 — User journeys

Journeys describe how Calmfeed feels over time. For screen-level steps and branches, see [05-user-flows.md](05-user-flows.md). For formal actor/system steps, see [03-personas-use-cases.md](03-personas-use-cases.md).

---

## J1 — Maya's morning coffee (the daily calm read)

**Persona:** Maya · **Duration:** 6–8 minutes · **Device:** phone, installed PWA

**Goal:** Catch up on what is new without turning breakfast into a backlog-clearing shift.

| Stage | What Maya does | What she sees / feels | Design response |
| --- | --- | --- | --- |
| Open | Taps the app icon. | Feed appears quickly, already showing cards. There is no number anywhere — no badge on the icon, no count in the header. | Cached cards first; quiet refresh; no counts in title/icon/header. |
| Scan | Scrolls down the newest-first list. | Titles are readable; source and time are small; tags give a hint of topic. Read cards are not cluttering the list (Show read is off). | Clean card hierarchy; no thumbnails fighting for attention; no metrics. |
| Decide | Opens one article about typography. | Reader opens calmly; the article is marked read. Back returns to the exact spot; the card is now dimmed in place instead of vanishing. | Mark read on open; hold card in place; preserve scroll. |
| Dismiss | Swipes left on a "weekly roundup" card from a high-volume feed. | A soft "Dismiss" label is revealed as the card moves, then it slides away. A small toast says "Dismissed · Undo". | Left swipe dismiss; threshold + underlay; undo; dismissal doesn't mark it read. |
| Save | Swipes right on a thoughtful essay. | Star fills in the card header. Card stays put. | Right swipe star; visible state; no jolt. |
| Wrap up | Scrolls to the end; the list simply ends. | "That's everything for now." No count of what remains; no guilt. | No infinite list that loops or demands; natural end; no unread counts. |
| Return later | Opens Favourites when she has time to read the essay. | Essay is there, readable and star-marked; it can be opened and read later. | Favourites library; show read default on. |

**Emotional arc:** mild curiosity → relaxed scanning → satisfaction at easy dismissal → calm closure.

**Success:** Maya closes the app without thinking "I'm behind". The noise she dismissed is gone; the thing she loved is saved.

---

## J2 — Sam returns after two weeks away

**Persona:** Sam · **Duration:** 4 minutes · **Device:** phone

**Goal:** Re-enter after a break without being scared off by a backlog.

1. Sam opens the app. There is no "237 unread" badge; the Feed shows recent non-dismissed cards, newest first.
2. The top of the list has a mix of new posts; older unread posts follow as Sam scrolls. Nothing shouts "you missed this".
3. Sam skims titles, opens one, dismisses three recurring series they know they will never read, and swipes right on one article to read later.
4. Each dismissal slides away with Undo. Sam does not worry about accidentally dismissing something and **Undo** is right there. Even later, Dismissed keeps a record.
5. Sam closes the app after eight cards. No backlog has grown; no number has followed them around.

**Emotional arc:** hesitation → relief (no count) → agency (dismissing is easy) → comfortable stopping point.

**Design implication:** Dismissal must be permanent enough to trust, but recoverable enough to try. Never re-show dismissed items in the Feed.

---

## J3 — Maya dismisses something by mistake

**Persona:** Maya · **Duration:** 15 seconds

1. Maya swipes left on a card she meant to open. It disappears and a toast appears: **"Dismissed · Undo"**.
2. She taps Undo within the toast window. The card returns to its original position; nothing else changes about its read/star state.
3. A week later she remembers another article she dismissed deliberately. She opens **Dismissed** from the bottom navigation. There it is, still unread, with its tags.
4. She taps **Restore**. The card slides out of Dismissed with an Undo toast and returns to Feed and, if starred, Favourites. Its unread state was preserved because dismissing never marked it read.

**Design implication:** Undo for immediate mistakes; Dismissed page for deliberate recovery later. Dismissing must not alter read state.

---

## J4 — Jonas adds a blog from his phone

**Persona:** Jonas · **Duration:** ~45 seconds · **Device:** phone

1. Jonas is reading a blog post in his browser. He copies the site URL and switches to Calmfeed.
2. He taps **+** in the Feed top bar. The Add feed sheet opens with the URL field focused.
3. He pastes the address and taps **Continue**. A brief "Looking for a feed…" state appears.
4. The site advertises two feeds (posts and comments). The app shows a chooser: "Posts" with the site URL and a short description, and "Comments". The first is clearly right.
5. He selects Posts. Preview shows the feed's title, site, description, and two recent post titles as confirmation. He can rename it, or keep it. He picks a category ("Reading") — or creates "Reading" inline since it does not exist yet.
6. He taps **Add feed**. A short loading state, then a success screen: "Added to Reading" with **Done** and **Add another**.
7. He taps Done and returns to Feed. On the next refresh the new source's posts can appear; nothing jumps mid-scroll.

**Emotional arc:** low effort → confidence that the right feed was found → feel in control.

---

## J5 — Jonas adds a protected, full-content feed (long-term)

**Persona:** Jonas · **Duration:** 2–3 minutes · **Device:** desktop browser

1. He opens Add feed, enters a subscription URL, and reaches the Preview.
2. The preview shows a login-required notice or he knows this site needs credentials. He opens **More options**.
3. Under **Access & fetching** he expands HTTP credentials, enters username/password, and taps **Test access**. A confirmation shows the feed can be read. A timeout, user-agent, or SSL option is available with plain-language help.
4. Under **Content & cleanup** he enables full-article retrieval, enters a CSS selector for the article body and another to remove the comments block. He taps **Preview** and sees sample extracted content.
5. Under **Refresh & archiving** he sets the feed to a longer refresh interval and keeps the default archive policy.
6. Under **Rules & tags** he optionally adds a simple rule: posts whose title contains "Open Thread" are marked read (or tagged), with a preview of matching existing items.
7. He taps **Add feed**. Success confirms the feed and that advanced settings were saved. If anything was missing, an inline summary points to the field without losing anything he typed.

**Design implication:** power exists behind progressive disclosure. The common path never requires knowing what a CSS selector is.

---

## J6 — Offline commute

**Persona:** Maya · **Duration:** 20 minutes on a train with no signal

1. She opens the installed app in a tunnel. The Feed shows cached cards and a slim banner: **"Offline — showing saved articles"**.
2. She reads two cached articles. Opening them marks them read locally; they stay dimmed in place.
3. She swipes left on a card and right on another. Both respond instantly. The removed card has an undo toast; the star fills. They carry a subtle pending indication.
4. Back above ground, the app reconnects: the banner clears and the queued read/star/dismiss changes settle quietly. Nothing is duplicated.
5. If one action had failed to save, the affected card would restore with a short explanation and a Retry option rather than lying about its state.

**Design implication:** reading and triage never block on connectivity; pending state is honest; rollbacks are visible.

---

## J7 — A tag leads to a useful reading trail

**Persona:** Maya · **Duration:** 3 minutes

1. On a card, Maya notices a chip: `#design`.
2. She taps it. A Tag view opens, titled `#design`, showing non-dismissed articles from several feeds that carry the tag, newest first, in the same calm card layout.
3. She dismisses one, stars another, opens a third — all controls behave exactly as in Feed. No unread counts appear here either.
4. Later, she taps the tag icon in the top bar. A Tags sheet lists every tag alphabetically, searchable, with no counts. She searches "typo" and selects `#typography`.
5. Dismissed articles never appear in either tag view.

**Long-term:** automatic tagging improves in coverage and cross-feed consistency; the same UI keeps working. Community/extended tagging simply changes which tags arrive.

---

## J8 — Favourites as a shelf, not a queue

**Persona:** Sam · **Duration:** occasional

1. Sam opens Favourites from the bottom navigation. Starred cards are there — read and unread mixed, because Show read defaults to on here.
2. One favourite is read; its title is muted with a subtle Read marker. Another is unread and full contrast.
3. Sam opens the unread one. It remains in Favourites after being read (with Show read on) marked as read.
4. Sam decides she no longer needs one bookmarked item and swipes right to unstar it. It slides away with an Undo toast.
5. If she had dismissed a favourite on Feed, it would also vanish from Favourites — because dismissed means hidden everywhere except Dismissed — and its star would still be waiting if she restores it.

**Design implication:** Favourites is a deliberate library. Dismissal overrides list membership everywhere except the Dismissed page; undo and restore keep it safe.

---

## J9 — Maya's first five minutes (onboarding)

**Persona:** Maya, first time · **Device:** phone, installed PWA

1. Maya signs in with her organisation account (SSO). The app opens to **Welcome** (S-17): "A quieter way to read." Three quiet points: No unread counts · Swipe left to dismiss · Swipe right to star. One clear button: **Add your first feed**. She can tap **Maybe later**.
2. She taps **Add your first feed**, pastes her favourite blog's address, sees "Looking for a feed…", then a preview with the blog name, description, and recent titles.
3. She taps **Add feed**. Instead of a cold empty screen, she sees **"Your first feed is in."** with the feed name and a small, calm gesture hint: swipe left to dismiss what she doesn't want, swipe right to star what she loves, tap to read. A note reminds her every card also has buttons.
4. She sees an optional question: **"How much from each feed?"** with **Everything** preselected, plus First 5 / First 10. She is curious about a calmer feed and taps First 5; the note says she can change it anytime in Feed controls.
5. She taps **Start reading**. The Feed opens with her first blog's newest cards (up to 5 if available). No counts, no confetti, no tutorial overlay. If no articles have arrived yet, a calm "Your feed is ready" state explains they'll show up after the next refresh.
6. Later, when she wants more from a quieter blog, she can open Feed controls and adjust it. Nothing she did in onboarding is permanent or hidden.

**Emotional arc:** cautious curiosity → pleasant, quiet welcome → quick win (feed added) → feeling in control before reading begins.

**Success:** Maya reaches a real Feed with a real feed added in about a minute, knows the two novel gestures exist, and was not forced through a carousel or a settings interview.

---

## J10 — Sam takes control of what appears

**Persona:** Sam, occasional reader · **Duration:** 2 minutes

1. Sam has a few favourite blogs and two very noisy feeds. The Feed feels mixed, so she taps the sliders icon in the top bar → **Feed controls** (S-19).
2. Under **Each feed**, she opens **Newest per feed** and chooses **First 5**. The helper explains that older articles stay unread and are always available from the source. She closes the sheet; after a brief "Feed limit updated", the Feed calmly shows at most 5 newest from each source. There are no numbers telling her what was "hidden".
3. In **Your sources**, she finds one noisy site and opens its Source controls (S-20). She turns **Include in Feed** off. Its articles disappear from Feed, but it remains subscribed and available from its Source view and from Tag views.
4. She opens a quieter blog's Source view by tapping the blog name on one of its cards. Here she sees everything from that source, including older unread articles beyond any limit, with a note: "Feed shows the newest 5 from this source. You're seeing everything here."
5. Later, she decides she wants all articles from that quiet blog in Feed, so in Source controls she sets **Newest per feed** to **All**. Only that source changes.
6. When she wants to start fresh, she opens Feed controls → **Reset presentation settings**, confirms, and limits/inclusion return to defaults; her dismissed articles, stars, and reading progress are untouched.

**Emotional arc:** feeling crowded → agency (simple controls with plain explanations) → confidence that nothing was deleted or lost → calm Feed.

**Design implication:** First X per feed and Include in Feed must feel like presentation choices, not deletion; Source view is the safety net; every label explains the state; no hidden-item or unread counts.

---

## Journey-to-feature map

| Journey | Features exercised | Requirements |
| --- | --- | --- |
| J1 Morning coffee | Feed, reader, swipe dismiss, swipe star, undo | FEED, GEST, DIS, FAV, READ |
| J2 Returning after break | No counts, calm list, dismissal | FEED-01, FEED-02, DIS |
| J3 Mistake & recovery | Undo, Dismissed page, Restore, read-state independence | DIS-02, DIS-07–09 |
| J4 Add blog | Add feed quick flow, discovery chooser, preview, category | ADD-01–06 |
| J5 Advanced feed | More options, full feed settings, test/preview, rules | ADD-07–10 |
| J6 Offline commute | Offline banner, cached reading, queued actions, rollback | PLAT-02, PLAT-04, FEED-10 |
| J7 Tag trail | Auto-tags, tag chips, Tag view, Tags sheet | TAG-01–06 |
| J8 Favourites shelf | Favourites page, Show read default, unstar undo, dismissed exclusion | FAV-01–05, DIS-03 |
| J9 First five minutes | Welcome, first feed, success, gesture hint, optional First X choice | ONB-01–06 |
| J10 Taking control | Feed controls, First X per feed, Include in Feed, Source controls/view, Reset | CUR-01–11 |
