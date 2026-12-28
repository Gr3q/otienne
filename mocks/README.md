# UI mocks

Open [`index.html`](index.html) in any browser to view the static mobile mockups. It is self-contained (no build, no dependencies, no external assets).

These mocks are for reviewing behavior and visual direction during the design phase. Names, copy, colours, and layout are proposals.

## Mock index

| Mock | Screen | What it demonstrates |
| --- | --- | --- |
| M-01 | S-01 Sign in | SSO redirect state; no local passwords/sign-up |
| M-02 | S-03 Feed | Calm main list; no unread counts; Show read off; tag chips; star control |
| M-03 | S-03 Feed | Swipe left → **Dismiss** underlay (muted clay, icon + label) |
| M-04 | S-03 Feed | Swipe right → **Star / Unstar** underlay (gold, icon + label) |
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

## Behaviors to verify while reviewing

1. **No unread counts exist anywhere** — not in top bars, nav, tags, cards, empty states, or mock copy.
2. **Read state is subtle** — dimmed card + Read marker; never colour alone (M-06).
3. **Dismiss is visually separate from read and star** — clay vs gold vs sage; dismiss does not mark read.
4. **Dismissed is terminal for active lists** — it vanishes from Feed/Favourites/Tags (M-05) and lives only on Dismissed (M-08).
5. **Undo is immediate; Restore is later** — snackbar vs Dismissed page.
6. **Gestures have alternatives** — star button and overflow menu are present on cards; desktop/keyboard equivalents are described in the docs.
7. **Show read**: off on Feed and Tag views, on for Favourites and Dismissed (proposed — see OQ-02).
8. **Add feed**: the common path is URL → preview → add; all advanced FreshRSS options live behind More options (M-13/M-14).
9. **Tags are automatic and cross-feed** — no filing UI; tag views are the same calm card list.
10. **System states** — offline, empty, and session expiry are designed, not left to browser defaults.

## Review links

- Open questions: [`../docs/08-open-questions.md`](../docs/08-open-questions.md)
- Interaction rules: [`../docs/06-ux-interaction-spec.md`](../docs/06-ux-interaction-spec.md)
- Screen specifications: [`../docs/07-screen-specs.md`](../docs/07-screen-specs.md)
