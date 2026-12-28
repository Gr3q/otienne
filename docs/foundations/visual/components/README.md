# Components

Component catalogue for the visual design system. Components are part of the design corpus: mocks are visual references, approved designs are promoted from mocks, and the app UI is implemented from this corpus. Each specification covers purpose, anatomy, variants and states, token usage, accessibility, and mock references in design language only — no stack, framework, or implementation code.

## Index

| Component | Spec | Covers | Representative mocks |
| --- | --- | --- | --- |
| Buttons | [buttons.md](buttons.md) | Primary, secondary, ghost, soft, Attention actions; sizes; busy state | M-01, M-92–M-94, M-16, M-34 |
| Icon buttons | [icon-buttons.md](icon-buttons.md) | Icon-only actions: star, bookmark, back, refresh, Feed controls, more | M-02, M-07, M-08, M-09, M-28 |
| Cards | [cards.md](cards.md) | Article card anatomy; reading, starred, deferred, dismissed states; swipe underlays | M-02, M-03–M-08, M-24, M-30–M-31 |
| Inputs | [inputs.md](inputs.md) | Text fields, search, select rows, validation | M-92–M-94, M-21, M-33 |
| Switches | [switches.md](switches.md) | On/off settings and filters | M-21, M-22, M-32 |
| Choices | [choices.md](choices.md) | Single-choice rows, presets, limit selectors | M-21, M-22, M-32, deferred M-54 |
| Sheets | [sheets.md](sheets.md) | Bottom sheets: Feed/Source controls, Contents, Reading settings, Account | M-21, M-22, M-32, M-33, M-91 |
| Dialogs | [dialogs.md](dialogs.md) | Confirmations and blocking interruptions | M-18, M-85 |
| Snackbars | [snackbars.md](snackbars.md) | Undo and transient action feedback | M-05, M-44, M-47–M-50 |
| Banners | [banners.md](banners.md) | Offline/refresh-error banners and quiet inline notes | M-17, M-23, M-27, M-65–M-69 |
| Top bar | [top-bar.md](top-bar.md) | Screen title and global actions | M-02, M-07, M-08, M-23, M-28 |
| Bottom nav | [bottom-nav.md](bottom-nav.md) | Feed · Later · Favourites navigation | M-02, M-07, M-08, M-28 |
| Empty states | [empty-states.md](empty-states.md) | Empty/error states with next actions | M-16, M-34 |
| Skeletons | [skeletons.md](skeletons.md) | Loading placeholders for lists and Reader | No dedicated frame yet |
| Reader content | [reader-content.md](reader-content.md) | Article reading surface, metadata, progress, settings interplay | M-09, M-25, M-29, M-32–M-33 |

## Conventions

- **Source of truth:** these rules live in the design corpus; mocks show visual direction and are owned by their use cases and journeys ([mock directory](../../../../mocks/index.html)). Link to canonical mock frames; never duplicate frames.
- **Tokens:** components reference token paths from [tokens](../tokens/README.md) and [themes](../themes/README.md) rather than copying values. Current token values are illustrative and provisional where flagged.
- **States:** every interactive component defines rest, hover (pointer), pressed, focus, selected, disabled, pending, and error where applicable; state meaning never relies on colour alone (VIS-05, VIS-21).
- **Targets:** interactive targets are at least 44×44px (VIS-12, A11Y-01). Some static mocks draw compact 28–32px visual glyph boxes; the hit area must still meet the minimum, noted in each component spec.
- **Focus:** visible focus ring at least 2px with offset or halo in both themes (`focus.ring`, `focus.halo`, `focus.ring.width`, `focus.halo.width`).
- **Motion:** use provisional `motion.duration.*` tiers; reduced motion replaces movement with instant or short fades (VIS-20); no ambient or looping animation (VIS-19).
- **Content rules:** no unread counts, badges, or progress percentages anywhere; dismiss, read later, starred, reading state, and progress stay independent; no notifications or automatic refresh; calm, plain copy.
- **Accessibility:** labels, keyboard operation, focus order, live regions, focus trap and return for overlays, screen-reader names, 200% text scaling, reduced motion.
- **Deferred designs:** Post-Version 0 flows (Add feed, onboarding) are marked; their components stay in the catalogue because the designs are retained.
- **Gaps:** where a rule exists but no mock frame or shared style exists yet (for example Skeletons, refresh-error banner, loading mocks), the spec says so rather than inventing a frame.
