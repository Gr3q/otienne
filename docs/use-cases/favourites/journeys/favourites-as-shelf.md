# J8 — Favourites as a shelf, not a queue

**Primary use case:** [UC-11](../use-case.md)

**Persona:** Sam · **Duration:** occasional

1. Sam opens Favourites from the bottom navigation. Starred cards are there — read and unread mixed, because Show read defaults to on here.
2. One favourite is read; its title is muted with a subtle Read marker. Another is unread and full contrast.
3. Sam opens the unread one. It remains in Favourites after being read (with Show read on) marked as read.
4. Sam decides she no longer needs one bookmarked item and swipes right to unstar it. It slides away with an Undo toast.
5. If she had dismissed a favourite on Feed, it would also vanish from Favourites — because dismissed means hidden everywhere except Dismissed — and its star would still be waiting if she restores it.

**Design implication:** Favourites is a deliberate library. Dismissal overrides list membership everywhere except the Dismissed page; undo and restore keep it safe.

---
