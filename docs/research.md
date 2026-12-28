# Research and references

All design choices — UX, visual design, and technical architecture — must be grounded in real research or verified evidence. This document records sources and implications, separates observed product/design patterns from our proposals, and keeps decisions traceable. Nothing here dictates implementation technology; it informs the app experience and the direction of the codebase. If research contradicts a proposal or its assumptions, raise it and discuss it — a contradiction may point to a better approach.

---

## Calm feed-reader principles

**Sources:**
- Dynomight, *Why people don't use RSS readers* — https://dynomight.net/feed-readers/
- Lobsters discussion, *Feed readers have design issues* — https://lobste.rs/s/0tev1o/feed_readers_have_design_issues

**Observed ideas:**

- **No unread counts ("1st law"):** unread counts create phantom obligation and dread; replace numbers with calm state (last publication time, subtle visited styling). Comments cite NetNewsWire's removal of counts in favour of dots, and "what was published today" views.
- **No flat firehose ("2nd law"):** without curation, the most prolific source dominates attention. The article proposes a hybrid view showing each subscribed blog with its last N posts, sorted by last publication, plus a calm feed-centric menu.
- **Curate without homework ("3rd law"):** easy, optional curation; choices should not feel like obligations. Subscription levels can make it emotionally easier to keep a noisy source without letting it dominate (show everything, show latest N, trivially triage, quiet/secondary, bookmark-only).
- **Multiple views with different tradeoffs ("5th/6th laws"):** calm reader is not one magic design; offer tradeoffs and let the reader choose.
- **Transparent, lightweight rules:** rules/filters should be easy to create, visible, previewable, editable; suggestions from behaviour (e.g., repeated dislike of "Open Thread" posts) are better than mandatory rule authoring.
- **Podcast analogy:** podcast apps dropped unread counts and use triage, queues, per-show rules, and multiple views; blogs are skimmable text and should be at least as pleasant.
- **Details matter:** search, remembered reading position, working footnotes, share-to-subscribe, speed, tables/equations, typography. Our scope defers some of these but preserves the quality bar.

**How we apply it:**

- No unread counts anywhere (FEED-01); subtle read styling and Read marker only.
- Feed is newest-first and calm, with **First X per feed** and **Include in Feed** as explicit user controls for mix (CUR-01–CUR-06) and future subscription levels mapped in [Content controls](experience/content-controls.md).
- Dismiss is a first-class, durable state separate from read; read later = leave unread.
- Automatic tags provide instant organisation without filing work; tags open cross-feed Tag views.
- Onboarding is minimal, visual, skippable, and shows the novel gestures once; no coercion.
- Source view + Dismissed page make hidden/removed content transparently recoverable.

---

## Onboarding research

**Sources:**
- Alita Kendrick, *Mobile-App Onboarding: An Analysis of Components and Techniques*, Nielsen Norman Group (2020) — https://www.nngroup.com/articles/mobile-app-onboarding/
- Page Laubheimer, *Onboarding Tutorials vs. Contextual Help*, Nielsen Norman Group (2023) — https://www.nngroup.com/articles/onboarding-tutorials/

**Observed guidance:**

- **Skip onboarding whenever possible.** Onboarding adds interaction cost and memory strain; many tutorial flows do not improve task performance and are skipped or forgotten.
- **Use onboarding only when:** user information is needed to start, the experience is highly tailored to preferences, or a feature/interaction is genuinely novel or unfamiliar.
- **Avoid feature-promotion decks at first launch.** They feel like marketing and get skipped.
- **Content customization can fit onboarding if brief, explained, and skippable.** Visual customization (themes, colours) does not belong in onboarding — people don't know their preference before using the app.
- **Prefer contextual "pull" help** over upfront "push" tutorials: show help at the moment it is useful, make it dismissible and recallable later, keep it brief, and skip obvious standard UI.
- **Interactive walkthroughs** are only justified for novel workflows; they should be short, low-stakes, and skippable.
- **Make the first action produce visible value quickly.**

**How we apply it (see [Onboarding](experience/onboarding.md)):**

- Returning readers with existing feeds skip onboarding entirely and go straight to Feed.
- First-run onboarding is one Welcome screen + normal Add feed flow + a calm First feed success page. No carousel, no forced tour, no theme questions.
- The only content question is optional and explained: *"How much from each feed?"* with **Everything** as default; it can be skipped and changed later in Feed controls (OQ-21).
- Gestures (dismiss/star) are the only novel interactions, so they get a brief visual one-time hint after the first feed — not a tutorial deck — and every gesture has visible button/menu alternatives. Existing readers get at most a quiet dismissible inline hint (OQ-22).
- OPML import (if in scope; OQ-23) is offered as an alternate path on Welcome and the empty Feed, not forced in anyone's way.
- Visual design follows the app's calm style with clear primary actions, ample whitespace, accessible focus order, and reduced-motion support.

