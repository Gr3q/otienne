# Top bar

Screen header for list and secondary screens; the Reader has its own header ([reader-content.md](reader-content.md)).

## Anatomy

- **Left** — optional Back button on compact/pushed screens (Dismissed, Source view) and the page title (`typography.title.topbar`); title truncates with an ellipsis rather than wrapping.
- **Right actions** — Show read toggle pill (icon + label, pressed/unpressed), Refresh (Feed/Source only), Feed controls sliders (Feed/Later/Favourites), Account avatar/initial. Source view uses Back + source name + Refresh + Show read + Source controls. Dismissed uses Back + title + Show read + Account, with no Refresh or Feed controls. Desktop shows labels/tooltips.
- Narrow widths keep Show read, Feed controls, and Refresh accessible; Account may collapse into overflow if needed.
- No Add feed button or `+` in Version 0; no unread badges or counts anywhere.

## States

- **Show read toggle pill:** off is transparent/outline with muted text; on uses `color.background.soft`, stronger border, primary text, filled eye icon, and heavier weight/icon stroke; state is not colour-only. Its state mirrors the Feed controls switch and is remembered per page.
- **Icon actions:** rest, hover (pointer), pressed, focus ring, disabled, busy (Refresh shows "Refreshing…" state; existing cards stay). Back returns to the origin preserving list state and scroll.
- Banners sit below the top bar, not inside it; Reader header details are in [reader-content.md](reader-content.md).

## Tokens

`color.background.screen`, `color.background.soft`, `color.text.primary` / `muted` / `control`, `color.border.default` / `strong`, `color.focus.ring` / `halo`, `radius.pill` / `small`, `typography.title.topbar`, `typography.label` / `meta`, `motion.duration.micro` / `standard`, reduced motion.

## Accessibility

- Page title is the screen heading; icon actions carry labels with context ("Refresh articles", "Feed controls", "Back", "Account").
- Show read is a toggle button with pressed/checked state announced; ≥44×44px targets; logical tab order (skip link → top bar → list controls → cards → nav); keyboard `r` refreshes on desktop.
- 200% scaling keeps actions reachable (overflow allowed, no clipping); contrast AA both themes; no counts in labels or titles; Refresh status/result announced politely.

## Related

State designs: [M-104 — Top bar](../mocks.html#M-104). Mocks: M-02, M-07, M-08, M-16, M-23, M-24 (dark), M-28, M-34, M-91. Screens: S-03, S-04, S-05, S-21, S-23. Requirements: FEED-03, FEED-08, CUR-07, CUR-09, A11Y-01–A11Y-06, VIS-21. Behaviour: [interaction-spec](../../../../experience/interaction-spec.md) navigation and list shell. Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
