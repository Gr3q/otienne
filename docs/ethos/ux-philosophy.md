# UX philosophy

UX decisions are grounded in real research or verified evidence, recorded in [Research](../research.md). If evidence contradicts a principle or proposal, raise it and discuss it.

## Principles

### Privacy by design

Calmfeed does not track, profile, advertise to, or optimise engagement for the reader. Feeds, reading state, reading progress, and preferences stay with the chosen backend. This is a core promise, not a settings afterthought; it is stated plainly in the app's purpose and surfaced quietly in Help/Account rather than as a marketing deck. External article sharing is a later convenience; social feeds, comments, and shared discovery are non-goals.

### No unread counts

No numeric unread counts anywhere in the product: not in navigation, page titles, browser/app icons, widgets, or messages. Read state is shown quietly on each card through contrast and a subtle read marker. The only count-like thing allowed is a non-unread-count utility such as the number of characters in a field; avoid numbers elsewhere when a plain state works.

This is a deliberate value choice rooted in personal experience, not an empirical claim that counts harm everyone. Existing RSS-user surveys show many readers value unread counts; badge research is mixed, and there is no direct study of unread counts in feed readers. See [Research](../research.md).

### Menu, not homework

The Feed is a browsable list of recent, non-dismissed cards. It is ordered newest first and is predictable. There is no score, no personalised ranking, and no pressure to clear everything. The end of the list is a natural stopping point.

### No automation over feed or attention

The app never decides on its own to refresh, notify, rank, hide, remove, reorder, mark, or alter content or attention. Every change to what appears, or to what the reader is asked to do, comes from an explicit reader action or a deterministic consequence of one (opening an article marks it read; dismiss removes the card; Undo times out).

Invisible infrastructure is not feed/attention automation and must never make autonomous content decisions: state and preference sync, offline queued-action replay, following the OS theme in System mode, and loading more articles on scroll may operate without a new reader action.

### Dismiss is a real, durable state

Dismissing is distinct from reading, read later, and starring. It does not change reading state, progress, defer state, or star. Dismissed articles are excluded from **every** active list: Feed, Later, Favourites, and Source views. They appear only on the Dismissed page. A dismissed article never resurfaces because the list refreshed or because the publisher updated it.

### Read later is an explicit later queue

Read later is a deliberate save state, not a proxy for unread and not a favourite. Deferring removes an article from the main Feed only (it stays in Source view and Favourites where eligible) and puts it in **Later**, with **Read later** and **In progress** sections. Reading state, progress, star, and dismiss remain independent. Deferring does not mark read, star, or dismiss.

### Reading has a calm middle state

Reading has three states: **unread**, **in progress**, and **read** (finished). Opening an article moves it from unread to in progress rather than immediately marking it read or removing it from Feed. In-progress articles stay in their normal place in Feed (and Later → In progress) until finished. Reaching the end — or an article that fits without scrolling — marks it read; manual Mark as read / Mark as unread is always available. Mark as unread clears saved progress.

Reading position is remembered per article and resumes where the reader stopped, with a quiet progress indicator on started items only. No percentages, timers, streaks, reminders, recommendations, or engagement pressure are derived from it. Progress is state that serves the reader, not a metric that drives the product. Word count and estimated reading time are quiet metadata only — never countdowns, time-left pressure, goals, streaks, or reading statistics — and the visual progress indicator can be hidden while In progress state and resume stay intact.

Reading typography, spacing, width, accessible type/spacing presets, and immersive tap-to-toggle controls live in Account → Reading settings with a live preview. Reader features respect those settings, system scaling, contrast, and reduced motion. Article outline and footnote handling support long-form reading without adding counts or pressure.

### Tags are deferred

Tags are not part of the initial design. Automatic tagging, tag presentation on cards and in Reader, Tag views, Tags sheet, and any manual or automatic editing are deferred under OQ-44 until a clear research-backed direction exists. Do not reintroduce tag UI piecemeal.

### State is durable, per-user and honest about sync

Reading state, reading progress, read later, starred, dismissed, and preferences are durable and scoped to the signed-in user. Read/star/dismissed/deferred/progress state behaves consistently across sessions and across devices when the backend supports it. Preferences (content controls, gesture-hint state, and Epoch 1 onboarding/add-feed context) sync across devices when the backend stores user preferences server-side (for FreshRSS via the optional extension, or on the future self-hosted backend); otherwise they remain local per user on the device. Actions give immediate feedback, survive refreshes, and a mistake can be undone immediately; a dismissal can be restored from the Dismissed page later. See [Backend seam](../foundations/technical/seams/backend.md).

### Calm interaction

No surprising movement. Opening a card and returning keeps your place. A card that becomes read stays in place until the next explicit refresh, even when read cards are hidden. Actions that remove a card are undoable. Destructive-looking confirmations are reserved for things that affect the account, not ordinary reading.

### No notifications or interruptions

The app sends no notifications of any kind — no push, local, OS, badge, email, or in-app alerts — and offers no notification settings. Nothing pulls the reader back to the app or suggests they should be checking it.

This is also a deliberate value choice. Research supports reducing interruptions, but notification-disabling trials did not automatically reduce checking and sometimes increased FOMO or anxiety. Calmfeed keeps no notifications as a product stance and does not claim it as a proven wellbeing cure.

### Your feed stays as you left it

Opening or resuming the app restores the last view exactly: same cards, order, filters, scroll position, and card states. There is no automatic content refresh on open, resume, reconnect, or in the background, and no freshness cue. New articles arrive only when the reader explicitly refreshes. State changes the reader makes on another device may reconcile quietly, but never fetch or insert new content.

### Accessible and fast

Every swipe action has a visible button and keyboard equivalent. Touch targets are at least 44 px. Motion respects *reduce motion*. The interface is usable with a screen reader and keyboard, and feels responsive on a mid-range phone.

### You choose what appears

The reader controls the composition of Feed without guilt or guesswork:

- **Show read** toggles read visibility per page: off hides finished/read articles and keeps unread and in-progress ones.
- **First X per feed** limits how many of the newest eligible articles each source contributes to Feed (off by default; presets and per-source overrides).
- **Include in Feed** keeps a source out of Feed without unsubscribing it.
- **Source view** opens every eligible article from one source, including items beyond a Feed limit.
- **Dismiss**, **Read later**, and **Star** remain per-article choices.

Controls are transparent, reversible, and never delete or mark articles by themselves. See [Content controls](../experience/content-controls.md).

### First-run onboarding is deferred to Epoch 1

Epoch 0 opens directly to Feed for accounts with sources; an account with no sources sees a calm **"No sources yet"** empty state (Refresh / Feed controls). A quiet, dismissible gesture hint appears the first time cards are visible and can be re-found in Help; there is no content-limit question or tutorial. First X per feed lives in Feed controls.

Epoch 1 brings Add feed and first-run onboarding: a calm, visual, brief Welcome screen, the normal Add feed flow, then a First-feed-success page with confirmation and Start reading. It stays skippable with a visible "Skip for now", returning readers with feeds skip it entirely, and there is no mandatory carousel, feature-promotion deck, theme questionnaire, or wall of settings. See [Onboarding](../experience/onboarding.md).
