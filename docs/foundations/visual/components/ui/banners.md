# Banners and inline notes

Non-blocking messages below the top bar and quiet inline notes inside lists and screens. None of these are notifications; they stay within the screen the reader is using and never pull the reader back.

## Variants

- **Offline banner** — neutral soft surface (`color.background.soft`, `color.border.default`, `color.text.muted`) with icon + text: "Offline — showing saved articles. Changes will sync when you're back online." Appears below the top bar, auto-clears on reconnect, never blocks scroll, and cached cards stay usable.
- **Refresh error banner** — provisional Caution tint (`color.accent.caution.soft`, `color.accent.caution.text`, `color.accent.caution.border`) with "Couldn't refresh. Showing saved articles." and a "Try again" action. Persistent while the problem remains; with no cached list, the error empty state replaces the list instead. No raw codes; expandable details optional.
- **Inline info note** — quiet surface row/card for contextual help and notes: the one-time gesture hint ("Swipe left to dismiss, right to read later — or use the buttons and card menu." + Dismiss), source limit/excluded notes ("Feed shows the newest 5 from this source. You're seeing everything here." + Change; "Not included in Feed" + Include), and similar sheet/inline explanations.
- **Status feedback** — transient inline status such as "Refreshing…" and "Up to date", and the text-only "New articles" pill that scrolls to top after an explicit refresh while scrolled. Status is plain text with no counts, timestamps, or freshness cues.

## States and behaviour

- Show/hide with calm fade; offline auto-clears on reconnect; reduced motion instant/fade; hint Dismiss is persistent per account state; error action retries the refresh.
- Meanings are carried by text (and icons), never colour alone; no counts, hidden-item counts, freshness timestamps, or automatic-refresh cues.
- Placement: between top bar and list/content; never covers primary controls; safe-area aware; works in both themes.
- Persistent surfaces are reserved for offline, errors, and required notes; success works stay quiet and transient.

## Tokens

`color.background.soft`, `color.border.default`, `color.text.muted` / `control` / `primary`, `color.accent.caution.*` (provisional), `color.focus.ring`, `radius.small` / `control`, `typography.meta` / `body.ui` / `label`, `motion.duration.micro` / `standard`, reduced motion.

## Accessibility

- Offline/reconnect/refresh failure/rollback announce through a polite live region; Try again / Change / Include / Dismiss are real controls with at least 44×44px targets, keyboard focusable and labelled.
- The gesture hint is never modal, never traps focus, and stays readable/announced; Dismiss persists (ONB-06, ONB-10).
- Text wraps at 200% scaling; contrast AA in both themes; no colour-only meaning; icon decorative or paired with text.

## Related

State designs: [M-100 — Banners and inline notes](../mocks.html#M-100). Mocks: M-17 and M-65–M-69 (offline journey), M-27 (gesture hint), M-23 (source limit note), M-22 / M-83 (inline notes), M-59 / M-78 (deferred notes). Requirements: FEED-08, PLAT-02, ONB-06, ONB-09, ONB-10, A11Y-06. Behaviour: [interaction-spec](../../../../experience/interaction-spec.md) feedback, loading, errors, offline. Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
