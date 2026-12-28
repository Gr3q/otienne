# Snackbars

Transient, non-blocking action feedback with an optional Undo, inset above the bottom navigation.

## Anatomy

Container using `color.snackbar.background`, `color.snackbar.foreground`, and `color.snackbar.action` with a local elevation shadow and rounded corners (mock ~15px radius), positioned above the bottom nav; optional leading icon, message, and one underlined action "Undo". Never covers a primary action, never blocks scroll, and only one is shown at a time.

Used for removal/state feedback with Undo: "Dismissed · Undo", "Restored · Undo", "Removed from favourites · Undo", "Saved to Later · Undo", "Removed from Later · Undo", and the "Feed limit updated" toast without Undo. Message copy stays calm and plain; no counts or exclamation marks.

## States and behaviour

- Enter/exit with calm fade/slide; reduced motion fade/instant; message announced through a polite live region; Undo restores the previous state, position, and scroll exactly while leaving other states unchanged; auto-dismiss after roughly 6 seconds (no countdown or progress bar shown).
- A new feedback event replaces the current snackbar; recovery for dismissals remains available later on Dismissed and for stars via the card.
- Failure feedback uses plain message/retry rather than an Undo affordance; offline actions update immediately with no per-item pending marker (banner explains sync; failed rollback uses plain notice).

## Tokens

`color.snackbar.background` / `foreground` / `action`; `color.focus.ring`; message text uses `font.family.ui` at a compact body size with heavier Undo weight (component-local until a compact role is validated); `motion.duration.standard` / `micro`, reduced motion.

## Accessibility

- Polite live region (status); does not steal focus or trap focus; Undo action keyboard reachable and labelled, target at least 44×44px.
- Message and action meet AA contrast in both themes; no colour-only meaning; 200% scaling wraps text without covering content; reduced motion respected.
- Timeout is long enough to read and act (~6s); the action is never the only path to recovery (Dismissed page, star visible, etc.).

## Related

State designs: [M-101 — Snackbars](../mocks.html#M-101). Mocks: M-05, M-44, M-47–M-50, M-67, M-73, M-90. Behaviour: [interaction-spec](../../../../experience/interaction-spec.md) feedback and swipe mechanics. Requirements: DIS-02, DIS-08, DIS-09, FAV-03, LATER-04, A11Y-02. Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
