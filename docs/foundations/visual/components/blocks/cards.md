# Cards

One article as shown in a list (Feed, Later, Favourites, Dismissed, Source view). Cards preserve reading state, reading progress, read later, starred, and dismissed independently. List-level contexts and states — empty, loading skeleton, error — live with the [card list](card-list.md) block.

## Anatomy (in order)

1. **Source line** — optional favicon (user content colour with monochrome initial fallback), source name button opening Source view, and relative publication time (updates each minute while visible and on returning to the app from the device clock without fetching content); source truncates first. Deferred bookmark glyph and Read marker (check + label) sit on this line. No Dismissed label: dismissed cards appear only on the Dismissed page, where the page title and Restore convey context.
2. **Title** — up to 3 lines, reading-family serif; unread full contrast; read muted.
3. **Optional excerpt** — up to 2 lines, muted; plain text flattened from feed HTML with spacing and link labels kept, no bracket decorations or image alt text, and no inline links; omitted when the feed has none.
4. **State and controls** — always-visible star top-right; bookmark glyph when deferred; Read marker (check + label) on read; overflow `⋯` menu with Read later/Remove from Later, Star/Unstar, Dismiss/Restore, and reading actions by state: unread offers Mark as read only; in progress offers both Mark as read (finish) and Mark as unread (clear saved progress, reset unread); read offers Mark as unread only; Restore button on Dismissed; desktop hover/focus reveals Dismiss/Read later/Star.
5. **Reading footer** — below the excerpt (or title when there is no excerpt), when present: thin quiet progress line for in-progress cards followed by a quiet row with the "In progress" label and/or compact reading metadata ("6 min · 1.2k words") when content is available. The "In progress" label remains visible when Show reading progress hides visual progress lines; never percentages, countdowns, or time-left.

No thumbnails in Version 0; no unread counts or badges anywhere.

## States

- **Unread** — raised `color.background.surface`, `color.border.default`, `shadow.card`, full-contrast title; overflow menu offers Mark as read only.
- **In progress** — same raised appearance plus progress line and "In progress" label in the reading footer; overflow menu offers both Mark as read (finish) and Mark as unread (clear saved progress, reset unread); stays in Feed/lists until finished; no percentages or countdowns.
- **Read** — `color.background.sunken`, no shadow, muted title, Read marker; overflow menu offers Mark as unread only. Stays in place until the next explicit refresh even when Show read is off.
- **Starred** — filled star and starred state; Favourites membership; independent of reading, progress, read later, dismissed.
- **Deferred (read later)** — bookmark glyph; removed from Feed only; remains Source/Favourites where eligible; Later → Read later.
- **Dismissed** — only on the Dismissed page; all states preserved; no per-card Dismissed label; explicit Restore; left swipe Restore.
- **State combinations** — dismissing, deferring, starring, and reading never change each other; restore/re-enable returns prior states unchanged.
- **Swipe** — left Dismiss (Restore on Dismissed), right Read later/Remove from Later; `color.underlay.background`/foreground with icon and text label; direction, icon, and label distinguish the action, never hue. Below threshold snaps back; commit collapses calmly and shows an Undo snackbar. Reduced motion replaces movement with fade/instant while showing the underlay/feedback. Swipe starts only when horizontal clearly dominates vertical; vertical scroll wins.
- **Focus/pressed** — card is focusable with visible ring; interactive children stop propagation; no colour-only cues.

## Tokens

Surfaces `color.background.surface` / `sunken` / `soft`; `color.border.default`; `color.text.primary` / `muted` / `faint`; `color.underlay.*`; `shadow.card`; `typography.title.card`, `typography.body.excerpt`, `typography.meta`, `typography.label`; `radius.card`; `motion.duration.standard` / `micro`, reduced motion; progress line uses the stronger border track and primary ink indicator.

## Accessibility

- Card exposes title, source, time, reading state (unread / in progress / read), read later, star, and progress without percentages; progress is announced as "In progress", and the visible label remains when progress lines are hidden.
- Titles clamp at 3 lines and excerpts at 2 with ellipsis; long unbroken words and URLs wrap inside the card; long source names truncate with ellipsis before time, bookmark, and actions; reading footer stays within the card.
- Source name button is a separate target labelled "Open source view: <source>" and does not open the Reader.
- Action labels include the article title; dismiss/restore/star/defer/undo announce through a polite live region; custom accessibility actions where supported.
- Action targets at least 44×44px; logical focus order; favicons decorative/alt handled; card text reflows at 200% scaling; no counts in accessible names.
- Read/in-progress/read-marker/progress states never rely on colour alone; AA contrast in both themes including muted/read text.

## Related

State designs: [M-102 — Cards](../mocks.html#M-102). Behavior: [interaction-spec](../../../../experience/interaction-spec.md) card anatomy, state model, swipes, Later and read state. Requirements: FEED-01–FEED-05, GEST-01–GEST-05, DIS-01–DIS-10, FAV-01–FAV-05, LATER-01–LATER-08, READ-01–READ-09. Mocks: M-02, M-03–M-08, M-17, M-24 (dark), M-27, M-28, M-30, M-31; journeys M-35–M-90, M-110–M-163 (M-140–M-163 proposed — pending OQ-42 validation; J13 shows reading actions by state). Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
