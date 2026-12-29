# Icon buttons

Compact icon-only actions in top bars, card actions, and Reader chrome. Every icon button has an accessible name, and actions with important or gesture-only paths also have a visible or menu equivalent.

## Anatomy

One monochrome line icon in a rounded button; an exclusive label appears only when paired (the Show read toggle pill lives in the top bar).

- Top-bar actions: Back, Refresh, Feed controls (sliders), Show read toggle, Account. The Account avatar is an identity button (see [top-bar.md](../blocks/top-bar.md)).
- Card actions: always-visible Star and overflow More (`⋯`); bookmark glyph when deferred; Restore on Dismissed.
- Reader actions: Back, Read later bookmark, Star, More.

## Variants

- **Default** (`color.text.control`) and **subtle** (`color.text.muted`) for lower-emphasis top-bar actions; card actions use muted tone at rest.
- **Selected/active:** star filled when starred, bookmark filled when read later, filled eye on the active Show read toggle; outline remains inactive; shape and fill carry the state, never colour alone.
- **Sizes:** standard 18px glyph, small 14px, xsmall 12px. Mock button boxes of 28–32px are visual sizing only — hit areas meet the 44×44px minimum.

## States

Rest, hover (pointer), pressed, focus ring, selected/active (filled/heavier), disabled (legible, not misleading), pending/busy (Refresh in progress; no blocking spinner), error/offline rollback (visual state returns with a plain message). Starred, read later, reading state, and dismissed flags stay independent.

## Tokens

`color.text.control` / `color.text.muted` / `color.text.primary`, `color.background.soft`, `color.focus.ring`, `color.focus.halo`; `radius.small`; `motion.duration.micro`, reduced motion instant/fade.

## Accessibility

- Accessible names include context: "Refresh articles", "Feed controls", "Back", "Star article: <title>" / "Unstar article: <title>", "Read later: <title>" / "Remove from Later", "More actions for <title>", "Account".
- Targets at least 44×44px; visible focus; keyboard operable; custom accessibility actions where supported so swipes are never required.
- Icon meaning never relies on colour or fill alone; accessible names state the action/state; Show read has a visible label in mocks and a pressed state.
- Desktop labels/tooltips appear on hover and focus; the tooltip is never the only accessible name.

## Related

State designs: [M-96 — Icon buttons](../mocks.html#M-96). Mocks: M-02, M-03–M-04 (swipe underlays paired with buttons), M-07, M-08, M-09, M-25, M-28, M-29, M-91. Behaviour: [interaction-spec](../../../../experience/interaction-spec.md) card actions and keyboard shortcuts. Requirements: A11Y-01–A11Y-03, GEST-04, FAV-01. Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
