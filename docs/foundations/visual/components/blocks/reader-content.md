# Reader content

Article reading surface (S-06): quiet reading with state controls, metadata, progress, and Reading settings interplay.

## Anatomy

- **Reader header** — Back, Read later bookmark, Star, More (`⋯`). Actions stay reachable in immersive mode via tap, Escape, or keyboard focus. Header icons follow [icon-buttons.md](../ui/icon-buttons.md).
- **Meta** — source, exact localised publication date/time, estimated reading time + word count when content is available; muted UI meta scale; omitted when content is missing (for example link-only items). Informational only — never countdowns, time-left pressure, goals, streaks, or statistics.
- **Title** — `typography.title.reader`, reading family, prominent; wraps rather than clipping.
- **Quiet progress** — slim line at top/bottom for in-progress reading only; restores saved position on reopen; no percentage, number, or timer. Hiding visual progress in Reading settings keeps In progress labels/Later In progress and resume behavior.
- **Body** — reading-family baseline `typography.body.reader`, then Reading settings apply: presets Compact / Open / Relaxed, text size, line spacing, page width (measure roughly 50–75 characters, max 80), reading typeface including an accessibility option, system scaling. Left-aligned, never justified; body leading at least 1.5; clear paragraph spacing; responsive images with stable layout; lists, quotes, tables, and code reflow or scroll safely; footnotes/endnotes open a readable note view or jump with return.
- **Open original** — secondary link opening outside the app; also offered in More.
- **Contents** — quiet sheet listing headings; selecting scrolls and marks the current section; no counts ([sheets.md](sheets.md)).
- **Unavailable/offline** — metadata plus "This article isn't available offline. Try again when you're connected." + Retry / Open original; cached articles read normally with a quiet offline note. Load failure: "This article couldn't be loaded." + Retry / Open original.

## States and behaviour

- Opening unread at top stays unread until the first user-driven scroll; in-progress restores position + indicator; reaching the end (or content fitting without scrolling) marks read.
- More offers reading actions by state: unread offers **Mark as read** only; in progress offers both **Mark as read** (finish) and **Mark as unread** (clear saved progress, reset unread); read offers **Mark as unread** only. Mark as unread clears saved progress and restores unread; Mark as read clears progress and finishes.
- Bookmark toggles Read later without changing reading state, progress, star, or dismiss; from Feed return removes the Feed card with "Saved to Later · Undo"; other lists stay.
- Dismiss from Reader closes to the previous list, removes the card, and offers Undo without reopening the article; Back preserves list/scroll/state and origin (Later, Favourites, Dismissed, Source view).
- Immersive: default tap page toggles chrome; no auto-hide on scroll; links/controls work; Escape/keyboard focus reveals; screen-reader access kept; reduced motion instant.
- Reading settings open from Account (S-24) with live preview; no Aa button in Reader; changes persist per user and never change content or state.
- Loading (uncached): skeleton title/body lines matching article geometry — slow, low-contrast opacity pulse (no shimmer); calm crossfade to content; no blocking spinner. Cached/saved content renders immediately with no skeleton; reduced motion keeps skeleton shapes static and makes the crossfade instant.

## Tokens

`color.background.screen`, `color.background.surface` / `soft`, `color.text.primary` / `body` / `muted` / `control` / `faint`, `color.border.default`, `color.focus.*`, `typography.title.reader`, `typography.body.reader`, `typography.meta`, `typography.label`, `font.family.reading` / `ui`, `radius.card` where preview blocks/code containers apply, `motion.duration.standard`, reduced motion. Reading typography tokens are the baseline overridden by Reading settings and system scaling.

## Accessibility

- Article semantics with heading hierarchy; visible focus for controls and links; Contents/footnotes keyboard and screen-reader operable with focus return; immersive mode never removes the only control path.
- 200% text scaling reflows with no horizontal page scroll or clipped controls; contrast AA both themes including muted/read text; links identifiable; images retain alt text; tables/code scrollable.
- Reduced motion respected; no info via colour alone; no counts/percentages in labels; progress setup honours Show reading progress visibility while keeping state and resume.
- Reading settings controls labelled with announced changes and an accessible preview label.

## Related

State designs: [M-108 — Reader content](../mocks.html#M-108). Mocks: M-09 (light), M-25 (dark), M-29 (progress/resume), M-32 (Reading settings preview), M-33 (Contents); journey J13 shows reading actions by state, J12 covers resume/settings/immersive, and J17–J20 are proposed — pending OQ-42 validation. Screens: S-06, S-24. Requirements: READ-01–READ-12, VIS-09–VIS-11, VIS-16–VIS-20, A11Y-01–A11Y-07. Behaviour: [interaction-spec](../../../../experience/interaction-spec.md) Reader and Reading settings, [screen-specs](../../../../experience/screen-specs.md). Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
