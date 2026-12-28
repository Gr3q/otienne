# Onboarding

> **Status: deferred to Post-Version 0 (OQ-09 resolved).** First-run onboarding (Welcome → first feed → First-feed success) and Add feed moved to **Post-Version 0**. Design kept below as Post-Version 0 proposal.
>
> **Version 0 behavior:** no Welcome/onboarding flow. Accounts open directly to Feed. No sources → Feed **"No sources yet"** empty state: *"Feeds available to your account will appear here after you refresh."* · **Refresh** · **Feed controls**. One-time dismissible gesture hint on first populated list and **Help** in Account remain Version 0.

> **Priority:** first-run/first-feed is a first-class calm, visual, effortless, respectful surface; reach value quickly; never force tutorial/personalisation gauntlet.

Technology/implementation out of scope. Onboarding state and gesture-hint state are account-level: per user, durable, synced when backend server prefs available, else local per user on device ([Backend seam](../foundations/technical/seams/backend.md)).

---

## Principles for our onboarding

Grounded in [Research](../research.md):

1. **Value first.** Fastest path: sign in → add feed → see Feed. Everything else optional.
2. **Minimal and skippable.** No mandatory carousel/feature deck/forced tour; obvious exit ("Skip for now"/Back/Close).
3. **Do not ask what is not needed yet.** SSO gives identity; no theme/notification/feed-list questions before app seen. Optional content choice (First X) only after first feed works, clear reason, "Everything" default — lives in Feed controls, not onboarding.
4. **Teach only what's unique, when cards visible.** Swipe Dismiss/Read later get one quiet dismissible hint on first populated card list, not tutorial deck; alternatives always visible.
5. **Contextual help over upfront instruction.** Hint appears when cards visible, dismissible, recallable in **Help**; never interrupts reading.
6. **Respect returning readers.** Existing sources skip to Feed; hint only first populated list if not shown; onboarding only first-run/empty accounts or explicit help, never a gate.
7. **Calm presentation.** Whitespace, one idea/screen, calm typography/illustration, no confetti/pressure/dark patterns (no hidden skip), accessible focus/screen-reader, reduced-motion friendly.

---

## When onboarding runs

| Situation | Behavior |
| --- | --- |
| First authenticated session, no sources, not completed/skipped | Show Welcome S-17 after SSO |
| First session, sources exist | Skip onboarding; open Feed directly |
| Previously skipped/completed | Never auto-repeat; empty Feed shows normal state (Add a feed Post-Version 0/Feed controls) |
| Offline no sources | Non-blocking brief offline state + Try again/Skip for now → empty Feed + offline banner |
| Session expiry during onboarding | Preserve step/input; S-02; resume after SSO (F-13) |
| "Skip for now" | Onboarding marked skipped; land empty Feed with persistent Add first feed CTA (Post-Version 0); no nagging |
| Add feed later | Normal add-feed flow; no onboarding screens; skipped onboarding success = normal confirmation; hint once first populated list |

**Persistent onboarding state:** per account `not_started`/`completed`/`skipped`; plus first feed added (success step) and gesture-hint shown/dismissed. Sources exist → treat completed. No counts.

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

Purpose: calm visual first screen setting tone, leading to first feed; not carousel.

- Visual: whitespace, calm illustration/mark, app name/Welcome.
- Headline **"A quieter way to read"**; support **"Your feeds, without the scoreboard. No unread counts — just what's new, a swipe to clear the noise, and a place for what you love."**
- Actions: primary **Add your first feed**; text **Skip for now**. No form/theme/notification/signup.
- Accessibility: heading page title; primary first focus; skip reachable keyboard/screen reader.

### Step 2 — Add the first feed (S-10 → S-11/S-12)

Reuses normal Add feed flow (F-11) in onboarding frame:
- Back from Add feed returns Welcome if URL empty/no state; typed URL asks discard; cancel returns Welcome; no onboarding step lost.
- Discovery fail/none/duplicate: normal inline errors/retry; **Skip for now** always available (skips to empty Feed); never trap.
- Success → S-18 instead of normal success.

### Step 3 — First feed success (S-18)

Purpose confirm first feed, offer next action; not tutorial/settings.
1. Check monochrome; heading **"Your first feed is in."**; detail feed title (fallback URL/domain); line **"New articles will appear in your Feed when you refresh."**; optional **"It's already got something for you."** if articles exist (no counts).
2. Primary **Start reading** → Feed; secondary **Add another feed** → Add feed → S-18 new feed.

No gesture hint/"How much from each feed?" on S-18; First X in Feed controls (S-19).
States: missing/slow title → fallback domain never block; articles ready → subtle line; offline → still confirmation then cached/empty Feed; reduced motion static check; screen reader concise/no auto tutorial.

### Step 4 — Land in Feed

- Articles exist → Feed cards, no counts; onboarding complete.
- First populated list shows one quiet dismissible inline hint:
  > **"Swipe left to dismiss, right to read later — or use the buttons and card menu."** · **Dismiss**
- Hint once per account, never modal, recallable in **Help** (Account; `?` desktop); dismiss state stored.
- No auto-refresh during/after onboarding; new articles only explicit refresh.
- No articles yet → **"Your feed is ready"** / "Nothing has arrived yet. New articles will show up here after you refresh." · **Refresh** · **View Feed controls**; top bar/nav functional; hint waits cards.

---

