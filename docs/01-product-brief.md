# 01 — Product brief

## Problem

Feed readers often recreate the stress of an overflowing inbox:

- Unread counts create a sense of debt. Every number is a task you did not finish, and the number only goes up while you are away.
- A flat river of every recent article lets the noisiest publisher dominate attention.
- Managing subscriptions and filters is cumbersome; doing nothing makes the experience worse.
- The only actions are "read" and "unread". There is no clean way to say "I saw this and I never want to see it again" without pretending you read it.

The reference article, [Why people don't use RSS readers](https://dynomight.net/feed-readers/), frames this as *phantom obligation*. Its first law: **thou shalt not have unread counts**. It also argues for calm, menu-like browsing, lightweight triage, and curation that does not feel like homework.

## Product vision

**Calmfeed is a quiet, fast PWA reader for FreshRSS that behaves like a menu of interesting things, not a list of obligations.**

It gives you three honest actions on any article:

| Action | Meaning | What happens |
| --- | --- | --- |
| **Read** | "I'm interested." | Opening an article marks it read. It can be shown or hidden with the *Show read* view filter. |
| **Star** | "I love this / keep this." | The article appears on the Favourites page. |
| **Dismiss** | "Not for me." | The article disappears from every active list immediately and permanently, except the Dismissed page. It is not marked read. |

And leaving something unread is simply **read later**. There is no separate queue to manage.

Automatic tagging adds useful metadata without asking the reader to file anything. Tags can be tapped to explore a subject across all feeds.

## Target users

1. **The calm daily reader** — checks their feeds once or twice a day on a phone, dislikes backlog pressure, wants to skim, dismiss noise, and save a few things.
2. **The heavy self-hoster** — maintains FreshRSS, subscribes to many sources, cares about accurate tags, authenticated feeds, and full feed settings.
3. **The occasional reader** — opens the app after days or weeks away, needs to dip in without a wall of guilt, and benefits most from persistent dismissal.

## Principles

### 1. No unread counts

No numeric unread counts anywhere in the product: not in navigation, page titles, tag lists, browser/app icons, widgets, or messages. Read state is shown quietly on each card through contrast and a subtle read marker. The only count-like thing allowed is a non-unread-count utility such as the number of characters in a field; avoid numbers elsewhere when a plain state works.

### 2. Menu, not homework

The Feed is a browsable list of recent, non-dismissed cards. It is ordered newest first and is predictable. There is no score, no personalised ranking, and no pressure to clear everything. The end of the list is a natural stopping point.

### 3. Dismiss is a real, durable state

Dismissing is distinct from reading. It does not change an article's read/unread state. Dismissed articles are excluded from **every** active list: Feed, Favourites, and all Tag views. They appear only on the Dismissed page. A dismissed article never resurfaces because the list refreshed or because the publisher updated it.

### 4. Read later is unread

There is no separate read-later flag. To keep something for later, do not open it; it stays unread and remains in the Feed. Starring is for favourites, not a reading queue, and Favourites can contain both read and unread items.

### 5. Tags are automatic and cross-feed

Tags are assigned automatically. They appear on cards and in the reader. Tapping a tag opens a Tag view: the same card list, filtered to that tag, across all sources. The same tag name means the same concept everywhere. Users are never required to tag, file, or maintain a taxonomy.

### 6. State is shared and durable

Read, starred, dismissed, tags, and view preferences behave consistently across devices and sessions. Actions give immediate feedback, survive refreshes, and are not tied to a single browser or temporary local storage. A mistake can be undone immediately; a dismissal can be restored from the Dismissed page later.

### 7. Calm interaction

No surprising movement. Opening a card and returning keeps your place. A card that becomes read stays in place until the next natural refresh, even when read cards are hidden. Actions that remove a card are undoable. Destructive-looking confirmations are reserved for things that affect the account, not ordinary reading.

### 8. Accessible and fast

Every swipe action has a visible button and keyboard equivalent. Touch targets are at least 44 px. Motion respects *reduce motion*. The interface is usable with a screen reader and keyboard, and feels responsive on a mid-range phone.

## Vocabulary

| Term | Definition |
| --- | --- |
| **Source feed** | A subscribed RSS/Atom/etc. feed (an individual subscription). |
| **Feed** | The main card list screen. Capitalised when referring to the screen. |
| **Card** | One article as displayed in a list. |
| **Article** | The content behind a card, opened in the Reader. |
| **Favourites** | The card list of starred, non-dismissed articles. |
| **Dismissed** | The card list of dismissed articles. The only place dismissed cards are shown. |
| **Tag view** | A card list filtered to a single automatic tag, across all source feeds. |
| **Read / Unread** | Whether the article has been opened. Unread is the default and the only form of "read later". |
| **Starred** | Marked as a favourite. Independent of read and dismissed. |
| **Dismissed** | Hidden from all active lists. Independent of read and starred. |
| **Show read** | A per-list view toggle that controls whether read cards are included. It never shows dismissed cards outside the Dismissed page. |
| **Auto-tag** | A tag assigned automatically to an article by the backend tagging capability. |

## Scope

### First release (MVP)

- SSO sign-in, session renewal, sign-out
- Main Feed: card list, newest first, no unread counts, show/hide read
- Card gestures: swipe left to dismiss, swipe right to star/unstar; visible alternatives and keyboard shortcuts
- Dismiss state synced and persistent; dismissed cards never appear in Feed, Favourites, or Tag views
- Dismissed page with restore
- Favourites page
- Article Reader: marks read on open, can mark unread, shows tags and metadata
- Automatic tags on cards and in the reader; tap a tag to open a Tag view; Tags index sheet
- Add-feed quick flow: URL entry → discovery → preview → category → add; handles multiple discoveries, duplicates, errors
- Loading, empty, error, offline, and session-expiry behaviors
- Accessible gestures and keyboard support
- Installable PWA shell with cached reading and offline action queueing

### Later (designed now where the UI depends on it)

- Full FreshRSS add-feed/feed-settings parity behind progressive "More options"
- Edit existing feeds using the same form
- Customisable swipe action mapping
- Better/cross-feed tagging and community taxonomies
- Manual tag correction and tag management
- Feed management, category browsing, and feed-level filtering UI
- Additional sources and content extraction options (as supported by FreshRSS)

### Out of scope

- Unread counts, inbox-zero mechanics, streak gamification
- A dedicated read-later queue
- Algorithmic ranking, recommendations, or engagement optimisation
- Comments, social features, sharing feeds, or notifications (unless explicitly added later)
- Account creation, password management, or user administration inside the app (administrators use FreshRSS and the identity provider)

## Success criteria

Design-phase success means the flows are unambiguous enough to drive implementation choices without inventing behavior mid-build. Product success will be judged by:

- **Calmness:** no unread count exists anywhere; users can describe the Feed as a menu, not a task list.
- **Clarity of state:** users can explain the difference between read, starred, and dismissed after one use.
- **Trust in dismissal:** dismissed cards never appear in an active list, and users can find and restore one from the Dismissed page.
- **Gesture discoverability:** first-time users can find how to dismiss or star without instruction; every gesture also has a visible control.
- **Low-friction triage:** clearing noise takes one gesture and a glance, with immediate undo.
- **Add-feed confidence:** a user can add a typical blog in under a minute and understands what happened; advanced feed needs are reachable without cluttering the common path.
- **Speed perception:** lists appear immediately with skeletons or cached cards; actions feel instant; nothing jumps while reading.

## Assumptions

- An SSO identity provider and FreshRSS accounts are managed by the administrator; the app never creates accounts.
- Automatic tagging is produced by the backend; the app displays tags and uses them for filtering but does not guarantee how they are generated.
- FreshRSS remains the home for subscribed sources, articles, and their state (read, starred, etc.). Features in this design that say "persisted" or "synced" mean the behavior must be consistent across sessions and devices, regardless of implementation.
- All screens are mobile-first; desktop and tablet are adaptations of the same model.
