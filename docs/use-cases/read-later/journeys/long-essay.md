# J11 — A long essay across two sessions

**Primary use case:** [UC-22](../use-case.md)

**Step mocks:** [M-86–M-90 storyboard](long-essay-mocks.html)

**Persona:** Maya · **Duration:** two short sessions · **Device:** phone, installed app

1. Opens long essay from Feed; reads first screen and scrolls; the first user-driven scroll moves **In progress**, thin progress line on card/Reader; no "unfinished"/percentage.
2. Taps bookmark; closes article; essay leaves Feed, appears Later → Read later; progress/position preserved.
3. Later opens **Later**: **Read later** with saved essay + **In progress** with another started-but-not-saved piece; neither duplicated; no counts.
4. Opens saved essay; Reader resumes spot with quiet bar; reads to end; marked **Read** but stays under Read later until removed.
5. Removes from Later; returns Feed next explicit refresh only if eligible, else Source view; no notification.

**Emotional arc:** curiosity → permission to pause → easy return → quiet completion without obligation.

**Design implication:** Three reading states + explicit Later queue remove both failure modes: accidental open doesn't mark read/remove Feed; half-read piece isn't lost. Progress serves reader, not a score.
