# Onboarding

> **Priority:** Onboarding is part of the product's first impression and is treated as a first-class design surface. It must feel calm, visual, effortless, and respectful. The reader should reach value quickly and never be forced through a tutorial or personalization gauntlet.

Technology and implementation are out of scope here; this describes the experience and the features we need. Onboarding choices are part of the reader's account-level state: per user, durable, and synced across devices when the backend provides server-side user preferences; otherwise they are stored locally per user on the device (see [Backend seam](../foundations/technical/seams/backend.md)).

---

## Principles for our onboarding

Grounded in the research summary in [Research and references](../research.md):

1. **Value first.** The fastest path to value is signing in, adding a feed, and seeing it in the Feed. Everything else is optional and secondary.
2. **Minimal and skippable.** No mandatory multi-screen carousel, no feature promotion deck, no forced tour. Every onboarding surface has an obvious low-friction exit ("Maybe later" / Back / Close).
3. **Do not ask what is not needed yet.** SSO already gives identity. Do not ask for visual themes, notification preferences, or feed lists before the reader has seen the app. One optional content choice (how much to show per source) is offered only after the first feed works — with a clear reason and a "Everything" default.
4. **Teach only what is unique.** Swipe to dismiss and swipe to star are the only unfamiliar interactions; they get a quiet, visual one-time hint after the first feed, not a tutorial deck. Everything is also available via visible buttons/menus.
5. **Contextual help over upfront instruction.** The gesture reminder can be dismissed, recalled later from the empty states/help, and never interrupts the act of reading.
6. **Respect returning readers.** Anyone who already has source feeds (e.g., an existing FreshRSS user) goes straight to the Feed. Onboarding is only for first-run/empty accounts or explicit help, never a gate.
7. **Calm presentation.** Generous whitespace, one idea per screen, calm typography and illustration, no confetti/no pressure, no dark patterns (e.g., no hidden skip), accessible focus order and screen-reader text, reduced-motion friendly.

---

## When onboarding runs

| Situation | Onboarding behavior |
| --- | --- |
| **First authenticated session, no source feeds, onboarding not completed/skipped** | Show Welcome (S-17) after SSO. |
| **First authenticated session, source feeds already exist** | Skip onboarding entirely; open Feed directly. Optionally the empty/hint element never blocks. |
| **Account previously skipped or completed onboarding** | Never show onboarding again automatically. If still no feeds, Feed shows its normal empty state with Add a feed / Feed controls. |
| **First session offline (no feeds)** | Do not block on network. Show a brief offline state with "Try again" and "Maybe later"; Maybe later opens the empty Feed with the offline banner. |
| **Session expires during onboarding** | Preserve current step and form input; show S-02 session expired; resume after SSO (F-13). |
| **Reader chooses "Maybe later"** | Onboarding marked skipped for this account; land on Feed empty state with persistent Add first feed CTA. No nagging modals on return. |
| **Reader opens Add feed later** | Normal add-feed flow; no onboarding-specific screens unless it is their first feed and onboarding was never completed? (Keep simple: onboarding ends once skipped; first-feed success can still show the gesture hint? See OQ-22.) |

**Persistent onboarding state (behavior):** per account: `not_started`, `completed`, `skipped`; plus which first feed was added (for the success step) and any optional limit choice. If the account has sources, treat onboarding as completed. No counts involved.

---

## The onboarding flow (happy path)

```mermaid
flowchart TD
    A[SSO success S-01] --> B{Has source feeds?}
    B -- yes --> C[Feed S-03]
    B -- no --> D{Onboarding already skipped/completed?}
    D -- yes --> E[Empty Feed S-03]
    D -- no --> F[S-17 Welcome]
    F -->|Add your first feed| G[Add feed S-10 → S-11/S-12]
    F -->|Import feeds if available| H[OPML import flow]
    F -->|Maybe later| E
    G -->|Feed added first time| I[S-18 First feed success + optional limit + gesture hint]
    H -->|Imported and has feeds| C
    I -->|Start reading| C
    I -->|Add another| G
    I -->|Close / Maybe later| C
    E -->|Add a feed| G
```

