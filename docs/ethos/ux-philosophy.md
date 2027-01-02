# UX philosophy

Decisions grounded in [product and UX research](research.md); contradictions with proposals are raised and discussed.

## Principles

### Privacy by design
No tracking, profiling, ads, engagement optimisation, or behavioural profiling. Feeds/reading state/progress stay with the chosen backend; reader-app preferences stay local per user on device in Version 0 (cross-device preference sync is a deferred target). Core promise upheld through behaviour, without privacy marketing copy. External article sharing is later convenience; social feeds/comments/shared discovery are non-goals.

### No unread counts
No numeric unread counts/badges anywhere (navigation, titles, browser/app icons, widgets, messages, labels). Read state shown quietly via contrast + Read marker; only count-like value allowed is utility (e.g. character count). Deliberate value choice, not empirical claim: RSS surveys value counts; badge research mixed; no direct unread-count harm study. See [product and UX research](research.md#counts-notifications-refresh-and-attention).

### Menu, not homework
Feed is a browsable newest-first list of recent non-dismissed cards; predictable, no score/ranking, no pressure to clear; list end is a natural stop.

### No automation over feed or attention
The app never refreshes, notifies, ranks, hides, removes, reorders, marks, or alters content/attention on its own. Every change comes from explicit reader action or deterministic consequence (opening article marks state; dismiss removes; Undo times out). Invisible infrastructure — sync, offline replay, OS theme, scroll loading — never makes autonomous content decisions.

### Dismiss is a real, durable state
Independent of reading/read later/star; never changes them. Dismissed excluded from every active list, only Dismissed shows it; never resurfaces after refresh or publisher update.

### Read later is an explicit later queue
Explicit save state, not unread proxy or favourite. Deferring removes Feed only (stays Source/Favourites where eligible), puts item in Later with Read later + In progress sections. Reading state/progress/star/dismiss unchanged.

### Reading has a calm middle state
Three states: unread, in progress, read. Opening doesn't mark read/remove from Feed; in-progress stays in place until finished. Reaching end — or content fitting without scrolling — marks read; manual Mark read/unread always available; Mark unread clears progress. Position remembered/resumed with quiet indicator on started items only. No percentages/timers/streaks/reminders/recommendations/engagement pressure. Word count/read time quiet metadata only, never countdowns/pressure/goals/stats; visual progress indicator can be hidden while In progress/resume stay. Reading settings live in Account with live preview; respect system scaling/contrast/reduced motion. Outline/footnotes support long-form reading without counts/pressure.

### Tags are deferred
No tags/auto-tagging/tag UI/editing Version 0; Post-Version 0 research-first; do not reintroduce piecemeal.

### State is durable, per-user and honest about sync
Reading state/progress, read later, starred, dismissed, and reader-app preferences are durable and scoped to the signed-in user; reader state is consistent across sessions and devices where the backend supports it, while reader-app preferences (controls, gesture hint, Post-Version 0 onboarding/add-feed context) stay local per user on device in Version 0; cross-device preference sync is a deferred target requiring a separate approved design. Immediate feedback, survive refreshes, undoable mistakes, Dismissed restore. See [Backend](../foundations/technical/design/backend.md).

### Calm interaction
No surprising movement. Opening/returning keeps place. Read card stays in place until next explicit refresh even when read hidden. Removals undoable. Destructive-looking confirmations reserved for account actions.

### No notifications or interruptions
No push/local/OS/badge/email/in-app alerts, no notification settings; nothing pulls reader back. Deliberate product stance, not claimed wellbeing cure (trials mixed).

### Your feed stays as you left it
Open/resume restores same cards/order/filters/scroll/states. No automatic refresh on open/resume/reconnect/background; no freshness cue. New articles only on explicit refresh. Other-device state changes reconcile quietly, never fetch/insert content.

### Accessible and fast
Every swipe has visible button + keyboard equivalent. Targets ≥44px. Motion respects reduce motion. Screen-reader/keyboard usable; responsive on mid-range phone.

### You choose what appears
- **Show read** per page: off hides finished/read, keeps unread/in-progress.
- **First X per feed** caps newest eligible per source in Feed (default All; presets/per-source overrides).
- **Include in Feed** excludes a source from Feed without unsubscribing.
- **Source view** opens every eligible article from one source, including beyond limits.
- **Dismiss**, **Read later**, **Star** per-article choices.
Controls transparent/reversible, never delete/mark by themselves. See [Content controls](../experience/content-controls.md).

### First-run onboarding is deferred to Post-Version 0
Version 0 opens directly to Feed; no sources shows "No sources yet" (Refresh/Feed controls). One quiet dismissible gesture hint on first populated list, recallable Help; no content-limit question/tutorial; First X lives in Feed controls. Post-Version 0 Add feed + calm visual skippable Welcome → first feed → Start reading; "Skip for now"; returning readers with feeds skip; no mandatory carousel/deck/theme question/settings wall. See [Onboarding](../experience/onboarding.md).
