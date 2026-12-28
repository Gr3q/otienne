# 03 — Personas & use cases

## Personas

### Maya — the calm daily reader

- **Context:** 35–50 subscriptions, checks the app for 5–10 minutes with coffee and once in the evening. Phone-first, installs the PWA to her home screen.
- **Goal:** See what is new, read a couple of things, dismiss the noise, save the occasional gem, and close the app without feeling behind.
- **Frustrations:** Unread counts turn reading into a chore. A flat river of posts from high-volume feeds buries personal blogs. She does not want to manage folders or filter rules.
- **What she needs from Calmfeed:** No numbers; a quiet card list; one-swipe dismissal that sticks; a clear difference between "read", "favourite", and "not interested"; tags that help without asking her to file anything.
- **Success moment:** She dismisses a noisy "weekly roundup" card and it is simply gone — and never returns.

### Jonas — the heavy self-hoster

- **Context:** Runs FreshRSS and the identity provider; subscribes to 150+ feeds, including authenticated feeds, sites with truncated feeds, and niche sources that publish irregularly.
- **Goal:** Keep his reading setup powerful and accurate; add and configure feeds without hunting through FreshRSS settings; trust that state is consistent across devices.
- **Frustrations:** Tagging and filtering require manual work in a clunky PHP interface; feed settings are powerful but buried; most alternative frontends are either too slow, too bloated, or give up control to the client.
- **What he needs from Calmfeed:** SSO that just works; automatic, sensible tags; a fast reader; full access to FreshRSS feed options behind progressive disclosure; state that lives durably and synchronises.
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
- **Administrator** — manages FreshRSS, the identity provider, and automatic tagging; not a role inside the reader UI.
- **System** — background capabilities the reader relies on: single sign-on, syncing state, fetching new articles, and assigning automatic tags.

---

## Use cases

Each use case is written from the reader's point of view. Main success scenarios are also detailed as flow diagrams in [05-user-flows.md](05-user-flows.md).

### UC-01 — Sign in with SSO

- **Actor:** Reader
- **Goal:** Enter the app using the organisation's existing identity.
- **Preconditions:** The reader has an active FreshRSS account linked to the organisation's identity provider.
- **Trigger:** Opens the app without an active session.
- **Main scenario:**
  1. App shows a brief "Signing you in…" page.
  2. App redirects to the identity provider.
  3. Reader authenticates (and completes MFA if required by the IdP).
  4. App returns to the Feed (or the originally requested page) and shows the reader's articles.
- **Extensions:**
  - *2a. Already signed in:* skips the redirect and opens the Feed.
  - *3a. Reader cancels or is denied:* app explains sign-in was not completed with a Try again action.
  - *4a. Account not set up / disabled:* app explains access is not available and tells them who to contact.
  - *4b. Network fails during redirect/callback:* app shows a retry state without showing private content.
- **Postconditions:** Reader is authenticated; no account is created inside the app.

### UC-02 — Sign out on a shared device

- **Actor:** Reader
- **Goal:** Leave the app safely on a shared device.
- **Preconditions:** Reader is signed in.
- **Trigger:** Opens the account menu and chooses Sign out.
- **Main scenario:**
  1. Confirmation explains sign-out also removes cached content from this device.
  2. Reader confirms.
  3. App clears cached articles, settings, and queued actions, signs out of the identity provider, and shows the signed-out screen.
- **Extensions:** Reader cancels → remains signed in, nothing changes.
- **Postconditions:** No previous user's article content is visible without signing in again.

### UC-03 — Browse the Feed calmly

- **Actor:** Reader
- **Goal:** See recent, non-dismissed articles without pressure or counts.
- **Preconditions:** Signed in; at least one feed may or may not be subscribed.
- **Trigger:** Opens the app or selects Feed.
- **Main scenario:**
  1. Reader sees the Feed with cards newest first (or an onboarding empty state if no feeds exist).
  2. Each card shows source, time, title, optional excerpt, tags, star control, and overflow menu. No unread counts appear.
  3. Reader scrolls; more cards load progressively.
  4. At the end of the list, the list simply ends.
- **Extensions:**
  - *1a. Cached content exists:* shown immediately while refreshing.
  - *2a. No articles match the current view:* calm empty state with guidance ("No new articles", Show read, Add feed as appropriate).
  - *3a. Loading fails:* error message with Try again and cached content if available.
  - *3b. Offline:* cached cards shown with an offline banner; actions queue.
