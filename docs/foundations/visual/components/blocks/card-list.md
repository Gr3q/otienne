# Card list

Shared article-list block used by Feed (S-03), Later (S-23), Favourites (S-04), Dismissed (S-05), and Source view (S-21). It composes the [top bar](top-bar.md), [cards](cards.md), [banners](../ui/banners.md), [snackbars](../ui/snackbars.md), and [bottom nav](bottom-nav.md). List-level states — empty, loading, error — belong to this block, not to standalone components.

## Anatomy

- **Shell:** top-bar title and actions (compact Back/source variants for Dismissed and Source view), optional banner/info note below the top bar, scrollable card list, optional section headings (Later: "Read later" and "In progress"), floating **Back to top** control when scrolled about three screens, snackbar above the bottom nav, and bottom nav with the origin tab selected.
- **Populated list:** cards from the current context; no counts anywhere. Restored scroll places the saved top card below a fixed 32px sliver of the previous card (about the last excerpt line) as position context; top-of-list restores stay at the top.
- **Pull-to-refresh (Feed/Source):** touch/pen downward drag from list top reveals a monochrome indicator behind the content (arrow + "Pull to refresh" / "Release to refresh" / "Refreshing…"); resistance and release threshold prevent accidental refresh; scrolled lists, horizontal card swipes, and multi-touch leave it inactive/cancelled; top-bar Refresh remains the non-gesture alternative.
- **Back to top:** labelled floating pill with arrow-up at lower right, appearing after scrolling about three screens; text label "Back to top"; stationary once shown; hides near top and lifts above an active snackbar; focuses the named list region with visible focus after returning to top (and moves focus there if the control hides while focused). The top-bar title is not an interactive control.
- **Section headings:** Later shows real headings `Read later` and `In progress`; empty sections are hidden; no item appears in both sections.

## Contexts and variants

- **Feed** — newest-first non-dismissed, non-deferred eligible cards; Show read defaults off; top-bar Refresh and top-of-list pull are the refresh entry points; Show read defaults off; Feed nav selected; source-name opens Source view; capped items never mutate state.
- **Favourites** — starred non-dismissed cards; Show read defaults on; unstar removes with Undo; no Refresh.
- **Later** — explicitly deferred (`Read later`) plus started-unfinished non-deferred (`In progress`), most recently saved/read first; no counts or percentages; no Refresh.
- **Dismissed** — pushed secondary page from Account; compact Back + Dismissed title; Show read defaults on; no per-card Dismissed label; Restore button and left-swipe Restore; origin tab remains selected; no Refresh or Feed controls.
- **Source view** — pushed compact Back + source name; all eligible non-dismissed source cards with no First X cap; Show read defaults off; quiet limit/excluded note with Change/Include; Refresh and Source controls; origin tab selected.

## Loading skeleton

Shown only when there is no saved view for the list, while the initial load (including a first pull when no local snapshot exists) runs: 3–5 skeleton cards matching real card dimensions (source mark, title lines, excerpt lines, action placeholder) with the same spacing and `radius.card`. Shapes use quiet neutral surfaces (`color.background.surface` card, `color.background.soft` / `color.border.default` bars); no images, text, or emphasis. Shapes may use one slow, low-contrast opacity pulse (no shimmer); reduced motion keeps them static. Content crossfades in calmly; saved views restore immediately with no skeleton; cached content renders immediately; reduced motion makes the crossfade instant; never a blocking spinner. Reader loading belongs to [reader-content.md](reader-content.md).

## Refresh arrival and back to top

- After an explicit refresh, fewer than a screenful of newly arrived top cards fade/settle in over `motion.duration.standard` while existing cards transition their translated position down in the same duration; a screenful or more arrivals crossfade the visible list instead of shifting it quickly. No card entry animation runs on restore or on scrolling; reduced motion shows arrival in place immediately.
- Pull-to-refresh drag does not animate the list beyond direct finger tracking; release below threshold settles to rest, and an armed release holds a small indicator while the refresh runs before settling back. Reduced motion settles instantly and the spinner stops while labels/status remain.
- Back to top fades/slides in once after scrolling about three screens and stays stationary; it uses the standard motion duration and becomes instant under reduced motion. It never moves scroll on its own; only the reader presses it or "New articles".

## Empty states