### Step 1 — Welcome (S-17)

**Purpose:** A calm, beautiful first screen that sets the tone and gives a clear next action. Not a feature carousel.

- Visual: generous whitespace, calm illustration/mark, app name (or "Welcome").
- Headline: **"A quieter way to read"**
- Supporting line (one or two short sentences): **"Your feeds, without the scoreboard. No unread counts — just what's new, a swipe to clear the noise, and a place for what you love."**
- A small three-point visual strip (icons + short labels, no counts):
  - **No unread counts**
  - **Swipe left to dismiss**
  - **Swipe right to star**
- Actions (one primary, one optional secondary, one gentle exit):
  1. Primary: **Add your first feed**
  2. Secondary (only if OPML import is supported/available): **Import feeds**
  3. Text link: **Maybe later**
- No form fields; no theme picker; no notification prompt; no signup.
- Accessibility: heading announced as page heading; primary button first in focus order; supporting strip has accessible text; skip/exit reachable by keyboard/screen reader.

### Step 2 — Add the first feed (S-10 → S-11/S-12)

Reuses the normal Add feed flow (F-11) in an onboarding frame:

- Back from Add feed returns to Welcome with no lost state if none entered; if URL entered, Back asks to discard? Keep simple: Back returns to Welcome if URL empty, otherwise confirm discard.
- If a feed is added successfully → continue to S-18 (first-feed success).
- If discovery fails, no feed found, or duplicate → normal inline error states; the reader can edit, retry, or use **Maybe later** (which skips onboarding and lands on empty Feed). Do not trap the reader in a loop.
- If the reader cancels Add feed before adding → return to Welcome (no onboarding step lost).

### Step 3 — First feed success (S-18)

**Purpose:** Celebrate lightly, show the only unfamiliar gestures, and offer one optional content choice. Not a forced tutorial.

Layout (single calm page; scrolls on small screens):

1. **Confirmation**
   - Calm monochrome check mark.
   - Heading: **"Your first feed is in."**
   - Detail: feed title (e.g., **"Field Notes"**), line **"New articles will appear in your Feed when you refresh."**
   - If articles are already available, optionally show one sentence **"It's already got something for you."** (no counts). If none yet, keep the calm "Articles will appear…" line.
2. **One-time gesture hint** (visual, 3 rows, dismissible/not blocking)
   - Swipe left icon + **"Dismiss what you don't want to see"**
   - Swipe right icon + **"Star what you love"**
   - Tap icon + **"Tap a card to read"**
   - Small note: **"You can always use the buttons on each card instead."** (reinforces gesture parity/accessibility).
   - This block can be skipped with a "Got it" / close? It is informational on this page, not an overlay; it disappears from future first-feed screens once onboarding completes. Can be re-found later via Help/empty states (contextual recall).
3. **Optional content choice — "How much from each feed?"**
   - Helper (explains why and what): **"Choose how much of each feed appears in your Feed. Older articles stay unread and are always available from the source."**
   - Options (single choice, tactile cards/radios):
     - **Everything** — "Show all new articles from every feed" *(default selected)*
     - **First 5 per feed** — "A calmer mix; only the newest few from each source"
     - **First 10 per feed** — "A middle ground"
   - Note: **"You can change this anytime in Feed controls."**
   - Default selection is **Everything** so nothing is hidden without explicit choice. Selecting one sets the global per-feed limit (CUR-02).
4. **Actions**
   - Primary: **Start reading** → Feed.
   - Secondary: **Add another feed** → Add feed flow, returning to S-18 with the new feed confirmed (or a simple confirmation; details in flows).
   - Optional text link: **Invite?** No — not in scope.

**States of S-18:**
- Feed title available → shown as above.
- Feed title missing/slow → use URL/domain as fallback; never block.
- Articles already ready → subtle line; if offline, still show confirmation and gesture hint, then Feed with cached/empty state.
- Reduced motion → no celebratory animation; static check mark.
- Screen reader → concise dialog/page description, no auto-playing tutorial.

