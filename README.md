# Calmfeed (working title)

A calm, mobile-first PWA reader for FreshRSS.

> **Status: design phase.** This repository currently contains product and UX design only. We are deliberately not discussing implementation technology until the behavior, flows, and seams are agreed.

All stateful features described here (read, star, dismiss, restore, automatic tags, add feed, SSO) are expected to be supported by the backend so they stay consistent across devices and sessions. How that is built is intentionally out of scope for this step.

## The idea in one paragraph

Most feed readers feel like an ever-growing inbox. Calmfeed removes unread counts entirely and gives you a finite, quiet menu of articles. You read what interests you, star what you love, and dismiss what you don't. Dismissed articles disappear for good — they never resurface in your feed, favourites, or tag views — but remain recoverable from a dedicated Dismissed page. Articles are tagged automatically, and adding feeds should feel like a guided, friendly flow rather than a settings form.

## Core promises

- **No unread counts anywhere.** No numbers on tabs, feeds, tags, title bars, icons, or notifications.
- **Dismiss is a real state, separate from read.** Dismissing is a deliberate "not for me" action. It does not mark an article read, and dismissing never brings a card back later.
- **Dismissed means gone from every active list.** Only the Dismissed page shows dismissed cards. Restoring is explicit.
- **Read later is simply leaving something unread.** There is no read-later queue to maintain.
- **Tags arrive automatically.** Tags are shown calmly as metadata, can be tapped to see a tag-filtered list across feeds, and never require manual filing.
- **Feels instant and predictable.** One swipe or one click, clear feedback, undo where it matters, no surprise movement while reading.
- **Accessible by default.** Every gesture has a visible button and keyboard equivalent.

## Repository map

| Document | What it covers |
| --- | --- |
| [docs/01-product-brief.md](docs/01-product-brief.md) | Product vision, principles, vocabulary, scope, success measures |
| [docs/02-requirements.md](docs/02-requirements.md) | User stories, requirement IDs, acceptance criteria, traceability |
| [docs/03-personas-use-cases.md](docs/03-personas-use-cases.md) | Personas, actors, detailed use cases |
| [docs/04-user-journeys.md](docs/04-user-journeys.md) | End-to-end journeys and journey maps |
| [docs/05-user-flows.md](docs/05-user-flows.md) | Task flows and flow diagrams |
| [docs/06-ux-interaction-spec.md](docs/06-ux-interaction-spec.md) | Gestures, card states, feedback, offline/error behavior, accessibility |
| [docs/07-screen-specs.md](docs/07-screen-specs.md) | Information architecture and screen-by-screen specifications |
| [docs/08-open-questions.md](docs/08-open-questions.md) | Decisions to review before moving on |
| [mocks/index.html](mocks/index.html) | Visual UI mocks (open in a browser) |

## User-facing feature set in scope

**In the first release**

- Single sign-on sign-in and sign-out
- Main Feed with cards, no unread counts, show/hide read control
- Swipe left to dismiss; swipe right to star/favourite (future-customisable slots)
- Dismissed articles hidden from all active lists; Dismissed page with restore
- Favourites page
- Article reader
- Automatic tags displayed on cards and in the reader; tag views and tag index
- Add-feed flow: URL discovery → preview → category → add, with an advanced section defined for full FreshRSS feed options

**Designed now, delivered later**

- Complete FreshRSS add-feed/feed-settings parity in the advanced add-feed flow
- Customisable swipe action mapping
- Cross-feed/community auto-tagging improvements (the UI already treats tags as cross-feed)
- Richer tag management and manual corrections
- Feed management/editing

**Explicit non-goals**

- Unread counts or any "inbox zero" mechanic
- A separate read-later queue
- Algorithmic ranking or engagement-driven recommendations
- Social features, comments, or notifications

## How to review

1. Open `mocks/index.html` in a browser for the visual direction and screen set.
2. Read `docs/01-product-brief.md` and `docs/06-ux-interaction-spec.md` for the behavioral rules.
3. Walk through `docs/04-user-journeys.md` and `docs/05-user-flows.md` to check the experience over time.
4. Review `docs/08-open-questions.md` and leave decisions there.

All names, copy, and visual styling are proposals for review.
