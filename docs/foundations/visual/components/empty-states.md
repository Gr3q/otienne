# Empty states

Explain an empty, unavailable, or failed list/result and offer the relevant next action, while keeping the list shell (top bar and nav) in place.

## Anatomy

Optional monochrome illustration/mark (simple geometric line language in a soft surface well; no stock photos, emoji, coloured spot illustrations, or gradients; decorative art is hidden from assistive tech). Heading (screen-title serif role) + short calm copy (muted UI body) + action column with at most one primary and one quiet secondary action, stacked full-width in narrow action columns (~220px in mocks).

Canonical variants and copy live in the empty-state table in [interaction-spec](../../../experience/interaction-spec.md#empty-states):

- Feed caught up ("You're all caught up" + Show read)
- Feed truly empty ("No articles yet" + Refresh)
- Feed no sources ("No sources yet" + Refresh / Feed controls)
- Feed no sources included ("No sources are included in Feed" + Open Feed controls)
- Feed waiting first articles ("Your feed is ready" + Refresh / View Feed controls)
- Favourites, Later, Dismissed empties (Go to Feed)
- Source view empty (Show read where relevant, Back)
- Load error without cache ("Couldn't load your feed." / "Check your connection and try again." / Try again)
- Deferred Add feed discovery empty ("No feed found" + Edit address / Try again)

Errors use the same calm structure, never raw codes (optional details disclosure); loading uses [skeletons](skeletons.md), not an empty state.

## States

Actions have rest/hover/pressed/focus states with ≥44×44px targets and inline busy state ("Refreshing…") without a blocking spinner. Calm fade only; reduced motion instant. Copy never uses counts, hidden-item counts, unread wording, guilt, or exclamation marks. Show read actions toggle the list's filter; retry keeps the user in context.

## Tokens

`color.background.screen` / `soft`, `color.text.primary` / `muted` / `control`, `color.border.default` / `strong`, `shadow.card` where an action card is shown, `radius.control` / `pill`, `typography.title.screen`, `typography.body.ui`, `typography.button`, `motion.duration.micro` / `standard`, reduced motion, `size.target.min`.

## Accessibility

- Heading hierarchy per screen; heading focus on screen change where specified; dynamic empty states announce politely.
- Actions are labelled, keyboard/screen-reader operable, ordered primary then secondary; art is decorative and hidden.
- Contrast AA both themes; copy readable; 200% scaling scrolls without clipping; no focus trap; no counts/percentages in copy or names.

## Related

Mocks: M-16, M-34; copy in [interaction-spec](../../../experience/interaction-spec.md#empty-states); screens S-03, S-04, S-05, S-21, S-23. Requirements: FEED-07, CUR-06, VIS-15, VIS-03, A11Y. Tokens: [tokens](../tokens/README.md), [themes](../themes/README.md).
