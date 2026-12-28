# Onboarding

> **Status: deferred to Epoch 1 (OQ-09 resolved).** First-run onboarding (Welcome → first feed → First-feed success) and the Add feed flow moved to **Epoch 1**. The detailed design below is retained as the Epoch 1 proposal.
>
> **Epoch 0 behavior:** no Welcome screen and no onboarding flow. Accounts open directly to Feed. An account with no sources sees Feed's **"No sources yet"** empty state — *"Feeds available to your account will appear here after you refresh."* with **Refresh** (primary) and **Feed controls** (text). The one-time dismissible gesture hint on the first populated list and **Help** in Account remain in Epoch 0.

> **Priority:** Onboarding is part of the product's first impression and is treated as a first-class design surface. It must feel calm, visual, effortless, and respectful. The reader should reach value quickly and never be forced through a tutorial or personalization gauntlet.

Technology and implementation are out of scope here; this describes the experience and the features we need. Onboarding state and the one-time gesture-hint state are part of the reader's account-level state: per user, durable, and synced across devices when the backend provides server-side user preferences; otherwise they are stored locally per user on the device (see [Backend seam](../foundations/technical/seams/backend.md)).

---

## Principles for our onboarding

Grounded in the research summary in [Research and references](../research.md):

1. **Value first.** The fastest path to value is signing in, adding a feed, and seeing it in the Feed. Everything else is optional and secondary.
2. **Minimal and skippable.** No mandatory multi-screen carousel, no feature promotion deck, no forced tour. Every onboarding surface has an obvious low-friction exit ("Skip for now" / Back / Close).
3. **Do not ask what is not needed yet.** SSO already gives identity. Do not ask for visual themes, notification preferences, or feed lists before the reader has seen the app. One optional content choice (how much to show per source) is offered only after the first feed works — with a clear reason and a "Everything" default.
4. **Teach only what is unique, when cards are visible.** Swipe to dismiss and swipe to star are the only unfamiliar interactions; they get one quiet, dismissible hint on the first populated card list, not a tutorial deck. Everything is also available via visible buttons/menus.
5. **Contextual help over upfront instruction.** The gesture hint appears when cards are visible, can be dismissed, and can be re-found in **Help**; it never interrupts the act of reading.
6. **Respect returning readers.** Anyone who already has source feeds (e.g., an existing FreshRSS user) goes straight to the Feed. The one-time hint appears only on their first populated list if it has not been shown. Onboarding is only for first-run/empty accounts or explicit help, never a gate.
7. **Calm presentation.** Generous whitespace, one idea per screen, calm typography and illustration, no confetti/no pressure, no dark patterns (e.g., no hidden skip), accessible focus order and screen-reader text, reduced-motion friendly.

---

## When onboarding runs

| Situation | Onboarding behavior |
| --- | --- |
| **First authenticated session, no source feeds, onboarding not completed/skipped** | Show Welcome (S-17) after SSO. |
| **First authenticated session, source feeds already exist** | Skip onboarding entirely; open Feed directly. Optionally the empty/hint element never blocks. |
| **Account previously skipped or completed onboarding** | Never show onboarding again automatically. If still no feeds, Feed shows its normal empty state with Add a feed / Feed controls. |
| **First session offline (no feeds)** | Do not block on network. Show a brief offline state with "Try again" and "Skip for now"; Skip for now opens the empty Feed with the offline banner. |
| **Session expires during onboarding** | Preserve current step and form input; show S-02 session expired; resume after SSO (F-13). |
| **Reader chooses "Skip for now"** | Onboarding marked skipped for this account; land on Feed empty state with persistent Add first feed CTA. No nagging modals on return. |
| **Reader opens Add feed later** | Normal add-feed flow; no onboarding-specific screens. If onboarding was skipped, success uses the normal confirmation; the one-time gesture hint appears on the first populated list if it has not been shown. |

**Persistent onboarding state (behavior):** per account: onboarding `not_started`, `completed`, `skipped`; plus which first feed was added (for the success step) and whether the one-time gesture hint has been shown/dismissed. If the account has sources, treat onboarding as completed. No counts involved.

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
    F -->|Skip for now| E
    G -->|Feed added first time| I[S-18 First feed success]
    I -->|Start reading| C
    I -->|Add another| G
    I -->|Close / Skip for now| C
    E -->|Add a feed| G