---

## Product landscape patterns

These observations are about user-facing features and patterns, not technology choices.

### FreshRSS (current backend context)

- Labels/tags for articles, filter actions (auto mark read / favourite / label), user queries (saved searches), categories, feed visibility/priority, OPML import/export, extensive per-feed settings, and a "Phantom Obligation" option to hide unread badges (added 1.30).
- **Implication:** readers who choose FreshRSS expect power and control. Our app must make the common path calm and beautiful while keeping advanced feed options reachable through progressive disclosure (Add feed → More options), and must support user-defined tags/labels and automated tagging gracefully.

### Capy Reader

- Offers selectable **Unread Badges**: exact count, simple dot, or hide; per-feed badge visibility in simple mode. Supports labels and label editing.
- **Implication:** count-free display is a proven user desire; our default goes further — no unread counts anywhere — while keeping read state visible per card.

### FeedFlow

- Cross-platform simple timeline; Settings → Appearance offers **hiding unread counts**; swipe actions for mark read/unread, bookmark, open in browser; read-later via bookmarks; blocked words; minimal chronological feed.
- **Implication:** hiding counts and swipe gestures are understood patterns; gestures need visible alternatives and onboarding; our Favourites/dismiss/read-later model must be clearly distinguished from a generic bookmark pile.

### Readwise Reader

- Separates **Feed** from **Library** with triage locations (Inbox, Later, Archive, Shortlist). New items are triaged to later/archive.
- **Implication:** triage is valuable, but a counted inbox and separate read-later queue add obligation and maintenance. Calmfeed instead uses: Dismiss (archive-like, never shown in active lists), Favourites (starred shelf), and unread-as-read-later, without inbox counts. The Dismissed page gives recoverability without an Archive queue.

### Miniflux

- Minimalist, opinionated, mobile PWA reader. Supports OPML import, categories and bookmarks, rule-based filtering to block/keep articles by title, URL, content, author, tags, or date — globally or per feed; full-text extraction; keyboard shortcuts; optional touch gestures.
- **Implication:** power users value content control rules and concise reading UI. Our roadmap includes faceted per-feed rules with preview/transparency (Tier 2 in [Content controls](experience/content-controls.md)); first release keeps manual controls simple.

### Feedly

- Mute filters / keyword filtering to remove unwanted topics; popular for reducing noise.
- **Implication:** demand for reducing noise exists, but automatic filtering can be opaque. Our design insists rules be visible, previewable, editable, and opt-in; nothing is auto-dismissed without the reader's explicit setup.

### Feed reader extensions and community patterns (observed product behaviors)

- **In-context filtering** from an article (author/title/keyword/tag) into per-feed rules is a recurring desire; in existing tools "hide" typically means *mark as read*, not a separate hidden state.
- **Automatic tagging** of incoming articles (rules, LLM or embedding-based) is an emerging expectation; tags are often per-feed or tag-only, with limited cross-feed management.
- **Calm UI tweaks/compact themes/tag sidebars** are popular but mostly incremental; none reimagines the core reading and triage interaction.
- **Implication:** our distinct Dismiss state (independent of read) and cross-feed Tag views address gaps. Auto-tagging is part of the core experience from the start, not a hidden add-on. Full tag management/rule builder can follow.

---

## Typography, readability, and theme research

**Sources:**
- Jakob Nielsen, *Serif vs. Sans-Serif Fonts for HD Screens*, Nielsen Norman Group (2012) — https://www.nngroup.com/articles/serif-vs-sans-serif-fonts-hd-screens/
- Edward Scott, *Readability: The Optimal Line Length*, Baymard Institute (2022) — https://baymard.com/research-articles/line-length-readability
- W3C WAI, *Understanding SC 1.4.8: Visual Presentation*, WCAG 2.2 — https://www.w3.org/WAI/WCAG22/Understanding/visual-presentation.html
- W3C WAI, *Understanding SC 1.4.3: Contrast (Minimum)*, WCAG 2.2 — https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
- W3C WAI, *Understanding SC 2.3.3: Animation from Interactions*, WCAG 2.2 — https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html

**Observed guidance:**
- **Serif vs sans-serif legibility is inconclusive.** Nielsen (2012) notes legibility research does not establish a clear reading-speed advantage either way; with high-density screens, the choice can be made on brand/mood, while avoiding too many font families and overly decorative faces. That makes a clean sans for UI plus a distinct, readable content face a reasonable direction rather than a proven category rule.
- **Measure and spacing drive readability.** Baymard reports optimal body line length around 50–75 characters (never above 80) and notes that both too-wide and too-narrow lines hurt reading. WCAG 1.4.8 quantifies a maximum width of 80 characters (40 for CJK), non-justified text, generous line/paragraph spacing, and 200% text resize without horizontal scrolling.
- **Contrast has a floor.** WCAG AA requires 4.5:1 for normal text and 3:1 for large text/UI; muted read states must still remain legible in both themes.
- **Motion must not be required.** WCAG 2.3.3 requires a way to disable non-essential motion triggered by interaction; reduced motion should replace movement with instant/short fades while preserving direct manipulation.

