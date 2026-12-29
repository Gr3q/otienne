# Buttons

Actions that submit, confirm, or advance a flow. Visual references: sign-in frames, empty states, dialogs, and deferred onboarding/Add feed frames. Button copy is calm, sentence case, and names the action.

## Anatomy

Optional leading icon, label, and container. Full-width variants fill the available action column (for example the narrow action stack in empty and success surfaces). Primary actions are filled monochrome; secondary, ghost, and soft actions stay quiet. At most one Attention-accented action per screen.

## Variants

- **Primary** — filled monochrome: `color.text.primary` background with `color.background.screen` label. Used for Continue, Sign in, Refresh, Try again, Start reading, and explicit dialog confirmations.
- **Secondary** — `color.background.surface` with `color.border.strong` border and `color.text.control` label.
- **Ghost** — transparent with `color.text.primary` label.
- **Soft** — `color.background.soft` with `color.border.default` border and `color.text.primary` label.
- **Attention** — `color.accent.attention.background` / foreground, provisional. Reserved for rare flow nudges (Post-Version 0 onboarding primary only); never routine chrome, never large surfaces, never more than one accented element per screen, and always paired with text or icon.
- **Small** — compact height for inline and dialog actions (mock ~36px height; the hit area still meets the target minimum).
- **Full-width** — fills the action column (mock empty/success action columns ~220px).

## States

Rest, hover (pointer), pressed (immediate subtle feedback), focus (visible inset ring using `focus.ring`, at least `focus.ring.width`, with an inner contrast gap where the fill matches the ring; halo where used), disabled (legible, not misleading; `not-allowed` cursor), pending/busy (inline activity with meaningful label such as "Adding…" or "Refreshing…", double submit prevented, no blocking spinner; `progress` cursor), error (inline near the control, not colour alone). Buttons use a pointer cursor on pointer devices even though the product is mobile-first. No state depends on colour alone.

## Tokens

`typography.button`; colour roles above plus `color.focus.ring`, `color.focus.halo`; radius `radius.medium` (standard) or `radius.small` (small); no resting shadow; motion `motion.duration.micro` for feedback, reduced motion instant/fade.

## Accessibility

- Targets at least 44×44px even when visual height is smaller.
- Visible focus; keyboard activation with Enter/Space; logical focus order; busy state announced.
- Descriptive labels; destructive confirmations use explicit action labels ("Sign out", "Reset"), never "OK".
- 200% scaling: labels wrap and actions stay reachable without clipping.
- One primary action per surface; avoid ambiguous action pairs.

## Related

State designs: [M-95 — Buttons](../mocks.html#M-95). Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md). Behaviour: [interaction-spec](../../../../experience/interaction-spec.md), [screen-specs](../../../../experience/screen-specs.md#buttons--labels). Requirements: AUTH-03, AUTH-09, FEED-08, ONB-02, ADD-05. Mocks: M-01, M-92–M-94, M-16, M-34, M-18, M-19–M-20 (deferred onboarding), M-12–M-15 (deferred Add feed), M-85.