Empty states replace the list content while the shell stays; they are states of this block tied to the context where they appear. Use an optional monochrome-line mark in a soft well (decorative, hidden from assistive tech), heading (screen title role), short calm copy (muted UI body), and at most one primary plus one quiet secondary action. No counts, hidden-item counts, guilt, or exclamation marks.

| Context | Heading | Copy | Actions |
| --- | --- | --- | --- |
| Feed, Show read off, nothing new | You're all caught up | Nothing new right now. Take a break, or look back at what you've read. | Show read |
| Feed, Show read on, truly empty | No articles yet | When your feeds publish something, it will show up here. | Refresh |
| Feed, no sources | No sources yet | Feeds available to your account will appear here after you refresh. | Refresh · Feed controls |
| Feed, no sources included | No sources are included in Feed | Turn a source back on in Feed controls to see its articles here. | Open Feed controls |
| Feed, waiting for first articles | Your feed is ready | Nothing has arrived yet. New articles will show up here after you refresh. | Refresh · View Feed controls |
| Favourites empty | No favourites yet | Tap the star on any card to keep something here. | Go to Feed |
| Later empty | Nothing in Later yet | Open an article to start it, or swipe right on a card to save it for later. | Go to Feed |
| Dismissed empty | Nothing dismissed | Swipe left on a card you don't want to see again. You can always find it here. | Go to Feed |
| Source view empty | Source name | No articles from this source right now. | Show read if relevant · Back |

Deferred Add feed discovery empty copy stays with the Post-Version 0 Add feed flow when that block is catalogued.

## Error and offline states

- **Load error with no cached cards:** replaces list content in the same calm structure: "Couldn't load your feed." / "Check your connection and try again." / Try again. No raw codes; optional details disclosure.
- **Refresh error with cached cards:** inline refresh-error banner below the top bar ("Couldn't refresh. Showing saved articles." + Try again); existing cards stay; partial source failures still apply successful updates and use the same banner instead of "Up to date"; no freshness timestamps.
- **Offline:** cached cards stay readable; offline banner explains that changes sync on reconnect; actions update immediately with no per-item pending marker; failed queued actions roll back with a plain message; reconnect never fetches new articles.
- **Action feedback:** dismiss/restore/star/read-later failures revert the affected card with plain feedback; Undo snackbars handle removals; list content never silently changes.
- No automatic refresh of a saved snapshot, skeleton on resume, or freshness cue; never counts.

## Tokens

`color.background.screen` / `surface` / `soft` / `sunken`, `color.border.default` / `strong`, `color.text.primary` / `muted` / `control`, `color.focus.*`, `color.underlay.*`, `color.accent.caution.*` (provisional error/banner accents, paired with text), `shadow.card` (populated cards only), `radius.card` / `radius.control`, `typography.title.screen` / `body.ui` / `button` / `label` / `meta`, `motion.duration.standard` / `micro`, reduced motion.

## Accessibility

- List semantics with real section headings for Later; the scrollable list is a named region (`Feed`, source title, etc.) and shows a visible inset focus ring when Back to top moves focus into it; heading focus on screen change where specified; dynamic empty states and refresh/error outcomes announced politely.
- Empty-state actions are labelled, keyboard operable, ordered primary then secondary, with targets at least 44×44px; decorative marks are hidden from assistive tech.
- Loading skeleton is marked busy/loading without exposing placeholder shapes; focus is not moved while loading; loaded content meets AA contrast; skeleton shapes are decorative and their pulse stops under reduced motion.
- Error/retry actions are keyboard reachable and announced; no counts or percentages in labels; copy is plain.
- Contrast AA both themes; 200% scaling scrolls without clipping; no focus trap; reduced motion respected.

## Related

State designs: [M-103 — Card list and empty states](../mocks.html#M-103). Mocks: M-02, M-07, M-08, M-16, M-17, M-21, M-24 (dark), M-27, M-28, M-30, M-31, M-34, journeys M-35–M-90. Screens: S-03, S-04, S-05, S-21, S-23. Requirements: FEED-01–FEED-11, GEST-01–GEST-07, DIS-01–DIS-10, FAV-01–FAV-05, LATER-01–LATER-08, A11Y, PLAT-02, PLAT-04. Behaviour: [interaction-spec](../../../../experience/interaction-spec.md) empty/loading/error/offline states and [screen-specs](../../../../experience/screen-specs.md). Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
