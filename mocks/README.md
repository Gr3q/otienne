# UI mocks

Open [`index.html`](index.html) in any browser to view the static mobile mockups. It is self-contained (no build, no dependencies, no external assets).

These mocks are for reviewing behavior and visual direction during the design phase. **Epoch 1 deferred mocks** — M-12–M-15 (Add feed / More options) and M-19–M-20 (onboarding) — are retained and marked deferred (OQ-09 resolved); Epoch 0 has no Add feed or onboarding flow, and accounts with no sources see the empty Feed state in M-34. Names, copy, colours, and layout are proposals. Visual direction follows [`../docs/foundations/visual/design-system.md`](../docs/foundations/visual/design-system.md): warm low-chroma monochrome chrome, sparse provisional accents (Attention/Caution), content-only colour (favicons/images), and light/dark themes. Use the **Preview dark theme** switch at the top right to view every mock in dark mode; M-24–M-26 show representative dark screens directly.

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
| M-12 | S-10 Add feed | (Epoch 1 — deferred) Address entry step |
| M-13 | S-12 Add feed | (Epoch 1 — deferred) Preview with sample items, editable name, collapsed More options; no category picker |
| M-14 | S-13 More options | (Epoch 1 — deferred) Progressive advanced sections with Test access example; feed-derived filtering is a separate Epoch 1 direction (CUR-12) |
| M-15 | S-14 Add feed | (Epoch 1 — deferred) Success confirmation with Done / Add another; no category |
| M-16 | S-03 Empty | "You're all caught up" when no unread or in-progress; Show read action (no Add a feed in Epoch 0; heading awaits OQ-10) |
| M-17 | S-03 Offline | Offline banner; queued reading/progress/read-later/star/dismiss |
| M-18 | S-02 Session expired | In-place sign-in prompt preserving context |
| M-19 | S-17 Onboarding Welcome | (Epoch 1 — deferred) One calm welcome screen; Add your first feed / Skip for now; no principle strip or Import action |
| M-20 | S-18 First-feed success | (Epoch 1 — deferred) Confirmation, Start reading, Add another feed; no hint or limit question |
| M-21 | S-19 Feed controls | Show read (off hides finished, keeps unread + in-progress), Newest per feed, sources, Reset; no Add a feed row in Epoch 0 |
| M-22 | S-20 Source controls | Include in Feed switch, Newest per feed override, Open source view |
| M-23 | S-21 Source view | All eligible items from one source, no cap; deferred stay; compact top bar |
| M-24 | S-03 Feed | Dark theme: warm charcoal surfaces, reading states/progress, same monochrome logic |
| M-25 | S-06 Reader | Dark theme: reading typography, bookmark/progress states, controls on charcoal |
| M-26 | S-19 Feed controls | Dark theme: corrected Show read helper, sheet/scrim depth, provisional Caution on Reset; no Add a feed row |
| M-27 | S-03 Feed | First populated list: one-time dismissible hint (dismiss / read later); recallable in Help |
| M-28 | S-23 Later | Read later + In progress sections; four-item nav; no counts or percentages |
| M-29 | S-06 Reader | In-progress resume, quiet reading-progress line, saved bookmark, star, More |
| M-30 | S-03 Feed | In-progress card with quiet progress line in Feed; finished hidden with Show read off |
| M-31 | S-03 Feed | Cards show compact reading time + word count when content is available |
| M-32 | S-24 Reading settings | Live preview, presets, typography/spacing/width, accessible font, progress toggle, immersive mode |
| M-33 | S-06 Reader | Contents/outline sheet for long articles; no counts |
| M-34 | S-03 Empty | Epoch 0 no-sources state: "No sources yet", Refresh · Feed controls; no Welcome/Add feed |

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
8. **Add feed (M-12–M-15, Epoch 1 — deferred)**: the entire Add feed flow moved to Epoch 1 (OQ-09 resolved); Epoch 0 has no entry point, no top-bar +, and no empty-state CTA. Deferred quick path has URL → preview → editable name → Add (no category picker); advanced options sit behind More options; feed-derived direct filtering is an Epoch 1 direction (CUR-12).
10. **System states** — offline, empty, and session expiry are designed, not left to browser defaults.
11. **First launch (Epoch 0) & onboarding (Epoch 1 deferred, M-19–M-20)** — Epoch 0 opens directly to Feed with no Welcome; an account with no sources sees "No sources yet" (M-34). The one-time gesture hint remains Epoch 0 on the first populated list (M-27); Help lives in Account. Deferred Epoch 1 onboarding stays minimal and visual and is skippable.
12. **Content controls (M-21, M-22, M-23, M-34)** — top-bar sliders opens Feed controls. In Epoch 0 Your sources has no Add a feed row and a reader with no sources sees "No sources yet" (M-34). First X per feed caps each source's Feed contribution (First 5 example), Include in Feed excludes a source from Feed only, and Source view shows everything eligible from a source without a cap. No counts of hidden/unread items are shown. The controls never change reading state, progress, read later, star, or dismiss, and never delete articles; Reset only resets presentation settings.
13. **Visual system (all mocks; M-24–M-26 dark)** — warm monochrome chrome; filled star is monochrome; favicons/article images are the only regular colour; Attention accent appears only on deferred Epoch 1 onboarding primary actions, Caution only on Reset presentation settings/refresh error (roles adopted; exact hues provisional pending contrast/calm validation); light and dark keep the same hierarchy and state cues. Use the top-right preview switch to compare themes.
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