## OPML import (deferred to Post-Version 0 if implemented — OQ-23 resolved)

Deferred design, not Version 0; if ever in Post-Version 0, **Import feeds** on Welcome/empty Feed:
1. Reader taps Import feeds → file picker `.opml`/`.xml`; Cancel returns Welcome.
2. "Importing your feeds…" with cancel if safe.
3. Success: confirmation/summary **"Your feeds were imported"** + Start reading (avoid counts; partial errors plain language list + retry/continue).
4. Land Feed with imported sources; no valid feeds → explain + Try another file/Add manually.
5. Session expiry/error preserves selected file (AUTH-04/ADD-09 analogous); duplicates skipped/explained.
6. Version 0 omits Import feeds entirely.

---

## Returning-user and edge-state experience

| Scenario | Experience |
| --- | --- |
| Existing reader first sign-in with feeds | No Welcome/tutorial; Feed with cards; quiet hint on first populated list if not shown; recallable Help |
| Reader skips onboarding, no feeds | Empty Feed shows "No sources yet" / "Feeds available to your account will appear here after you refresh." (Version 0 copy; Add a feed/Feed controls if Post-Version 0). No repeat Welcome |
| Adds first feed later after skip | Normal add feed; if skipped no full S-18; quiet success; hint on first populated list if not shown |
| No sources included in Feed | Empty "No sources are included in Feed" / "Turn a source back on in Feed controls to see its articles here." · **Open Feed controls**; no counts |
| First feed has no articles | "Waiting for new articles" empty state above |
| Adding first feed fails repeatedly | Inline errors F-11; Skip always available; no dead end |
| Offline during onboarding | Welcome/S-18 viewable; Add feed errors normal retry; Skip works; offline banner |
| Session expires on Welcome/S-18/Add feed | Preserve step/input; S-02; return same step |
| Installs PWA after onboarding | Optional Account/Help install hint, not onboarding blocker |
| Sign-in second device | Onboarding decisions/controls account-level per user, follow where server prefs exist else local; no repeat if completed/skipped |

---

## Presentation guidelines (visual + motion + tone)

- **Layout/theme:** single column, generous margins (24–28px mobile), one heading, max one primary action; light/dark; reader theme. Avoid dense cards/numeric progress; optional subtle step dots only if multi-step (currently none beyond Add feed flow).
- **Illustration/icons:** calm monochrome mark/line icons; no stock/confetti/emoji-heavy celebration; supports meaning.
- **Typography:** readable content/heading face, clear sans UI; readable contrast; no shouting all-caps.
- **Motion:** gentle fade/slide, reduced motion respected; no autoplay loops/motion-only meaning. See [Visual design system](../foundations/visual/design-system.md).
- **Tone:** warm, plain, confident, never salesy/guilt; avoid "Get started in 3 easy steps!"/"Don't miss out!"/"Finish setting up!".
- **Buttons:** one primary filled (monochrome; Attention accent only if adopted for flow nudges—OQ-35); secondary outlined/text; exit visible; targets ≥44px.
- **Progress:** no blocking progress indicators; inline activity/cancel where safe.
- **Accessibility:** heading focus on screen change; clear button labels; hint readable/dismissible/no focus trap; decorative illustrations aria-hidden; dynamic errors announced.

### Onboarding microcopy

| Context | Copy |
| --- | --- |
| Welcome heading | "A quieter way to read" |
| Welcome support | "Your feeds, without the scoreboard. No unread counts — just what's new, a swipe to clear the noise, and a place for what you love." |
| Primary action | "Add your first feed" |
| Exit link | "Skip for now" |
| First-feed confirmation heading | "Your first feed is in." |
| First-feed confirmation detail | "Field Notes — New articles will appear in your Feed when you refresh." |
| First populated-list gesture hint | "Swipe left to dismiss, right to read later — or use the buttons and card menu." / action "Dismiss" |
| Help entry | "Help" (gestures, refresh, keyboard shortcuts) |
| Primary on success | "Start reading" |
| Secondary on success | "Add another feed" |
| Feed waiting heading/copy | "Your feed is ready" / "Nothing has arrived yet. New articles will show up here after you refresh." |
| Import success | "Your feeds were imported" |
| Import empty/error | "We couldn't find any feeds in that file." |

---

## Onboarding success measures

- **Time to first value:** SSO → first feed added → first card visible, ideally under a couple minutes typical blog.
- **Comprehension:** new reader can explain "no unread counts", "dismiss", "star" after onboarding/first-list hint; Help easy to find.
- **Agency:** First X discoverable in Feed controls when wanted, default All, not forced in onboarding.
- **No interruption:** skip effortless; returning readers with feeds never see onboarding; hint one quiet inline line not modal.
- **Accessibility:** all screens keyboard/screen-reader/reduced-motion usable from first step.
- **Emotional outcome:** calm/inviting, not sales pitch/settings interview.

---

## Open questions for onboarding

Tracked in [Decisions](../decisions.md):
- **OQ-23** resolved: OPML deferred Post-Version 0 if ever; no Version 0 Import feeds.
- **OQ-24** resolved: Welcome exit **"Skip for now"**.
- **OQ-40** resolved: Post-Version 0 optional editorial curated starter feed list (no counts/ads/tracking).
- Resolved: **OQ-21** (no First X question in onboarding; lives Feed controls), **OQ-22** (one dismissible hint first populated list, recallable Help).
