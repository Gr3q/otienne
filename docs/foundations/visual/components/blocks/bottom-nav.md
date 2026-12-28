# Bottom nav

Primary navigation on mobile: three destinations — **Feed**, **Later**, **Favourites**. Dismissed is not a tab; it opens from Account → Dismissed articles. Desktop and tablet replace the bottom bar with a centred reading-width column and persistent top/left navigation.

## Anatomy

Three equal items, each with a monochrome line icon and visible label, ordered Feed · Later · Favourites. The mock bar has a thin top border, a compact icon well, and a label below; the active item uses a soft pill behind its icon, heavier icon stroke, and stronger label weight/contrast — shape, weight, and position, not colour alone. Dismissed keeps the origin tab selected; Source view and Reader preserve origin. No Add feed or Settings destination exists in Version 0.

## States

Rest (muted), selected/active (filled or heavier icon, label emphasis, soft icon well), pressed, focus ring. Tab/list changes settle calmly with crossfade/settle and no surprised movement; reduced motion uses instant/short fade. There are no badges, counts, dots, or notification markers, and nothing changes the bar autonomously. Respects bottom safe-area inset.

## Tokens

`color.background.screen`, `color.border.default`, `color.text.muted` / `primary`, `color.background.soft`, `color.focus.ring`, `radius.pill`, `typography.label`, `motion.duration.micro` / `standard`, `size.target.min`.

## Accessibility

- Navigation landmark with accessible name; each destination is a link/button with a visible label and `aria-current`/selected state.
- Targets at least 44×44px; visible focus; keyboard operable; active state not colour-only; labels always visible (never icon-only).
- Contrast AA both themes; 200% scaling; RTL mirrors icons/text while logical destinations stay Feed · Later · Favourites.

## Related

State designs: [M-105 — Bottom nav](../mocks.html#M-105). Mocks: M-02, M-07, M-08, M-16, M-24 (dark), M-28, M-34, M-91. Screens: primary navigation in [screen-specs](../../../../experience/screen-specs.md). Requirements: FEED-01, A11Y-01–A11Y-04, PLAT-03. Behaviour: [interaction-spec](../../../../experience/interaction-spec.md) navigation and list shell. Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
