# UI mocks

Open [`index.html`](index.html) in any browser to view the static mobile mockups. It is self-contained (no build, no dependencies, no external assets).

These mocks are for reviewing behavior and visual direction during the design phase. Names, copy, colours, and layout are proposals. Visual direction follows [`../docs/foundations/visual/design-system.md`](../docs/foundations/visual/design-system.md): warm low-chroma monochrome chrome, sparse provisional accents (Attention/Caution), content-only colour (favicons/images), and light/dark themes. Use the **Preview dark theme** switch at the top right to view every mock in dark mode; M-24–M-26 show representative dark screens directly.

## Mock index

| Mock | Screen | What it demonstrates |
| --- | --- | --- |
| M-01 | S-01 Sign in | SSO redirect state; no local passwords/sign-up |
| M-02 | S-03 Feed | Calm main list; Refresh control; no unread counts; Show read off; star control; four-item nav |
| M-03 | S-03 Feed | Swipe left → **Dismiss** underlay (neutral monochrome, icon + label) |
| M-04 | S-03 Feed | Swipe right → **Read later** underlay (neutral monochrome, icon + label) |
| M-05 | S-03 Feed | After dismissal: card removed; **Dismissed · Undo** snackbar |
| M-06 | S-03 Feed | Show read on: read card muted + Read marker; in-progress card with quiet progress line |
| M-07 | S-04 Favourites | Starred, non-dismissed cards; Show read defaults on; unread, in-progress, and read visible |
| M-08 | S-05 Dismissed | The only place dismissed cards appear; states preserved; Restore and Read later |
| M-09 | S-06 Reader | Article reading view; Read later bookmark, Star, More; opening stays unread until meaningful scroll |
| M-12 | S-10 Add feed | Address entry step |
| M-13 | S-12 Add feed | Preview with sample items, editable name, category, collapsed More options |
| M-14 | S-13 More options | Progressive advanced sections with Test access example |
| M-15 | S-14 Add feed | Success confirmation with Done / Add another |
| M-16 | S-03 Empty | "You're all caught up" when no unread or in-progress; Show read and Add a feed |
| M-17 | S-03 Offline | Offline banner; queued reading/progress/read-later/star/dismiss |
| M-18 | S-02 Session expired | In-place sign-in prompt preserving context |
| M-19 | S-17 Onboarding Welcome | One calm welcome screen; Add first feed / Skip for now; no principle strip or Import action in Epoch 0 |
| M-20 | S-18 First-feed success | Confirmation, Start reading, Add another feed; no hint or limit question |
| M-21 | S-19 Feed controls | Show read (off hides finished, keeps unread + in-progress), Newest per feed, sources, Reset |
| M-22 | S-20 Source controls | Include in Feed switch, Newest per feed override, Open source view |
| M-23 | S-21 Source view | All eligible items from one source, no cap; deferred stay; compact top bar |
| M-24 | S-03 Feed | Dark theme: warm charcoal surfaces, reading states/progress, same monochrome logic |
| M-25 | S-06 Reader | Dark theme: reading typography, bookmark/progress states, controls on charcoal |
| M-26 | S-19 Feed controls | Dark theme: corrected Show read helper, sheet/scrim depth, provisional Caution on Reset |
| M-27 | S-03 Feed | First populated list: one-time dismissible hint (dismiss / read later); recallable in Help |
| M-28 | S-23 Later | Read later + In progress sections; four-item nav; no counts or percentages |
| M-29 | S-06 Reader | In-progress resume, quiet reading-progress line, saved bookmark, star, More |
| M-30 | S-03 Feed | In-progress card with quiet progress line in Feed; finished hidden with Show read off |
| M-31 | S-03 Feed | Cards show compact reading time + word count when content is available |
| M-32 | S-24 Reading settings | Live preview, presets, typography/spacing/width, accessible font, progress toggle, immersive mode |
| M-33 | S-06 Reader | Contents/outline sheet for long articles; no counts |

## Tags deferred

