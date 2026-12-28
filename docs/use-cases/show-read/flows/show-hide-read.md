# F-04 — Show/hide read

```mermaid
flowchart TD
    A[Top bar Show read toggle] --> B{Current state}
    B -- off/hide read --> C[Turn on]
    C --> D[Read cards appear in place, dimmed,<br/>with Read indicator]
    B -- on/show read --> E[Turn off]
    E --> F[Read cards hidden immediately; unread and<br/>in-progress stay; anchor scroll to nearest card]
    D --> G[Preference remembered for this page]
    F --> G
```

1. Top-bar Show read toggle (mirrored in Feed controls) applies immediately without reload.
2. Off hides finished/read, keeps unread/in-progress (progress line stays); on shows read dimmed + Read marker in chronological order; scroll anchors nearest remaining card.
3. State remembered per page/synced where available; reading state never changed; dismissed never shown outside Dismissed.
4. Empty result shows calm empty state with Show read action; First X eligibility evaluated after Show read; no counts.