```

### Step 1 — Welcome (S-17)

**Purpose:** A calm, beautiful first screen that sets the tone and gives a clear next action. Not a feature carousel.

- Visual: generous whitespace, calm illustration/mark, app name (or "Welcome").
- Headline: **"A quieter way to read"**
- Supporting line (one or two short sentences): **"Your feeds, without the scoreboard. No unread counts — just what's new, a swipe to clear the noise, and a place for what you love."**
- Actions (one primary, one optional secondary, one gentle exit):
  1. Primary: **Add your first feed**
  3. Text link: **Skip for now**
- No form fields; no theme picker; no notification prompt; no signup.
- Accessibility: heading announced as page heading; primary button first in focus order; skip/exit reachable by keyboard/screen reader.

### Step 2 — Add the first feed (S-10 → S-11/S-12)

Reuses the normal Add feed flow (F-11) in an onboarding frame:

- Back from Add feed returns to Welcome with no lost state if none entered; if URL entered, Back asks to discard? Keep simple: Back returns to Welcome if URL empty, otherwise confirm discard.
- If a feed is added successfully → continue to S-18 (first-feed success).
- If discovery fails, no feed found, or duplicate → normal inline error states; the reader can edit, retry, or use **Skip for now** (which skips onboarding and lands on empty Feed). Do not trap the reader in a loop.
- If the reader cancels Add feed before adding → return to Welcome (no onboarding step lost).

### Step 3 — First feed success (S-18)

**Purpose:** Confirm the first feed and offer the next action. Not a tutorial, and not a settings screen.

Layout (centred single column; scrolls on small screens):

1. **Confirmation**
   - Calm monochrome check mark.
   - Heading: **"Your first feed is in."**
   - Detail: feed title (e.g., **"Field Notes"**), line **"New articles will appear in your Feed when you refresh."**
   - If articles are already available, optionally show one sentence **"It's already got something for you."** (no counts). If none yet, keep the calm "New articles will appear…" line.
2. **Actions**
   - Primary: **Start reading** → Feed.
   - Secondary: **Add another feed** → Add feed flow, returning to S-18 with the new feed confirmed.

There is no gesture hint and no "How much from each feed?" question on S-18. First X per feed lives in Feed controls (S-19).

**States of S-18:**
- Feed title available → shown as above.
- Feed title missing/slow → use URL/domain as fallback; never block.
- Articles already ready → subtle line; if offline, still show confirmation, then Feed with cached/empty state.
- Reduced motion → no celebratory animation; static check mark.
- Screen reader → concise page description, no auto-playing tutorial.

### Step 4 — Land in Feed

- If the first feed has articles: Feed shows cards, no unread counts; onboarding is complete.
- On the first populated list where cards are visible, show one quiet, dismissible inline hint at the top:
  > **"Swipe left to dismiss, right to read later — or use the buttons and card menu."** · **Dismiss**
- The hint is shown once per account, never as a modal, and can be re-found in **Help** (Account menu; `?` on desktop). Dismissing it stores that state; it does not reappear.
- There is no automatic refresh in onboarding or after it; new articles appear only when the reader explicitly refreshes.
- If no articles yet: Feed shows a "Waiting for new articles" empty state:
  - Heading: **"Your feed is ready"**
  - Copy: **"Nothing has arrived yet. New articles will show up here after you refresh."**
  - Actions: **Refresh** (primary), **View Feed controls** (text). No count.
  - The top bar and bottom nav are fully functional; the gesture hint waits until cards first appear.

---

## OPML import (deferred to Epoch 1 if implemented — OQ-23 resolved)

The following is deferred design, not part of Epoch 0. If OPML import is ever implemented in Epoch 1, offer **Import feeds** on Welcome (S-17) and in the Feed empty state.

Design intent (keep it simple; no implementation detail here):
1. Reader taps **Import feeds**.
2. File picker opens (`.opml` / `.xml` file). Cancel returns to Welcome.
3. Upload/processing state: **"Importing your feeds…"** with cancel if safe/allowed.
4. On success: success/confirmation screen listing or summarizing imported feeds (avoid unread/total counts if possible; a simple confirmation **"Your feeds were imported"** plus option **Start reading**; if partial errors, list the problem sources in plain language with a retry/continue option).
5. Land in Feed with imported sources. If the import yields no valid feeds, explain and offer Try another file / Add a feed manually.
6. Session expiry/error preserves the selected file state (AUTH-04/ADD-09 behavior analogous); duplicate feeds are skipped without breaking the import, explained clearly.
7. Epoch 0 omits the Import feeds option entirely.

---

## Returning-user and edge-state experience

| Scenario | Experience |
| --- | --- |
| Existing reader signs in for first time with feeds already present | No Welcome or tutorial. Feed opens with cards. If the gesture hint has not been shown, one quiet, dismissible inline hint appears at the top of the first populated list (no modal); it can be re-found in Help. |
| Reader skips onboarding with no feeds | Empty Feed: **"Nothing here yet"** / **"Add your first feed to start building a calm reading list."** Actions: **Add a feed**, **Feed controls**? (Feed controls with no feeds can explain limits). No repeat Welcome. |
| Reader adds first feed later after skipping | Add feed works normally; on success, if onboarding was skipped, no full S-18; a quiet success confirmation is enough. The one-time gesture hint appears on the first populated list if it has not been shown. |
| No sources included in Feed (all excluded via Feed controls) | Feed empty state: **"No sources are included in Feed"** / **"Turn a source back on in Feed controls to see its articles here."** Action: **Open Feed controls**. No unread counts. |
| First feed has no articles | See "Waiting for new articles" empty state above. |
| Adding first feed fails repeatedly | Errors stay inline in Add feed (F-11); **Skip for now** always available. No dead end. |
| Reader goes offline during onboarding | If Welcome/S-18 already loaded, content remains viewable; Add feed network errors show normal retry; Skip for now remains available; empty Feed shows offline banner. |
| Session expires on Welcome/S-18/Add feed | Preserve step/input; use S-02; return to same step after sign-in. |
| Reader installs PWA after onboarding | Install hint appears in the Account menu/Help, not as an onboarding blocker. |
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
- **Accessibility:** focus moves to heading on screen change; buttons have clear labels; the first-list gesture hint reads as text, is dismissible, and does not trap focus; decorative illustrations are aria-hidden; dynamic errors announced.

### Onboarding microcopy

| Context | Copy |
| --- | --- |
| Welcome heading | "A quieter way to read" |
| Welcome support | "Your feeds, without the scoreboard. No unread counts — just what's new, a swipe to clear the noise, and a place for what you love." |
| Primary action | "Add your first feed" |
| Exit link | "Skip for now" |
| First feed confirmation heading | "Your first feed is in." |
| First feed confirmation detail | "Field Notes — New articles will appear in your Feed when you refresh." |
| First populated-list gesture hint | "Swipe left to dismiss, right to read later — or use the buttons and card menu." / action "Dismiss" |
| Help entry | "Help" (gestures, refresh, keyboard shortcuts) |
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
- **Comprehension:** a new reader can explain "no unread counts", "dismiss", and "star" after onboarding and the first-list hint (and knows how to do each); Help remains easy to find.
- **Agency:** First X per feed is discoverable in Feed controls when wanted, defaults to All, and is not forced during onboarding.
- **No interruption:** skipping is effortless; returning readers with feeds are never shown onboarding; the gesture hint is one quiet inline line, not a modal.
- **Accessibility:** all screens usable by keyboard, screen reader, and reduced motion from the first step.
- **Emotional outcome:** feels calm and inviting, not like a sales pitch or a settings interview.

---

## Open questions for onboarding

Tracked in [Decisions and open questions](../decisions.md):

- **OQ-23** — Resolved: OPML import deferred to Epoch 1 if ever implemented; Epoch 0 has no Import feeds action.
- **OQ-24** — Resolved: Welcome exit wording is **"Skip for now"**.
- **OQ-40** — Resolved: Epoch 1 optional editorial curated starter feed list (no counts/ads/tracking).

Resolved: **OQ-21** (no First X question in onboarding; lives in Feed controls) and **OQ-22** (one dismissible hint on the first populated list, re-findable in Help).
