# Inputs

Text entry, search, and select fields used in sign-in, content controls, Contents search, Reading settings, and deferred Add feed. Fields have visible labels; placeholders are examples, never labels.

## Anatomy

Label (sentence case, `typography.label`), optional helper, field container with optional leading icon, placeholder, optional trailing control (password show/hide, picker chevron), and one inline message slot for helper or error. Helper and error occupy the same reserved cell, so an error replaces the helper in place without shifting layout; when a field has no helper, reserve one message line if an error can appear.

- **Standard field** — mock height ~46px; used for server address, username, password, feed URL/name (deferred), custom numeric values.
- **Search field** — leading search icon, placeholder "Find a source" (Feed controls) or Contents search; mock height ~42px.
- **Select/disclosure row** — current value, chevron, and optional summary; used for Newest per feed selection, source rows, More options (deferred); mock height at least 44px.
- **Compact numeric field** — used inside single-choice flows (Feed controls/Source controls custom limit) with label and numeric keyboard expectation.
- **Password field** — show/hide control with accessible name; invalid credentials preserve entered values (password stays masked) and never echo it.

Deferred Add feed fields (URL, name, server/feed details) are Post-Version 0 and reuse this anatomy.

## States

Rest, hover, focus (inset `color.focus.ring` border plus inset `focus.halo.width` halo), filled vs placeholder, error (border/message with caution accent and text/icon, preserving entered values where valid), disabled (legible), read-only where relevant, pending (busy next action while field remains usable where safe). Validation is inline and linked; malformed/empty values show plain guidance ("Enter a whole number from 1 to 100, or choose All.").

## Tokens

`color.background.surface` / `surface-soft`; `color.border.default` / `strong`; `color.text.primary` / `muted` / `faint`; `color.focus.ring` / `halo`; `color.accent.caution.*` (provisional, error text/border only, never the sole cue); `radius.control`; `focus.ring.width` / `focus.halo.width`; `typography.label` / `meta` / `body.ui`; `motion.duration.micro`.

## Accessibility

- Visible labels, not placeholder-only; helper and errors programmatically linked; errors announced; required/optional clear.
- Correct input types/autocomplete/password-manager support; password show/hide keyboard operable and named; never echo passwords; preserve entered values on credential failure, with the password masked (AUTH-03, AUTH-09).
- Numeric input uses numeric input mode; validation message is plain and linked.
- Targets at least 44×44px; visible focus; logical tab order; 200% scaling without horizontal scroll or clipped text; contrast AA both themes.
- Autofocus only where the flow expects it (deferred Add feed field; credential screen first field as appropriate).

## Related

State designs: [M-97 — Inputs](../mocks.html#M-97). Mocks: M-92–M-94 (sign-in fields), M-21 / M-26 (Feed controls source search), M-33 (Contents search), M-32 (Reading settings controls), M-12–M-15 / M-14 (deferred Add feed). Screens: S-01, S-19, S-20, S-24. Requirements: AUTH-02–AUTH-04, AUTH-09, CUR-07, CUR-08, VIS-21, A11Y-03. Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
