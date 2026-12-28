# Switches

Immediate on/off settings for filters and preferences. State is shown by position and contrast and is announced; never by colour alone.

## Anatomy

Setting row with label, optional value/helper, and a switch track with knob. The mock switch is a compact 34×21px visual control; the hit area is at least 44×44px. Used for:

- **Show read** — in Feed controls, mirrored by the top-bar toggle pill ([top-bar.md](../blocks/top-bar.md)); the two states stay in sync.
- **Include in Feed** — in Source controls, with helper explaining that off removes the source from Feed only.
- **Show reading progress** — in Reading settings; off hides visual progress lines only, while In progress labels and resume remain.
- Advanced feed switches (for example verify SSL, mute) in deferred Post-Version 0 More options.

## Variants

- **Standard switch row** — inside a controls sheet, dialog, or settings list; label and helper sit beside the switch.
- **Top-bar toggle pill** — icon + visible label toggle in the list top bar; sharing state with the Show read switch.
- On: knob right, strong track contrast; off: knob left, muted/soft track; selected state uses position, fill, and contrast, not hue alone.
- Disabled and pending/save-failure states; there is no separate error styling beyond revert plus a plain message.

## States

Rest, hover (pointer), focus (`focus.ring`), on, off, disabled, pending/saving (immediate apply; failure reverts with a clear message). Changes persist per user; Show read is remembered per page. No confirmation for non-destructive toggles; Reset is confirmed separately. Helpers/announcements never include counts.

## Tokens

`color.border.strong`, `color.text.primary` / `muted`, `color.background.screen` / `soft`, `color.focus.ring` / `halo`, `radius.pill`, `typography.label` / `body.ui` / `meta`, `motion.duration.micro`, reduced motion instant/fade.

## Accessibility

- Accessible switch/checkbox role with checked state, name from visible label, helper associated.
- Keyboard operable (Space/Enter); focus visible; target at least 44×44px; state change announced.
- Do not rely on colour; 200% scaling; reduced motion shortens knob movement or makes it instant.

## Related

State designs: [M-98 — Switches](../mocks.html#M-98). Mocks: M-21 / M-26 (Feed controls Show read), M-22 (Include in Feed), M-32 (Reading settings), M-14 (deferred advanced options). Screens: S-19, S-20, S-24. Requirements: FEED-03, CUR-06–CUR-08, READ-10, A11Y-03. Behaviour: [content-controls](../../../../experience/content-controls.md), [interaction-spec](../../../../experience/interaction-spec.md). Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