- **Postconditions:** Reader can scan available articles; no numeric unread state is introduced.

### UC-04 — Show or hide read articles

- **Actor:** Reader
- **Goal:** Control whether already-read articles are included in a list.
- **Preconditions:** On any card list page.
- **Trigger:** Taps the Show read toggle in the top bar.
- **Main scenario:**
  1. Toggle changes between off (hide read) and on (show read).
  2. The list updates immediately in place: read cards disappear when off, appear dimmed with a Read marker when on.
  3. The setting is remembered for that page.
- **Extensions:** Toggling while scrolled preserves position on the nearest visible card; if the list becomes empty, show the appropriate empty state.
- **Postconditions:** Dismissed cards remain hidden regardless of this toggle (outside the Dismissed page).

### UC-05 — Read an article

- **Actor:** Reader
- **Goal:** Read an article and have it count quietly as read.
- **Preconditions:** A card is visible.
- **Trigger:** Taps the card.
- **Main scenario:**
  1. Reader opens; title, source, time, all tags, content, and Open original are shown.
  2. Opening marks the article read.
  3. Reader taps Back.
  4. Previous list is shown at the same position; the opened card is now dimmed with a Read marker and remains in place until the next natural list refresh.
- **Extensions:**
  - *1a. Content unavailable offline:* reader opens with cached content or a clear explanation; read state still updates; Open original may require connectivity.
  - *3a. Article is later marked unread from the reader menu:* read state flips back; card style updates.
- **Postconditions:** Article is read; list state/scroll preserved.

### UC-06 — Mark an article unread (or read later)

- **Actor:** Reader
- **Goal:** Keep something unread for later, or undo an accidental read.
- **Preconditions:** Article is read (or currently open).
- **Trigger:** Chooses Mark unread from Reader More menu or from a read card's overflow menu.
- **Main scenario:**
  1. Action applies immediately.
  2. Card loses the Read marker and returns to full-contrast unread style.
  3. On the next list load with Show read off, the card remains visible because it is unread.
- **Extensions:** If the action fails, the read state reverts and an error message appears.
- **Postconditions:** Article is unread and behaves as a read-later item (stays in Feed).

### UC-07 — Dismiss a card with a swipe

