# J14 — Sam reads from Source view

**Primary use case:** [UC-20](../use-case.md)

**Step mocks:** [M-123–M-127 storyboard](source-view-reading-mocks.html)

**Persona:** Sam · **Duration:** 3 minutes · **Device:** phone or desktop keyboard

1. Opens Source view ([canonical M-23](../mocks.html#M-23)): limit note, Show read off; unread and in-progress cards visible; no cap or counts.
2. Opens an unread article; first user-driven scroll via keyboard (Page Down) or assistive scrolling starts **In progress**; pointer/touch is not required.
3. Returns to Source view: the card stays visible with quiet line and In progress label despite Show read off; position is saved.
4. Explicit Refresh in Source view keeps In progress state and progress; launch/resume never auto-refreshes.
5. Reopens the in-progress article from Source view: resumes saved position and quiet indicator; Back returns to the same Source view place.

**Emotional arc:** find the older piece → start without friction → trust it stays found and keeps its place.

**Design implication:** Source view behaves like Feed for reading state; keyboard and assistive scrolling are first-class user-driven scroll; Show read off keeps in-progress visible while hiding read.
