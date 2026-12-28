# UI mocks

Open [`index.html`](index.html) in any browser. Self-contained (no build/dependencies/external assets).

Review behavior/visual direction for design phase. **Epoch 1 deferred:** M-12–M-15 (Add feed/More options), M-19–M-20 (onboarding) retained/marked deferred (OQ-09); Epoch 0 has no Add feed/onboarding, no-sources state M-34. Names/copy/colours/layout proposals; visual direction [`../docs/foundations/visual/design-system.md`](../docs/foundations/visual/design-system.md): warm low-chroma monochrome chrome, sparse provisional accents, content-only colour, light/dark themes. Use **Preview dark theme** top-right (M-24–M-26 representative dark).

## Mock index

| Mock | Screen | What it demonstrates |
| --- | --- | --- |
| M-01 | S-01 Sign in | SSO redirect; no local passwords/sign-up |
| M-02 | S-03 Feed | Calm newest-first list; Refresh; no unread counts; Show read off; star; four-item nav |
| M-03 | S-03 Feed | Swipe left → **Dismiss** underlay (monochrome icon+label) |
| M-04 | S-03 Feed | Swipe right → **Read later** underlay |
| M-05 | S-03 Feed | After dismiss: card removed + **Dismissed · Undo** |
| M-06 | S-03 Feed | Show read on: read muted + Read marker; in-progress progress line |
| M-07 | S-04 Favourites | Starred non-dismissed; Show read on; unread/in-progress/read visible |
| M-08 | S-05 Dismissed | Only place dismissed cards; states preserved; Restore/Read later |
| M-09 | S-06 Reader | Reading view; Read later bookmark, Star, More; opening stays unread until meaningful scroll |
| M-12 | S-10 Add feed | **Epoch 1 deferred** address entry |
| M-13 | S-12 Add feed | **Epoch 1 deferred** preview sample items/editable name/More options; no category picker |
| M-14 | S-13 More options | **Epoch 1 deferred** progressive advanced sections/Test access; feed-derived filtering separate Epoch 1 direction (CUR-12) |
| M-15 | S-14 Add feed | **Epoch 1 deferred** success Done/Add another; no category |
| M-16 | S-03 Empty | "You're all caught up" when no unread/in-progress; Show read (no Add feed Epoch 0) |
| M-17 | S-03 Offline | Offline banner; queued reading/progress/later/star/dismiss |
| M-18 | S-02 Session expired | In-place sign-in preserving context |
| M-19 | S-17 Onboarding Welcome | **Epoch 1 deferred** calm Welcome; Add your first feed/Skip for now; no principle strip/Import |
| M-20 | S-18 First-feed success | **Epoch 1 deferred** confirmation, Start reading, Add another; no hint/limit question |
| M-21 | S-19 Feed controls | Show read, Newest per feed, sources, Reset; no Add a feed row Epoch 0 |
| M-22 | S-20 Source controls | Include in Feed switch, Newest override, Open source view |
| M-23 | S-21 Source view | All eligible source items no cap; deferred stay; compact top bar |
| M-24 | S-03 Feed | Dark theme: warm charcoal, reading states/progress, same monochrome logic |
| M-25 | S-06 Reader | Dark theme: reading typography, bookmark/progress, controls on charcoal |
| M-26 | S-19 Feed controls | Dark: Show read helper, sheet/scrim depth, provisional Caution Reset; no Add row |
| M-27 | S-03 Feed | First populated list: one-time dismissible gesture hint; recallable Help |
| M-28 | S-23 Later | Read later + In progress sections; four-item nav; no counts/percentages |
| M-29 | S-06 Reader | In-progress resume, quiet progress line, bookmark, star, More |
| M-30 | S-03 Feed | In-progress card with quiet line; finished hidden Show read off |
| M-31 | S-03 Feed | Compact reading time + word count when content available |
| M-32 | S-24 Reading settings | Live preview, presets, typography/spacing/width, accessible font, progress toggle, immersive |
| M-33 | S-06 Reader | Contents/outline sheet for long articles; no counts |
| M-34 | S-03 Empty | Epoch 0 no-sources: "No sources yet", Refresh · Feed controls; no Welcome/Add feed |

