# J4 — Jonas adds a blog from his phone (Epoch 1 — deferred)

> **Deferred to Epoch 1 (OQ-09 resolved).** The entire Add feed flow moved to Epoch 1; Epoch 0 has no Add feed entry points. Design retained for Epoch 1.


**Primary use case:** [UC-13](../use-case.md)

**Persona:** Jonas · **Duration:** ~45 seconds · **Device:** phone

1. Jonas is reading a blog post in his browser. He copies the site URL and switches to Calmfeed.
2. He opens Feed controls → Your sources and taps **Add a feed**. The Add feed screen opens with the URL field focused.
3. He pastes the address and taps **Continue**. A brief "Looking for a feed…" state appears.
4. The site advertises two feeds (posts and comments). The app shows a chooser: "Posts" with the site URL and a short description, and "Comments". The first is clearly right.
5. He selects Posts. Preview shows the feed's title, site, description, and two recent post titles as confirmation. He can rename it, or keep it. No category picker is shown.
6. He taps **Add feed**. A short loading state, then a success screen: "Feed added" with **Done** and **Add another**.
7. He taps Done and returns to Feed. The new source's posts appear after he refreshes; nothing jumps mid-scroll.

**Emotional arc:** low effort → confidence that the right feed was found → feel in control.

---
