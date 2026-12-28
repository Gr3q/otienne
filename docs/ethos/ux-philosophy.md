# UX philosophy

UX decisions are grounded in real research or verified evidence, recorded in [Research](../research.md). If evidence contradicts a principle or proposal, raise it and discuss it.

## Principles

### No unread counts

No numeric unread counts anywhere in the product: not in navigation, page titles, tag lists, browser/app icons, widgets, or messages. Read state is shown quietly on each card through contrast and a subtle read marker. The only count-like thing allowed is a non-unread-count utility such as the number of characters in a field; avoid numbers elsewhere when a plain state works.

This is a deliberate value choice rooted in personal experience, not an empirical claim that counts harm everyone. Existing RSS-user surveys show many readers value unread counts; badge research is mixed, and there is no direct study of unread counts in feed readers. See [Research](../research.md).

### Menu, not homework

The Feed is a browsable list of recent, non-dismissed cards. It is ordered newest first and is predictable. There is no score, no personalised ranking, and no pressure to clear everything. The end of the list is a natural stopping point.

### No automation over feed or attention

The app never decides on its own to refresh, notify, rank, hide, remove, reorder, mark, or alter content or attention. Every change to what appears, or to what the reader is asked to do, comes from an explicit reader action or a deterministic consequence of one (opening an article marks it read; dismiss removes the card; Undo times out).

Invisible infrastructure is not feed/attention automation and must never make autonomous content decisions: automatic tags, state and preference sync, offline queued-action replay, following the OS theme in System mode, and loading more articles on scroll may operate without a new reader action.

### Dismiss is a real, durable state

Dismissing is distinct from reading. It does not change an article's read/unread state. Dismissed articles are excluded from **every** active list: Feed, Favourites, Tag views, and Source views. They appear only on the Dismissed page. A dismissed article never resurfaces because the list refreshed or because the publisher updated it.

### Read later is unread

There is no separate read-later flag. To keep something for later, do not open it; it stays unread and remains in the Feed. Starring is for favourites, not a reading queue, and Favourites can contain both read and unread items.

### Tags are automatic and cross-feed

Tags are assigned automatically. They appear on cards and in the reader. Tapping a tag opens a Tag view: the same card list, filtered to that tag, across all sources. The same tag name means the same concept everywhere. Users are never required to tag, file, or maintain a taxonomy.

### State is durable, per-user and honest about sync

Read, starred, dismissed, tags, and preferences are durable and scoped to the signed-in user. Read/star/dismissed/tag state behaves consistently across sessions and across devices when the backend supports it. Preferences (content controls, onboarding choices) sync across devices when the backend stores user preferences server-side (for FreshRSS via the optional extension, or on the future self-hosted backend); otherwise they remain local per user on the device. Actions give immediate feedback, survive refreshes, and a mistake can be undone immediately; a dismissal can be restored from the Dismissed page later. See [Backend seam](../foundations/technical/seams/backend.md).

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

- **Only unread / Show read** toggles read visibility per page.
- **First X per feed** limits how many of the newest articles each source contributes to Feed (off by default; presets and per-source overrides).
- **Include in Feed** keeps a source out of Feed without unsubscribing it.
- **Source view** opens every eligible article from one source, including items beyond a Feed limit.
- **Dismiss** and **Star** remain per-article choices; **Tags** filter across sources.

Controls are transparent, reversible, and never delete or mark articles by themselves. See [Content controls](../experience/content-controls.md).

### Onboarding is part of the product

The first experience is calm, visual, and brief: a single Welcome screen, the normal Add feed flow, then a First-feed-success page with confirmation and Start reading. A quiet, dismissible gesture hint appears the first time cards are visible and can be re-found in Help; there is no content-limit question or tutorial. First X per feed lives in Feed controls. No mandatory carousel, no feature-promotion deck, no theme questionnaire, no wall of settings. It can be skipped with a visible "Maybe later" and returning readers with feeds skip it entirely. See [Onboarding](../experience/onboarding.md).