## Tags deferred

Tags/auto-tagging removed initial design (OQ-08/OQ-44). No tag chips, Tag view, or Tags sheet in initial mock set.

## Behaviors to verify while reviewing

1. **No unread counts anywhere** — top bars, nav, cards, empty states, copy, a11y names.
2. **Reading states distinct without pressure** — unread full contrast; in-progress quiet line/label no percentage (M-06/M-29/M-30); read dimmed + Read marker; never colour alone.
3. **States independent** — dismiss/read later/reading state/progress/star visually + behaviorally separate; dismiss/defer/star don't mark read/change progress. Chrome monochrome + sparse functional accents.
4. **Dismissed terminal for active lists** — vanishes Feed/Favourites/Later (M-05); only Dismissed (M-08).
5. **Undo immediate; Restore later** — snackbar vs Dismissed page.
6. **Gestures have alternatives** — star button, overflow, Reader bookmark, desktop/keyboard equivalents; right swipe = Read later not Star.
7. **Show read** — off hides read, keeps unread/in-progress; per-list state; defaults Feed/Source off, Later/Favourites/Dismissed on (OQ-02).
8. **Add feed (M-12–M-15, Epoch 1 deferred)** — Epoch 0 no entry/top-bar +/empty CTA (OQ-09); deferred quick path URL → preview → editable name → Add (no category); More options advanced; feed-derived direct filtering Epoch 1 direction (CUR-12).
9. **System states** — offline, empty, session expiry designed.
10. **First launch Epoch 0 & onboarding Epoch 1 (M-19–M-20)** — Epoch 0 direct Feed; no sources "No sources yet" (M-34); one-time hint remains Epoch 0 on first populated list (M-27), Help in Account; deferred onboarding minimal/skippable.
11. **Content controls (M-21/M-22/M-23/M-34)** — sliders opens Feed controls; Epoch 0 Your sources no Add a feed row; no sources M-34; First X caps each source Feed contribution (First 5 example); Include in Feed excludes Feed only; Source view all eligible no cap. No hidden/unread counts; controls never change reading state/progress/later/star/dismiss; never delete; Reset only presentation settings.
12. **Visual system (all mocks; M-24–M-26 dark)** — warm monochrome; filled star monochrome; favicons/article images only regular colour; Attention accent only deferred Epoch 1 onboarding primary actions; Caution only Reset/refresh error (roles adopted; hues provisional pending contrast/calm validation); light/dark same hierarchy/cues. Top-right preview switch compares themes.
13. **Refresh works without a gesture (M-02/M-23)** — visible Feed/Source Refresh; pull optional shortcut; status, zero-result "Up to date", "New articles", errors announced. Later/Favourites/Dismissed no Refresh.
14. **Later and reading progress (M-28/M-29/M-30)** — Later Read later + In progress sections, no duplicates/counts; in-progress starts meaningful scroll, quiet line, resumes, no percentages/timers/pressure.
15. **Reading comfort/metadata (M-31/M-32/M-33)** — cards compact reading time + word count when available; Reading settings Account with live preview/accessible presets/progress visibility/immersive; Contents for long articles; no countdowns/time-left claims/stats/streaks.

## Review links

- [Decisions/open questions](../docs/decisions.md)
- [Onboarding](../docs/experience/onboarding.md)
- [Content controls](../docs/experience/content-controls.md)
- [Interaction rules](../docs/experience/interaction-spec.md)
- [Screen specifications](../docs/experience/screen-specs.md)
- [Visual design system](../docs/foundations/visual/design-system.md)
- [Research](../docs/research.md)
