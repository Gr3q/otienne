# J11 — A long essay across two sessions

**Primary use case:** [UC-22](../use-case.md)

**Persona:** Maya · **Duration:** two short sessions · **Device:** phone, installed PWA

1. Maya opens a long essay from Feed. She reads the first screen and scrolls; after about a viewport the article quietly moves to **In progress**, with a thin progress line on its card and in the Reader. Nothing says "unfinished" and no percentage appears.
2. She taps the bookmark in the Reader because she wants to come back, then closes the article. The essay leaves Feed and appears under **Later → Read later**; its progress and position are preserved.
3. Later she opens **Later**. She sees **Read later** with the saved essay and **In progress** with another piece she started earlier and never explicitly saved. Neither appears twice, and there are no counts.
4. She opens the saved essay; Reader resumes where she stopped with a quiet progress bar. She reads to the end. It is marked **Read** but stays under Read later until she removes it.
5. She removes it from Later; it returns to Feed on the next explicit refresh only if eligible; otherwise it remains in Source view and its tag. No notification ever arrives.

**Emotional arc:** curiosity → permission to pause → easy return → quiet completion without obligation.

**Design implication:** The three reading states and explicit Later queue remove both failure modes: opening a long article by mistake no longer marks it read or removes it from Feed, and forgetting a half-read piece no longer loses it. Progress is state that serves the reader, not a score.

---
