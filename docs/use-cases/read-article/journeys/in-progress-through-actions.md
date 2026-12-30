# J15 — Maya keeps an in-progress article through other actions

**Primary use case:** [UC-05](../use-case.md)

**Step mocks:** [M-128–M-133 storyboard](in-progress-through-actions-mocks.html)

**Persona:** Maya · **Duration:** 3 minutes · **Device:** phone

1. From Feed, defers the in-progress article to **Read later** (right swipe/bookmark): it leaves Feed only and appears under Later → Read later with bookmark and the same progress.
2. Removes it from Later (un-defers): “Removed from Later · Undo”; it moves to Later → In progress (still in progress, not deferred) and returns to Feed on the next explicit refresh if eligible; progress is preserved.
3. Stars the in-progress article: star fills; it appears in Favourites with the same progress and remains eligible Feed/Source/Later.
4. Unstars it: leaves Favourites with Undo; In progress state and progress stay unchanged; still in Feed/Source/Later as applicable.
5. Dismisses it from Feed: card leaves with “Dismissed · Undo”; the Dismissed page preserves its reading state and progress ([canonical dismissal journey J3](../../dismiss-article/journeys/mistake-and-recovery.md), [M-08](../../dismissed-articles/mocks.html#M-08)).
6. Restores it from Dismissed: returns to eligible lists with In progress progress/state, Later state, and star intact; no reset.

**Emotional arc:** organize without losing place → easy undo → trust nothing resets.

**Design implication:** Deferring/un-deferring, starring/unstarring, dismissing/restoring are independent of reading state; an in-progress article keeps its progress and resume position through every action.
