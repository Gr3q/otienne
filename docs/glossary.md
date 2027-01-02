# Glossary

## Vocabulary

| Term | Definition |
| --- | --- |
| **Source feed** | A subscribed RSS/Atom/etc. feed. |
| **Feed** | Main newest-first card list screen (capitalised as screen). |
| **Card** | One article as displayed in a list. |
| **Article** | Content behind a card, opened in Reader. |
| **Saved account** | A per-user account entry kept on device with backend/service metadata (and server metadata when applicable); its stored access follows [Auth](foundations/technical/design/auth.md#protected-storage-and-stored-access). |
| **FreshRSS extension service** | Service representation `freshrss-extension`, displayed `FreshRSS (extension)`, backed by the `freshrss` backend kind and the installed generic FreshRSS ClientAuth bridge extension; provides native FreshRSS Form/HTTP/direct OIDC/no-auth sign-in in Version 0 through OAuth-style client registration. The service requires both the ClientAuth extension and the CalmColumn FreshRSS extension (full CalmColumn HTTP backend: reader data and server-side state; server-side preference sync is a separate deferred target); the CalmColumn extension is currently an installable metadata stub whose reader API is not implemented yet, and missing extensions produce early errors naming the extension to install and enable. Version 0 preferences remain local per user on device (Account shows the device note) while the all-server Connect copy is the target; cross-device preference sync requires separate approved design. |
| **Stored access** | Provider-held credentials/session material for a saved account that can restore its session locally without network; enables offline launch/switch to cached content with the offline indicator. |
| **Switch account** | Change the active saved account without deleting credentials or local data; see [Auth](foundations/technical/design/auth.md#switch-account) for stored-access restore, offline validation, and sign-in fallback. |
| **Remove account** | Destructive action deleting one saved account's credentials, local data, and connection; other accounts stay. See [Auth](foundations/technical/design/auth.md#remove-account). |
| **Favourites** | Starred, non-dismissed articles. |
| **Later** | Card list with **Read later** (explicitly deferred) and **In progress** (started, unfinished, not deferred) sections. |
| **Read later / Deferred** | Explicit save state independent of reading/star/dismiss; removes from Feed only; stays Source/Favourites where eligible; appears Later. |
| **Dismissed** | Dismissed articles only; excluded from every other list. |
| **Source view** | One source's card list; all eligible items regardless of Feed limits (subject to Show read and Dismissed exclusion). |
| **Read state** | **Unread** (reading not started), **In progress** (started by a user-driven scroll, not finished), **Read** (finished). The first user-driven scroll (any actual movement) starts in-progress; end or content fitting marks read; Mark unread clears progress. |
| **Reading progress** | Remembered position for resume + quiet started-item indicator only; no percentages/timers/streaks/recommendations. |
| **Starred** | Marked favourite; independent of reading state/progress/read later/dismiss. |
| **Show read** | Per-list toggle; off hides read/finished, keeps unread/in-progress; on shows read dimmed. Defaults Feed/Source off; Later/Favourites/Dismissed on. Never shows dismissed outside Dismissed. |
| **First X per feed** | Feed-only cap on newest eligible articles per source; older items stay unread/accessible Source view. |
| **Include in Feed** | Per-source toggle removing source from Feed only; doesn't unsubscribe/mute. |
| **Privacy by design** | No tracking/ads/engagement optimisation/behavioural profiling; feeds/state/progress stay with chosen backend. |
| **Feed controls** | Sheet for Show read, First X, Include, source overrides; no Add a feed row Version 0. |
| **Tags** | Deferred; removed Version 0. |
| **Onboarding** | Post-Version 0 deferred Welcome → first feed → confirmation/Start reading; gesture hint appears on first populated list and is recallable in Help. |
