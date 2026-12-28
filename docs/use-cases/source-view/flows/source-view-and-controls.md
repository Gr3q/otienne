# F-19 — Source view & Source controls

```mermaid
flowchart TD
    A{Entry} --> B[Tap source name/favicon on a card]
    A --> C[Feed controls → Your sources → source]
    B --> D[S-21 Source view]
    C --> D
    D --> E[Show non-dismissed cards from source,<br/>newest first, no First X cap, Show read default off]
    E --> F[Same card actions: reading/progress/read later/star/dismiss/overflow/]
    D --> G[Sliders icon → S-20 Source controls]
    G --> H[Toggle Include in Feed]
    G --> I[Newest per feed: Use default / All / First 1/3/5/10 / Custom]
    G --> J[Open source view]
    G --> K[Close: changes apply; notes update in Source view/Feed]
    D --> L[Inline note if limit active or source excluded]
    L --> M[Change / Include action]
    M --> G
```

1. **Entry:** tap source name/favicon on card (not card rest) → S-21; or Feed controls → Your sources → source; Back returns origin/scroll. Card overflow may offer Source view; accessible label "Open source view: <source>".
2. **Source view:** non-dismissed source cards newest-first, no First X cap, Show read default off, same shell/actions; deferred stay; dismiss removes all active lists; restore per eligibility; reading/progress updates other lists normally.
3. **Notes:** active limit → "Feed shows the newest 5 from this source. You're seeing everything here." + Change → Source controls; excluded → "Not included in Feed" + Include (turns Include on); mapping Change/Include accessible; no reduced motion issue.
4. **Source controls (S-20):** source name; Include in Feed switch default on + helper; Newest per feed `Use default (<value>)`/All/First 1/3/5/10/Custom + validation/helper; Open source view; Post-Version 0 Mute/Unsubscribe.
5. Changes saved immediately; close/back reflect Feed/Source view; optional "Source settings updated"; empty Source view "No articles from this source right now." + Show read if relevant; focus trap/return, radio semantics, no counts.
