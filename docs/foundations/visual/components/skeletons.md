# Skeletons

Static loading placeholders shown only when there is no saved view for a list or the Reader. Saved views restore exactly and never show skeletons; cached content renders immediately.

## Anatomy

- **List:** 3–5 skeleton cards matching real card dimensions (source line, title lines, excerpt lines, meta/action placeholders) with the same outer spacing and `radius.card`.
- **Reader:** skeleton title and body lines; no fake action controls that imply interactivity.
- Shapes use soft neutral surfaces (`color.background.surface` card, `color.background.soft` / `color.border.default` bars); no images, no text, no emphasis or shadows.
- Static and subtle: no shimmer, pulse, wave, or looping motion (VIS-19); content crossfades in calmly once available; layout matches real content to avoid jumps.
- There is no dedicated mock frame or shared mock style for skeletons yet; the design follows screen-specs S-03 initial load and S-06 Reader loading, FEED-06/07, PLAT-04, and [cards.md](cards.md) geometry. Add loading mock frames if needed.

## States

Loading (no saved view) → calm crossfade to content; error → error empty state with retry ([empty-states.md](empty-states.md)); saved view → content immediately, no skeleton; cached/offline → content. No percentage, timer, or countdown. Reduced motion makes the crossfade instant.

## Tokens

`color.background.surface` / `soft`, `color.border.default`, `radius.card`, `motion.duration.standard`, reduced motion; geometry from [cards.md](cards.md). No elevation tokens; skeleton shapes stay quiet.

## Accessibility

- Mark the loading region busy/loading for assistive tech without exposing placeholder shapes as content; announce when content arrives or errors; never move focus while loading.
- Loading is not a blocking spinner or full-screen takeover.
- Placeholder shapes are decorative; loaded text meets AA contrast; 200% scaling layout remains stable; reduced motion respected (already static).

## Related

Screens: S-03 initial load, S-06 Reader loading. Requirements: FEED-06, FEED-07, PLAT-04, VIS-16, VIS-19, VIS-20, A11Y-05. Behaviour: [interaction-spec](../../../experience/interaction-spec.md#loading-states), [screen-specs](../../../experience/screen-specs.md). Tokens: [tokens](../tokens/README.md), [themes](../themes/README.md).
