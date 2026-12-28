# Sheets

Bottom sheets for controls and secondary surfaces: Feed controls (S-19), Source controls (S-20), Contents (S-06), Reading settings (S-24), Account (S-09), and deferred Add feed / onboarding steps. Desktop uses a centred dialog or panel equivalent with the same content.

## Anatomy

Scrim over the current screen (`color.scrim.dialog`), top-rounded sheet (`radius.sheet`, `color.background.screen`, `shadow.sheet`), optional grabber, header with title (`typography.title.sheet`) and close icon button, scrollable body, optional sticky footer/action area. Sheet height follows content need (mock heights vary, for example 60% for Account, ~76–87% for controls/settings); keyboard opening avoids covering fields and body scrolls when constrained.

- **Feed controls** — Reading (Show read switch + helper), Each feed (Newest per feed choice + helper), Your sources (search + source rows, no Add a feed row in Version 0), Reset presentation settings (caution text action with confirmation dialog).
- **Source controls** — Include in Feed switch, Newest per feed override, Open source view row, plain helpers.
- **Contents** — heading rows; current section marked; selecting scrolls the Reader and returns.
- **Reading settings** — live preview block, presets, text size, line spacing, page width, reading typeface, progress and immersive toggles, reset.
- **Account** — read-only identity, Dismissed articles row, Appearance, Reading settings, Help, preference/privacy notes, Sign out; no settings bloat.

## States and behaviour

- Open: slide from edge with concurrent scrim fade; reduced motion instant/fade; close via close button, Escape/Back, or scrim where safe (never destructive/blocking surprises).
- Focus trapped inside while open; Escape closes; focus returns to the opener (for example top-bar sliders).
- Changes apply immediately and persist; failure reverts with a plain message; no blocking spinner; no counts in labels, helpers, or rows.
- Sections group by spacing before borders; helper text muted; Reset uses provisional Caution accent and opens a confirmation dialog; multiple controls remain keyboard operable.

## Tokens

`color.background.screen` / `surface` / `soft`, `color.scrim.dialog`, `color.border.default` / `strong`, `color.text.*`, `color.focus.*`, `shadow.sheet`, `radius.sheet`, `typography.title.sheet` / `body.ui` / `label` / `meta`, `motion.duration.standard` / `large`, reduced motion.

## Accessibility

- Dialog/region role with accessible name from the title; focus trap and return; initial focus on the first meaningful control or heading per screen spec.
- Labels/roles for switches, radios, numeric inputs; helper and errors linked; keyboard scrollable; Escape closes.
- Targets at least 44×44px; contrast AA both themes; 200% scaling; safe-area inset; text-only works with no motion; no counts/percentages in accessible names.
- Contents selection marks current section and returns focus/position; Reading settings previews are labelled and changes announced.

## Related

State designs: [M-106 — Sheets](../mocks.html#M-106). Mocks: M-21, M-22, M-26 (dark), M-32, M-33, M-91; journeys M-80–M-85; deferred M-79. Screens: S-19, S-20, S-06 Contents, S-24, S-09. Requirements: CUR-07–CUR-11, READ-10, READ-12, A11Y-03, A11Y-07, VIS-22. Behaviour: [content-controls](../../../../experience/content-controls.md), [interaction-spec](../../../../experience/interaction-spec.md), [screen-specs](../../../../experience/screen-specs.md). Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