- **Actor:** Reader
- **Goal:** Remove an unwanted card from all active lists quickly.
- **Preconditions:** A non-dismissed card is visible in Feed, Favourites, or a Tag view.
- **Trigger:** Reader swipes the card left past the threshold (or uses the card's overflow menu → Dismiss).
- **Main scenario:**
  1. While dragging, a Dismiss underlay with icon and label is revealed; the card follows the finger.
  2. On release past the threshold, the card animates out of the list.
  3. An Undo snackbar appears for about 6 seconds.
  4. The article is marked dismissed without changing its read or star state.
  5. The card is absent from Feed, Favourites, and all Tag views.
- **Extensions:**
  - *1a. Drag released below threshold:* card returns to rest; nothing changes.
  - *3a. Reader taps Undo:* card returns to its original position with its previous state.
  - *2a. Reader started from Reader menu:* Reader closes to the list where the card is removed; same Undo toast.
  - *Offline/failure:* card is removed optimistically with pending state; if the change cannot be saved, it returns with an error and can be retried.
- **Postconditions:** Article is dismissed, durable and synced; accessible only via Dismissed page after Undo expires.

### UC-08 — Undo a dismissal immediately

- **Actor:** Reader
- **Goal:** Recover from an accidental dismiss.
- **Preconditions:** A dismiss action just occurred and the Undo snackbar is still visible.
- **Trigger:** Taps Undo.
- **Main scenario:**
  1. Card returns to the list position and page it was removed from (or the current list if navigated away within the window and the card belongs there).
  2. Dismissed state is reverted; read/star state is unchanged.
  3. Snackbar dismisses.
- **Extensions:** If Undo itself fails, card stays restored locally and an error explains retry; or reverts consistently (product rule: show error and keep a way to retry restoring from Dismissed page).
- **Postconditions:** Article is no longer dismissed.

### UC-09 — Browse and restore dismissed articles

- **Actor:** Reader
- **Goal:** Revisit something previously dismissed and optionally bring it back.
- **Preconditions:** At least one dismissed article may exist.
- **Trigger:** Selects Dismissed from navigation.
- **Main scenario:**
  1. Dismissed page shows dismissed cards (same card layout; Show read defaults to on).
  2. Reader taps Restore (button/menu or contextual left swipe).
  3. Card is removed from Dismissed with an Undo snackbar.
  4. The article returns to Feed (if unread or Show read on when read) and to Favourites if starred; read/star states are unchanged.
- **Extensions:**
  - *1a. No dismissed articles:* empty state explains what Dismissed is and how cards get here.
  - *1b. Reader stars/unstars a dismissed card:* star icon updates and persists; card stays on Dismissed.
- **Postconditions:** Article is active again; Undo can re-dismiss briefly.

### UC-10 — Star / unstar (Favourites)

- **Actor:** Reader
- **Goal:** Save interesting articles or remove them from favourites.
- **Preconditions:** A non-dismissed card is visible; or a dismissed card on Dismissed page can be starred too.
- **Trigger:** Swipe right (Star/Unstar), tap star button, or use overflow/Reader menu.
- **Main scenario:**
  1. Star toggles immediately; icon fills/unfills.
  2. On Feed/Tag/Dismissed, the card stays in place.
  3. On Favourites, unstarring removes the card with Undo.
- **Extensions:** Failure rolls back icon and shows a brief message; offline taps queue.
- **Postconditions:** Starred state is durable and reflected on Favourites page.

### UC-11 — Use Favourites

- **Actor:** Reader
- **Goal:** Find saved articles.
- **Preconditions:** Starred, non-dismissed articles exist.
- **Trigger:** Selects Favourites from navigation.
- **Main scenario:**
  1. Favourites shows starred, non-dismissed cards newest first; Show read defaults to on.
  2. Reader can open articles, toggle read, unstar, or dismiss with the same controls as Feed; dismissed cards disappear from Favourites too.
- **Extensions:** Empty state explains starring.
- **Postconditions:** List reflects starred, non-dismissed state.

### UC-12 — Explore automatic tags

- **Actor:** Reader
- **Goal:** See automatic tags and find articles by topic across feeds.
- **Preconditions:** Some articles have tags.
- **Trigger:** Taps a tag chip on a card/reader, or opens the Tags index.
- **Main scenario:**
  1. Tapping a chip opens the Tag view for that tag: non-dismissed cards from all feeds newest first, with the normal controls and Show read behavior.
  2. Tapping the tag icon in the top bar opens the Tags sheet: alphabetical/searchable list of all tags, no counts.
  3. Selecting a tag opens its Tag view.
- **Extensions:**
  - *Tag not yet on a new article:* card simply shows fewer/no chips; tagging updates appear without moving cards.
  - *Tag has no visible articles (e.g., all dismissed/hidden by Show read):* empty state with Show read guidance where relevant.
  - *Dismissed articles:* never shown in Tag view.
- **Postconditions:** Reader can browse by tag without managing tags.

### UC-13 — Add a feed quickly (common path)

- **Actor:** Reader
- **Goal:** Subscribe to a website's feed in under a minute.
- **Preconditions:** Signed in.
- **Trigger:** Taps "+" in top bar (or Add feed in an empty state).
- **Main scenario:**
  1. Reader enters or pastes a site/feed address and confirms.
  2. App shows "Looking for a feed…".
  3. One feed is found → Preview shows feed title, site, feed address, description, sample items, editable name, category (existing or create new).
  4. Reader taps Add feed.
  5. Success state confirms the feed and offers Done and Add another.
- **Extensions:**
  - *Multiple feeds found:* chooser lists candidates; selecting one goes to Preview.
  - *No feed found:* explanation with guidance to try the direct feed address or another URL; form stays editable.
  - *Already subscribed:* duplicate message with Done; no duplicate created.
  - *Invalid/unreachable/blocked address:* inline error with Try again / Edit address.
  - *Add fails:* inline error after the button stops loading; entered data preserved for retry.
- **Postconditions:** New source feed is subscribed; appears in Feed on next refresh; no partial subscription on failure.

### UC-14 — Add a feed with advanced FreshRSS options (long-term path)

- **Actor:** Reader (typically Jonas)
- **Goal:** Add an authenticated, custom-parsed, or otherwise advanced feed with parity to FreshRSS feed settings.
- **Preconditions:** Triggered from Add feed premium path ("More options") or Edit feed later.
- **Main scenario:**
  1. Reader starts from Add feed, enters URL, gets to Preview.
  2. Expands **More options** and sees grouped sections: Details, Access & fetching, Refresh & archiving, Content & cleanup, Rules & tags.
  3. Reader expands only what they need; helper text explains each setting and sensible defaults remain visible.
  4. Uses Test/Preview where offered (e.g., credentials, content selector) to validate.
  5. Reader adds the feed; success; advanced settings applied.
- **Extensions:**
  - *Validation error* on an advanced field: inline message next to field, focus moves there, summary shown near Add button.
  - *Editing existing feed:* same form opens with saved values; Reset to defaults available; saving confirms.
  - *Unsubscribe later:* requires confirmation and explains effect (not undoable except re-adding).
- **Postconditions:** Feed is subscribed/updated with all specified options; common users never see advanced fields unless they expand More options.

### UC-15 — Lose connection while reading

- **Actor:** Reader
- **Goal:** Keep reading cached articles and have actions applied later.
- **Preconditions:** App was used online before, so content is cached; connection drops.
- **Trigger:** Device goes offline during use.
- **Main scenario:**
  1. List remains visible with a small Offline banner ("Offline — showing saved articles").
  2. Reader can open cached articles.
  3. Dismiss/star/read actions apply optimistically with a pending indicator; Undo still works locally.
  4. When online returns, banner disappears and queued changes sync; no repeated actions.
  5. If sync fails, the affected card restores/rolls back with an explanation.
- **Extensions:** Opening an uncached article offline shows a clear unavailable state with Retry/Open original when online.
- **Postconditions:** Reading continues calmly; changes reconcile when online.

### UC-16 — Session expires mid-task

- **Actor:** Reader
- **Goal:** Continue after SSO session expiry without losing context.
- **Preconditions:** Reader signed in, using app; session expires in background.
- **Trigger:** Next action requires a valid session.
- **Main scenario:**
  1. App preserves current screen/input state.
  2. App shows "Your session expired. Sign in again to continue." with Sign in.
  3. Sign-in completes via SSO; app returns to the exact context (e.g., open article or half-filled Add feed URL/advanced form).
  4. The pending action either continues or is clearly shown as not yet applied; no silent loss.
- **Extensions:** Reader cancels → remains on a read-only view if cached? (Decision: keep current screen visible but actions prompt again; cached content remains visible until sign-out.)
- **Postconditions:** Reader resumes without losing work.

### UC-17 — Customise swipe actions (future)

- **Actor:** Reader
- **Goal:** Assign different actions to the two horizontal swipe directions.
- **Preconditions:** Feature enabled in a future release.
- **Trigger:** Settings → Swipe actions.
- **Main scenario:**
  1. Reader sees the two gesture slots (left, right) with current assignments and available actions (Dismiss/Restore contextually, Star, Mark read/unread, Open original; future actions may be added).
  2. Reader changes assignments; a preview explains contextual differences (e.g., Dismissed page left slot = Restore).
  3. Existing card gestures use the new mapping immediately.
- **Extensions:** Reset to defaults restores Dismiss/Star.
- **Postconditions:** Gesture mapping is consistent; non-gesture controls remain available for every action.

---

## Use case → flow/screen index

| Use case | Flow | Key screens |
| --- | --- | --- |
| UC-01 Sign in | F-01 | S-01 |
| UC-02 Sign out | F-02 | S-09 |
| UC-03 Browse Feed | F-03 | S-03 |
| UC-04 Show/hide read | F-04 | S-03, S-04, S-05, S-07 |
| UC-05 Read article | F-05 | S-06 |
| UC-06 Mark unread | F-06 | S-06, S-03 |
| UC-07 Dismiss | F-07 | S-03, S-04, S-05, S-06, S-07 |
| UC-08 Undo dismiss | F-07 | Snackbar on any list |
| UC-09 Dismissed page | F-09 | S-05 |
| UC-10 Star/unstar | F-08 | S-03, S-04, S-06 |
| UC-11 Favourites | F-08, F-09 | S-04 |
| UC-12 Tags | F-10 | S-07, S-08 |
| UC-13 Add feed (quick) | F-11 | S-10–S-12, S-14 |
| UC-14 Add feed (advanced) | F-12 | S-10–S-14 |
| UC-15 Offline | F-14, F-15 | Cross-cutting |
| UC-16 Session expiry | F-13 | S-02 |
| UC-17 Custom swipe (future) | F-16 | Future settings screen |