### Step 4 — Land in Feed

- If the first feed has articles: Feed shows cards, no unread counts, empty onboarding complete.
- There is no automatic refresh in onboarding or after it; new articles appear only when the reader refreshes.
- If no articles yet: Feed shows a "Waiting for new articles" empty state:
  - Heading: **"Your feed is ready"**
  - Copy: **"Nothing has arrived yet. New articles will show up here after you refresh."**
  - Actions: **Refresh** (primary), **View Feed controls** (text). No count.
  - The top bar and bottom nav are fully functional; no tutorial overlays remain.

---

## OPML import (optional onboarding path, long-term)

If OPML import is in scope for the first release (OQ-23), offer **Import feeds** on Welcome (S-17) and in the Feed empty state.

Design intent (keep it simple; no implementation detail here):
1. Reader taps **Import feeds**.
2. File picker opens (`.opml` / `.xml` file). Cancel returns to Welcome.
3. Upload/processing state: **"Importing your feeds…"** with cancel if safe/allowed.
4. On success: success/confirmation screen listing or summarizing imported feeds (avoid unread/total counts if possible; a simple confirmation **"Your feeds were imported"** plus option **Start reading**; if partial errors, list the problem sources in plain language with a retry/continue option).
5. Land in Feed with imported sources. If the import yields no valid feeds, explain and offer Try another file / Add a feed manually.
6. Session expiry/error preserves the selected file state (AUTH-04/ADD-09 behavior analogous); duplicate feeds are skipped without breaking the import, explained clearly.
7. If OPML import is not offered in a release, the Import feeds option is simply omitted. (See OQ-23 for whether it belongs in the first release.)

---

## Returning-user and edge-state experience

| Scenario | Experience |
| --- | --- |
| Existing reader signs in for first time with feeds already present | No Welcome or tutorial. Feed opens with cards. One-time dismissible contextual hint "Swipe left to dismiss, right to star — buttons are on every card" may appear once as a quiet inline banner at the top of Feed (no modal), or via Help; see OQ-22. |
| Reader skips onboarding with no feeds | Empty Feed: **"Nothing here yet"** / **"Add your first feed to start building a calm reading list."** Actions: **Add a feed**, **Feed controls**? (Feed controls with no feeds can explain limits). No repeat Welcome. |
| Reader adds first feed later after skipping | Add feed works normally; on success, if onboarding was skipped, no full S-18; a quiet success confirmation is enough. Gesture hint is available via Help/inline banner if never seen (OQ-22). |
| No sources included in Feed (all excluded via Feed controls) | Feed empty state: **"No sources are included in Feed"** / **"Turn a source back on in Feed controls to see its articles here."** Action: **Open Feed controls**. No unread counts. |
| First feed has no articles | See "Waiting for new articles" empty state above. |
| Adding first feed fails repeatedly | Errors stay inline in Add feed (F-11); **Maybe later** always available. No dead end. |
| Reader goes offline during onboarding | If Welcome/S-18 already loaded, content remains viewable; Add feed network errors show normal retry; Maybe later remains available; empty Feed shows offline banner. |
| Session expires on Welcome/S-18/Add feed | Preserve step/input; use S-02; return to same step after sign-in. |
| Reader installs PWA after onboarding | Install hint appears in Account menu/help, not as an onboarding blocker. |
| Re-authenticating or signing in on a second device | Onboarding decisions and Feed controls are account-level and persist per user; they follow the reader across devices when server-side user preferences are available, otherwise remain local to each device. Onboarding is not repeated on an account that already completed/skipped it. |

---

## Presentation guidelines (visual + motion + tone)

