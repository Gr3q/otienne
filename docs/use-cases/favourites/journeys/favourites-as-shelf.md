# J8 — Favourites as a shelf, not a queue

**Primary use case:** [UC-11](../use-case.md)

**Step mocks:** [M-70–M-74 storyboard](favourites-as-shelf-mocks.html)

**Persona:** Sam · **Duration:** occasional

1. Sam opens Favourites; starred cards show read, in-progress, unread mixed (Show read defaults on).
2. Read favourite muted + Read marker; in-progress has quiet line; unread full contrast.
3. Opens unread; first user-driven scroll → in progress, stays Favourites with progress; finish marks read (still visible Show read on).
4. Unstars an item via star button; slides away with Undo; right swipe would toggle Later.
5. Dismissing a favourite removes from Favourites; Dismissed page (Account → Dismissed articles) keeps star until restored.

**Design implication:** Favourites is deliberate library; dismissal overrides list membership everywhere except Dismissed; undo/restore keep it safe.