Tags and auto-tagging are removed from the initial design (OQ-08 resolved; OQ-44). No tag chips, Tag view, or Tags sheet are part of the initial mock set.

## Behaviors to verify while reviewing

1. **No unread counts exist anywhere** — not in top bars, nav, cards, empty states, or mock copy.
2. **Reading states are distinct without pressure** — unread full contrast; in-progress quiet progress line/label, no percentage (M-06, M-29, M-30); read dimmed + Read marker; never colour alone.
3. **States are independent** — dismiss, read later, reading state/progress, and star are visually and behaviorally separate; dismiss, defer, and star do not mark read or change progress. Chrome is monochrome with only sparse functional accents.
4. **Dismissed is terminal for active lists** — it vanishes from Feed/Favourites/Later (M-05) and lives only on Dismissed (M-08).
5. **Undo is immediate; Restore is later** — snackbar vs Dismissed page.
6. **Gestures have alternatives** — star button, overflow menu, Reader bookmark, and desktop/keyboard equivalents are present; right swipe toggles Read later, not Star.
7. **Show read**: off hides finished/read and keeps unread + in-progress; each list keeps its own state; defaults off on Feed and Source view, on for Later/Favourites/Dismissed (OQ-02 resolved).
8. **Add feed (M-21, M-12–M-15)**: entry is Feed controls → Your sources → Add a feed or empty-state CTA; no top-bar + in Epoch 0. Common path is URL → preview → add; advanced options live behind More options (M-13/M-14).
10. **System states** — offline, empty, and session expiry are designed, not left to browser defaults.
11. **Onboarding (M-19, M-20, M-27)** — minimal and visual: Welcome (no principle strip) → first feed → confirmation + Start reading. No carousel or forced tour; the one-time gesture hint appears on the first populated list (M-27), and First X lives in Feed controls.
12. **Content controls (M-21, M-22, M-23)** — top-bar sliders opens Feed controls. First X per feed caps each source's Feed contribution (First 5 example), Include in Feed excludes a source from Feed only, and Source view shows everything eligible from a source without a cap. No counts of hidden/unread items are shown. The controls never change reading state, progress, read later, star, or dismiss, and never delete articles; Reset only resets presentation settings.
13. **Visual system (all mocks; M-24–M-26 dark)** — warm monochrome chrome; filled star is monochrome; favicons/article images are the only regular colour; Attention accent appears only on onboarding primary actions, Caution only on Reset presentation settings/refresh error (roles adopted; exact hues provisional pending contrast/calm validation); light and dark keep the same hierarchy and state cues. Use the top-right preview switch to compare themes.
14. **Refresh works without a gesture (M-02, M-23)** — Refresh is visible in Feed and Source view; pull-to-refresh is an optional touch shortcut; refresh status, zero-result "Up to date", "New articles", and errors are announced. Later, Favourites, and Dismissed have no Refresh control.
15. **Later and reading progress (M-28, M-29, M-30)** — Later has Read later and In progress sections with no duplicates or counts. In-progress starts after meaningful scroll, shows a quiet progress line, resumes position, and never shows percentages, timers, or pressure cues.
16. **Reading comfort and metadata (M-31, M-32, M-33)** — Cards show compact reading time + word count when content is available; Reading settings live in Account with a live preview, accessible presets, progress visibility, and immersive tap-to-toggle; Contents appears for long articles. No countdowns, time-left claims, reading stats, or streaks.

## Review links

- Decisions and open questions: [`../docs/decisions.md`](../docs/decisions.md)
- Onboarding: [`../docs/experience/onboarding.md`](../docs/experience/onboarding.md)
- Content controls: [`../docs/experience/content-controls.md`](../docs/experience/content-controls.md)
- Interaction rules: [`../docs/experience/interaction-spec.md`](../docs/experience/interaction-spec.md)
- Screen specifications: [`../docs/experience/screen-specs.md`](../docs/experience/screen-specs.md)
- Visual design system: [`../docs/foundations/visual/design-system.md`](../docs/foundations/visual/design-system.md)
- Research references: [`../docs/research.md`](../docs/research.md)