**How we apply it (see [Visual design system](foundations/visual/design-system.md)):**
- Sans-serif for interface chrome; a distinct, highly readable text face for article titles and reading (serif direction in mocks; final face is OQ-36).
- Explicit line-length, leading, paragraph, left-alignment, and 200%-resize requirements (VIS-11) instead of assuming a typeface category guarantees readability.
- WCAG AA contrast and non-colour state cues in both light and dark themes (VIS-02, VIS-05, VIS-08).
- A motion grammar with short, calm, interruptible transitions and a reduced-motion mode that preserves task parity (VIS-16–VIS-20).

---

## Synthesis: what we adopt, adapt, and reject

| Pattern | Decision |
| --- | --- |
| No unread counts | **Adopt fully** — no counts anywhere, subtle per-card read state. |
| Flat river of all posts | **Adapt** — single newest-first Feed, with user-chosen First X per feed and source inclusion, plus Tag and Source views. |
| Last N per source / hybrid view | **Adapt** — First X per feed control, default off, per-source presets, Source view escape hatch. |
| Subscription levels / batching | **Later direction** — map into Tier 3 controls once first-release controls are validated. |
| Triage/archive | **Adapt** — Dismiss is a durable distinct state; Dismissed page recovers; read later remains unread; no counted inbox. |
| Starred/Favourites | **Adopt** — explicit library; independent of dismiss/read; visible on Favourites page. |
| Filter rules | **Adopt as transparent future tier** — faceted rule builder, preview, suggestions, opt-in. |
| Automatic tagging | **Adopt** — core feature; tags shown on cards/readers, cross-feed Tag views and Tag index; no manual filing required. |
| Onboarding tours / feature promos | **Reject** — minimal, skippable, value-first; contextual gesture hint; optional content choice. |
| Unread badges/dots with counts | **Reject counts**; read style per card only. |
| Visual customisation during onboarding | **Reject** — later in settings if needed. |
| Counted inbox / mandatory read-later queue | **Reject** — no unread counts; unread is read later. |

---

## Open research questions (for later validation)

1. Does the minimal onboarding (Welcome → first feed → optional limit choice) feel complete and premium, or do readers need a tiny "what to expect" line earlier? User testing needed.
2. What should the onboarding default for First X per feed be — Everything (current proposal) vs a calm default like First 5? (OQ-21/OQ-26.)
3. Is "First X per feed" intuitive, and how should capped items be surfaced without adding counts? Does Source view provide enough reassurance?
4. How often do readers want to hide a source from Feed without unsubscribing? Is Include in Feed in the first release enough?
5. Which gesture hint format works best for first-time and existing readers? (One-time inline card vs contextual hint on first swipe-able card vs help link.)
6. Are tag chips on cards useful at two max, or too many/too few? Do readers want manual tag correction?
7. Which rule-builder facets (authors, recurring titles, length, reading time, domains, tags) prove useful in practice, and how should suggestions be surfaced?
8. Which hues, if any, have credible evidence for feeling calm or directing attention without harshness, and do Calmfeed's Caution and Attention accents need colour at all? (OQ-35.)
9. Which reading typeface performs best for sustained legibility in light and dark at mobile sizes? (OQ-36.)

---

## Source links

- https://dynomight.net/feed-readers/
- https://lobste.rs/s/0tev1o/feed_readers_have_design_issues
- https://www.nngroup.com/articles/mobile-app-onboarding/
- https://www.nngroup.com/articles/onboarding-tutorials/
- https://www.nngroup.com/articles/serif-vs-sans-serif-fonts-hd-screens/
- https://baymard.com/research-articles/line-length-readability
- https://www.w3.org/WAI/WCAG22/Understanding/visual-presentation.html
- https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
- https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html
- https://www.freshrss.org/ (features and documentation: user queries, filtering, labels, feed settings, "Phantom Obligation" release notes)
- https://capyreader.com/ and https://jocmp.com/2026/02/08/simple-unread-badges/
- https://feedflow.dev/faq
- https://docs.readwise.io/reader/docs/faqs/adding-new-content and https://readwise.io/read
- https://miniflux.app/features.html and https://miniflux.app/opinionated.html
- https://feedly.com/blog/new-features/posts/feedly-ai-and-mute-filters
- Public FreshRSS extension catalog and community extension descriptions (observed as product behaviors: in-context filters, automatic tagging, tag sidebars, reading themes).
