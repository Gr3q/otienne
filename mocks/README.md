# UI mocks

Open [`index.html`](index.html) in any browser to view the static mobile mockups. It is self-contained (no build, no dependencies, no external assets).

These mocks are for reviewing behavior and visual direction during the design phase. Names, copy, colours, and layout are proposals. Visual direction follows [`../docs/foundations/visual/design-system.md`](../docs/foundations/visual/design-system.md): warm low-chroma monochrome chrome, sparse provisional accents (Attention/Caution), content-only colour (favicons/images), and light/dark themes. Use the **Preview dark theme** switch at the top right to view every mock in dark mode; M-24–M-26 show representative dark screens directly.

## Mock index

| Mock | Screen | What it demonstrates |
| --- | --- | --- |
| M-01 | S-01 Sign in | SSO redirect state; no local passwords/sign-up |
| M-02 | S-03 Feed | Calm main list; Refresh control; no unread counts; Show read off; tag chips; star control |
| M-03 | S-03 Feed | Swipe left → **Dismiss** underlay (neutral monochrome, icon + label) |
| M-04 | S-03 Feed | Swipe right → **Star / Unstar** underlay (neutral monochrome, icon + label) |
| M-05 | S-03 Feed | After dismissal: card removed; **Dismissed · Undo** snackbar |
| M-06 | S-03 Feed | Show read on: read card muted + subtle Read marker; toggle state visible |
| M-07 | S-04 Favourites | Starred, non-dismissed cards; Show read defaults on; read favourites visible |
| M-08 | S-05 Dismissed | The only place dismissed cards appear; Restore button and contextual Restore swipe |
| M-09 | S-06 Reader | Article reading view; all tags; Star + More actions; Open original |
| M-10 | S-08 Tags sheet | Searchable alphabetical tags; no counts |
| M-11 | S-07 Tag view | `#design` across feeds; same card shell; Show read off |
| M-12 | S-10 Add feed | Address entry step |
| M-13 | S-12 Add feed | Preview with sample items, editable name, category, collapsed More options |
| M-14 | S-13 More options | Progressive advanced sections with Test access example |
| M-15 | S-14 Add feed | Success confirmation with Done / Add another |
| M-16 | S-03 Empty | "You're all caught up" state with Show read and Add a feed actions |
| M-17 | S-03 Offline | Offline banner with cached cards |
| M-18 | S-02 Session expired | In-place sign-in prompt preserving context |
| M-19 | S-17 Onboarding Welcome | One calm welcome screen; Add first feed / Import / Maybe later; no principle strip |
| M-20 | S-18 First-feed success | Confirmation, Start reading, Add another feed; no hint or limit question |
| M-21 | S-19 Feed controls | Show read, Newest per feed (First 5 example), Your sources, Reset |
| M-22 | S-20 Source controls | Include in Feed switch, Newest per feed override, Open source view |
| M-23 | S-21 Source view | All eligible items from one source, limit note, no cap, same card actions; compact top bar |
| M-24 | S-03 Feed | Dark theme: warm charcoal surfaces, same monochrome states and content colour (favicons) |
| M-25 | S-06 Reader | Dark theme: reading typography, tags, and controls on charcoal |
| M-26 | S-19 Feed controls | Dark theme: sheet/scrim depth and provisional Caution accent on Reset presentation settings |
| M-27 | S-03 Feed | First populated list: one-time dismissible inline gesture hint; recallable in Help |

## Behaviors to verify while reviewing

1. **No unread counts exist anywhere** — not in top bars, nav, tags, cards, empty states, or mock copy.
2. **Read state is subtle** — dimmed card + Read marker; never colour alone (M-06).
3. **Dismiss is visually separate from read and star** — by label, icon, and interaction, not hue; dismiss does not mark read. Chrome is monochrome with only sparse functional accents.
4. **Dismissed is terminal for active lists** — it vanishes from Feed/Favourites/Tags (M-05) and lives only on Dismissed (M-08).
5. **Undo is immediate; Restore is later** — snackbar vs Dismissed page.
6. **Gestures have alternatives** — star button and overflow menu are present on cards; desktop/keyboard equivalents are described in the docs.
7. **Show read**: off on Feed and Tag views, on for Favourites and Dismissed (proposed — see OQ-02).
8. **Add feed**: the common path is URL → preview → add; all advanced FreshRSS options live behind More options (M-13/M-14).
9. **Tags are automatic and cross-feed** — no filing UI; tag views are the same calm card list.
10. **System states** — offline, empty, and session expiry are designed, not left to browser defaults.
11. **Onboarding (M-19, M-20, M-27)** — minimal and visual: Welcome (no principle strip) → first feed → confirmation + Start reading. No carousel or forced tour; the one-time gesture hint appears on the first populated list (M-27), and First X lives in Feed controls.
12. **Content controls (M-21, M-22, M-23)** — top-bar sliders opens Feed controls. First X per feed caps each source's Feed contribution (First 5 example), Include in Feed excludes a source from Feed only, and Source view shows everything eligible from a source without a cap. No counts of hidden/unread items are shown. The controls never mark articles read, star, dismiss, or delete them; Reset only resets presentation settings.
13. **Visual system (all mocks; M-24–M-26 dark)** — warm monochrome chrome; filled star is monochrome; favicons/article images are the only regular colour; Attention accent appears only on onboarding primary actions (provisional), Caution only on Reset presentation settings/refresh error (provisional); light and dark keep the same hierarchy and state cues. Use the top-right preview switch to compare themes.
14. **Refresh works without a gesture (M-02, M-11, M-23)** — Refresh is visible in Feed, Tag view, and Source view; pull-to-refresh is an optional touch shortcut; refresh status, zero-result "Up to date", "New articles", and errors are announced. Favourites and Dismissed have no Refresh control.

## Review links

- Decisions and open questions: [`../docs/decisions.md`](../docs/decisions.md)
- Onboarding: [`../docs/experience/onboarding.md`](../docs/experience/onboarding.md)
- Content controls: [`../docs/experience/content-controls.md`](../docs/experience/content-controls.md)
- Interaction rules: [`../docs/experience/interaction-spec.md`](../docs/experience/interaction-spec.md)
- Screen specifications: [`../docs/experience/screen-specs.md`](../docs/experience/screen-specs.md)
- Visual design system: [`../docs/foundations/visual/design-system.md`](../docs/foundations/visual/design-system.md)
- Research references: [`../docs/research.md`](../docs/research.md)
