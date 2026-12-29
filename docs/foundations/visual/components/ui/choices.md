# Choices

Single-choice option surfaces: limit selectors (All / First 1 / 3 / 5 / 10 / Custom), per-source overrides, reading presets, feed candidate rows (deferred), and single-choice groups in dialogs and onboarding.

## Anatomy

Group label/heading, option rows or cards with title and optional description, a selection indicator (radio dot or check), and optional follow-up field for Custom with helper/error. Preset pills sit in a horizontal row. Selected options use fill, border weight, indicator fill, and title weight together — never colour alone.

- **Selectable card/row** — `color.background.surface` + `color.border.default` at rest; selected uses `color.background.soft`, stronger border, filled indicator, heavier title. The radio indicator aligns with the first title line when a description is present; single-line rows center the indicator vertically with the label.
- **Radio option** — compact selection row for dialogs/sheets.
- **Preset pill/segmented row** — e.g. Compact / Open / Relaxed in Reading settings; selected pill uses strong fill/inverse contrast, unselected uses soft surface/muted text.
- **Custom follow-up** — numeric field with helper and inline validation ("Enter a whole number from 1 to 100, or choose All."); invalid values do not save.

## States

Rest, hover (pointer), focus (`focus.ring`), selected, disabled, error/invalid custom value. Selection applies immediately where specified; limit changes apply when the sheet closes with brief "Feed limit updated" feedback. Labels use plain values ("First 5") — never hidden or unread counts.

## Tokens

`color.background.surface` / `soft`, `color.border.default` / `strong`, `color.text.primary` / `control` / `muted`, `color.focus.ring`, `radius.control` / `radius.pill`, `typography.body.ui` / `label` / `meta`, `motion.duration.micro` / `standard`, reduced motion.

## Accessibility

- Single-choice semantics with group label; selected state announced; keyboard operable with arrow keys and Space/Enter.
- Visible focus; targets at least 44×44px; error message linked and announced; focus returns logically after selection.
- 200% scaling; selected state not colour-only; no hidden/unread counts in labels or accessible names.
- Preset rows follow single-choice semantics rather than looking like unrelated buttons.

## Related

State designs: [M-99 — Choices](../mocks.html#M-99). Mocks: M-21 / M-26 (Newest per feed options), M-22 (per-source override), M-32 (Reading presets), M-54 (deferred feed candidate chooser), M-14 (deferred advanced options). Screens: S-19, S-20, S-24, S-10–S-12 (deferred). Requirements: CUR-02, CUR-04, CUR-07, CUR-08, CUR-11, READ-10, ADD-04. Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
