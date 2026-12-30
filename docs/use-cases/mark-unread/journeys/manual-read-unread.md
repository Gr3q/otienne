# J13 — Maya corrects and restarts an in-progress read

**Primary use case:** [UC-06](../use-case.md)

**Step mocks:** [M-118–M-122 storyboard](manual-read-unread-mocks.html)

**Persona:** Maya · **Duration:** 2 minutes · **Device:** phone

1. In the Reader for an in-progress article, opens **More**: both **Mark as read** (finish) and **Mark as unread** (clear saved progress, reset unread) are available alongside Contents, Dismiss, and Open original; unread offers Mark as read only and read offers Mark as unread only.
2. Chooses **Mark as read**: the card becomes read (dimmed, Read marker, progress line removed) and stays in place until an explicit refresh; Read later, star, and dismissal states are unchanged. The read article now offers Mark as unread only.
3. Opens **More** again and chooses **Mark as unread**: the card returns to full-contrast unread; saved progress and position are cleared; no progress line remains.
4. On explicit refresh with Show read off, the unread card appears in Feed/Source; no counts. The unread article offers Mark as read only in its menu.
5. Reopens the article and makes the first user-driven scroll (including keyboard or assistive scrolling): it starts **In progress** again from the top with a new quiet position; the previous saved place is not restored. In progress offers both Mark as read and Mark as unread.

**Emotional arc:** control (fix my own state) → clean restart → calm, no residue.

**Design implication:** Reading actions follow the current state in both card overflow and Reader More — unread offers Mark as read only; in progress offers both Mark as read (finish) and Mark as unread (clear saved progress, reset unread); read offers Mark as unread only. Manual actions always override automatic state; keyboard and assistive scrolling count as user-driven.