- **Layout & theme:** single column, generous margins (24–28 px on mobile), one clear heading, at most one primary action per screen; works in both light and dark modes and follows the reader's theme setting. Avoid dense cards; no progress bars with numerical steps; optional subtle step dots only where a multi-step flow genuinely exists (currently none needed beyond Add feed's natural flow).
- **Illustration/iconography:** calm, simple monochrome brand mark/line icons; no stock photos, no confetti, no emoji-heavy celebration. Illustration supports meaning (e.g., book/leaf mark).
- **Typography:** readable content face for headings, clear sans for interface text; readable contrast; no all-caps shouting.
- **Motion:** gentle fade/slide transitions; respect reduced motion; no auto-playing loops; no motion-only meaning. Full visual and motion requirements: [Visual design system](../foundations/visual/design-system.md).
- **Tone:** warm, plain, confident, never salesy or guilt-inducing. Avoid "Get started in 3 easy steps!", "Don't miss out!", "Finish setting up!" nagging.
- **Buttons:** one primary filled button (monochrome; Attention accent only if adopted for flow nudges — OQ-35); secondary is outlined or text; exit links are visible, not hidden behind tiny icons. Touch targets ≥44 px.
- **Progress:** no blocking progress indicators; where a step takes time (looking up a feed, importing), use inline activity and allow cancel/back where safe.
- **Accessibility:** focus moves to heading on screen change; buttons have clear labels; gesture hint rows read as text; illustrations decorative are aria-hidden; dynamic errors announced.

### Onboarding microcopy

| Context | Copy |
| --- | --- |
| Welcome heading | "A quieter way to read" |
| Welcome support | "Your feeds, without the scoreboard. No unread counts — just what's new, a swipe to clear the noise, and a place for what you love." |
| Welcome principles strip | "No unread counts" · "Swipe left to dismiss" · "Swipe right to star" |
| Primary action | "Add your first feed" |
| Secondary action (when available) | "Import feeds" |
| Exit link | "Maybe later" |
| First feed confirmation heading | "Your first feed is in." |
| First feed confirmation detail | "Field Notes — New articles will appear in your Feed when you refresh." |
| Gesture hint rows | "Swipe left to dismiss what you don't want to see" / "Swipe right to star what you love" / "Tap a card to read" |
| Gesture hint note | "You can always use the buttons on each card instead." |
| Content choice heading | "How much from each feed?" |
| Content choice helper | "Choose how much of each feed appears in your Feed. Older articles stay unread and are always available from the source." |
| Content choice options | "Everything — Show all new articles from every feed" / "First 5 per feed — A calmer mix; only the newest few from each source" / "First 10 per feed — A middle ground" |
| Content choice footnote | "You can change this anytime in Feed controls." |
| Primary on success | "Start reading" |
| Secondary on success | "Add another feed" |
| Feed waiting for articles heading | "Your feed is ready" |
| Feed waiting copy | "Nothing has arrived yet. New articles will show up here after you refresh." |
| Import success | "Your feeds were imported" |
| Import empty/error | "We couldn't find any feeds in that file." |

---

## Onboarding success measures

We will evaluate the onboarding design against:

- **Time to first value:** SSO → first feed added → first card visible, ideally under a couple of minutes for a typical blog.
- **Comprehension:** a new reader can explain "no unread counts", "dismiss", and "star" after onboarding (and knows how to do each).
- **Agency:** optional first-feed limit choice is understood, defaults to Everything, and can be changed later.
- **No interruption:** skipping is effortless; returning readers with feeds are never shown onboarding.
- **Accessibility:** all screens usable by keyboard, screen reader, and reduced motion from the first step.
- **Emotional outcome:** feels calm and inviting, not like a sales pitch or a settings interview.

---

## Open questions for onboarding

Tracked in [Decisions and open questions](../decisions.md):

- **OQ-21** — Should the optional "First X per feed" choice appear on first-feed success, or only in Feed controls? (Current proposal: include once, default Everything.)
- **OQ-22** — What single gesture reminder should existing readers with feeds see on first open, if any? (Current proposal: one quiet, dismissible inline hint on Feed or nothing; no modal.)
- **OQ-23** — Is OPML import part of the first release's onboarding, or a later capability?
- **OQ-24** — Exit wording: "Maybe later" vs "Skip for now" on Welcome.
