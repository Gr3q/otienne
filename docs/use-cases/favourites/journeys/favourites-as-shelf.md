# J8 — Favourites as a shelf, not a queue

**Primary use case:** [UC-11](../use-case.md)

**Persona:** Sam · **Duration:** occasional

1. Sam opens Favourites from the bottom navigation. Starred cards are there — read, in-progress, and unread mixed, because Show read defaults to on here.
2. One favourite is read; its title is muted with a subtle Read marker. Another is in progress with a quiet progress line. Another is unread and full contrast.
3. Sam opens the unread one. It becomes in progress after a meaningful scroll and remains in Favourites with progress; finishing marks it read (still visible because Show read is on).
4. Sam decides she no longer needs one bookmarked item and taps the star button to unstar it. It slides away with an Undo toast. Right swipe would save/remove it in Later, not unstar.
5. If she had dismissed a favourite on Feed, it would also vanish from Favourites — because dismissed means hidden everywhere except Dismissed — and its star would still be waiting if she restores it.

**Design implication:** Favourites is a deliberate library. Dismissal overrides list membership everywhere except the Dismissed page; undo and restore keep it safe.

---
