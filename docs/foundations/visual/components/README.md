# Components

Component catalogue for the visual design system. Components are part of the design corpus: mocks are visual references, approved designs are promoted from mocks, and the app UI is implemented from this corpus. The catalogue separates reusable **UI** controls and messages (`ui/`) from composed **blocks** (`blocks/`) used in screens. Empty, loading, and error states belong to the block where they appear — not to standalone components.

Every catalogue entry has a canonical HTML state design in [`mocks.html`](mocks.html) (M-95–M-108), showing its variants and states with CSS and HTML. Specs cover purpose, anatomy, rules, token usage, accessibility, and mock references in design language only — no stack, framework, or implementation code.

## UI

| Component | Spec | State design | Covers |
| --- | --- | --- | --- |
| Buttons | [ui/buttons.md](ui/buttons.md) | [M-95](mocks.html#M-95) | Primary, secondary, ghost, soft, Attention actions; sizes; rest/hover/pressed/focus/disabled/pending |
| Icon buttons | [ui/icon-buttons.md](ui/icon-buttons.md) | [M-96](mocks.html#M-96) | Icon-only actions: star, bookmark, back, refresh, Feed controls, more; active/selected |
| Inputs | [ui/inputs.md](ui/inputs.md) | [M-97](mocks.html#M-97) | Text fields, search, select rows, password, validation and disabled states |
| Switches | [ui/switches.md](ui/switches.md) | [M-98](mocks.html#M-98) | On/off settings and filters; top-bar Show read toggle pill |
| Choices | [ui/choices.md](ui/choices.md) | [M-99](mocks.html#M-99) | Single-choice rows, presets, limit selectors, custom-value errors |
| Banners | [ui/banners.md](ui/banners.md) | [M-100](mocks.html#M-100) | Offline/refresh-error banners, quiet inline notes, new-articles pill, status text |
| Snackbars | [ui/snackbars.md](ui/snackbars.md) | [M-101](mocks.html#M-101) | Undo feedback, transient confirmation, placement above bottom nav |

## Blocks

| Block | Spec | State design | Covers |
| --- | --- | --- | --- |
| Cards | [blocks/cards.md](blocks/cards.md) | [M-102](mocks.html#M-102) | Article card anatomy; unread, in-progress, read, starred, deferred, dismissed states; swipe underlays; focus/pressed |
| Card list | [blocks/card-list.md](blocks/card-list.md) | [M-103](mocks.html#M-103) | Shared Feed/Later/Favourites/Dismissed/Source list block; contexts; **empty states**; loading skeleton; error/offline |
| Top bar | [blocks/top-bar.md](blocks/top-bar.md) | [M-104](mocks.html#M-104) | Screen title and global actions; Feed/Source/Dismissed variants; Show read state; busy/focus |
| Bottom nav | [blocks/bottom-nav.md](blocks/bottom-nav.md) | [M-105](mocks.html#M-105) | Feed · Later · Favourites navigation; active, hover, pressed, focus |
| Sheets | [blocks/sheets.md](blocks/sheets.md) | [M-106](mocks.html#M-106) | Feed/Source controls, Contents, Reading settings, Account sheets |
| Dialogs | [blocks/dialogs.md](blocks/dialogs.md) | [M-107](mocks.html#M-107) | Confirmations and interruptions; safe defaults, destructive actions |
| Reader content | [blocks/reader-content.md](blocks/reader-content.md) | [M-108](mocks.html#M-108) | Article reading surface, progress, **loading/unavailable/error** states, immersive mode, Contents/settings interplay |

## Conventions

- **Base reset:** `mock.css` starts with a global base reset (border-box sizing, zero default margins/padding/borders, unstyled headings/lists/controls, base UI sans-serif and line-height), mirroring the app assumption. Components declare their own typography, spacing, list markers, and control styles rather than relying on browser defaults.
- **Source of truth:** these rules and the state designs in [`mocks.html`](mocks.html) live in the design corpus. Use-case and journey mocks show scenarios; component state boards show every variant/state. Link to canonical frames/boards rather than duplicating markup.
- **State ownership:** empty states and list loading/error are states of [card-list](blocks/card-list.md); Reader loading, unavailable, and error states are states of [reader-content](blocks/reader-content.md). Do not create standalone empty-state or skeleton components. Deferred Add feed discovery empty copy belongs to the Post-Version 0 Add feed flow when catalogued.
- **Tokens:** components reference token paths from [tokens](../tokens/README.md) and [themes](../themes/README.md) rather than copying values. Current token values are illustrative and provisional where flagged.
- **States:** every interactive component defines rest, hover (pointer), pressed, focus, selected, disabled, pending, and error where applicable; state meaning never relies on colour alone (VIS-05, VIS-21). Static boards use state classes alongside real pseudo-states.
- **Cursor & selection:** interactive controls use a pointer cursor on pointer devices even though the product is mobile-first; disabled controls use not-allowed and pending controls use progress. Interactive control labels are not text-selectable; article/card content and form fields stay selectable.
- **Targets:** interactive targets are at least 44×44px (VIS-12, A11Y-01). Some static mocks draw compact 28–32px visual glyph boxes; the hit area must still meet the minimum, noted in each component spec.
- **Focus:** visible inset focus treatment in both themes: a 2px ring with an inner contrast gap on controls, and a focus border plus inset halo on fields (`focus.ring`, `focus.halo`, `focus.ring.width`, `focus.halo.width`), so it never clips at control, sheet, scroll-container, or screen edges.
- **Motion:** use provisional `motion.duration.*` tiers; reduced motion replaces movement with instant or short fades and stops the skeleton pulse (VIS-20); no ambient or looping animation except the slow, low-contrast skeleton pulse (VIS-19).
- **Content rules:** no unread counts, badges, or progress percentages anywhere; dismiss, read later, starred, reading state, and progress stay independent; no notifications or automatic refresh of a saved feed (only a first snapshot pull when none exists); calm, plain copy.
- **Accessibility:** labels, keyboard operation, focus order, live regions, focus trap and return for overlays, screen-reader names, 200% text scaling, reduced motion.
- **Deferred designs:** Post-Version 0 flows (Add feed, onboarding) are marked; their components stay in the catalogue because the designs are retained.
