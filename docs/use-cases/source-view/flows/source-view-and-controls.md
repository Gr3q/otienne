# F-19 — Source view & Source controls

```mermaid
flowchart TD
    A{Entry} --> B[Tap source name/favicon on a card]
    A --> C[Feed controls → Your sources → source]
    B --> D[S-21 Source view]
    C --> D
    D --> E[Show non-dismissed cards from source,<br/>newest first, no First X cap, Show read default off]
    E --> F[Same card actions: reading/progress/read later/star/dismiss/overflow/tags]
    D --> G[Sliders icon → S-20 Source controls]
    G --> H[Toggle Include in Feed]
    G --> I[Newest per feed: Use default / All / First 1/3/5/10 / Custom]
    G --> J[Open source view]
    G --> K[Close: changes apply; notes update in Source view/Feed]
    D --> L[Inline note if limit active or source excluded]
    L --> M[Change / Include action]
    M --> G
```

| Step | Reader sees / does | Behavior |
| --- | --- | --- |
| 1 | Taps source name/favicon on a card (not the rest of the card) | Opens **S-21 Source view** for that source; Back returns to origin. Long-press/menu on card can offer "Open source view" as an accessible alternative. |
| 2 | Source view content | Non-dismissed cards from that source, newest-first, same card layout/actions/Show read toggle; Show read defaults off (unread and in-progress stay); no First X cap. Reading, read-later, and dismissing here update other lists normally; deferred cards stay visible here; dismissing removes from all active lists. |
| 3 | If source has a Feed limit | Quiet inline note at top: *"Feed shows the newest 5 from this source. You're seeing everything here."* with **Change** action → Source controls. |
| 4 | If source is excluded from Feed | Quiet inline note: *"Not included in Feed"* with **Include** action → sets Include in Feed on (from Source controls). |
| 5 | Taps sliders icon | Opens **S-20 Source controls** bottom sheet/dialog: source name; Use/Include controls; Open source view. |
| 6 | Toggles **Include in Feed** off | Saved immediately; source removed from Feed when controls close (an explicit change); helper explains it stays available in Tag views, Favourites, Later, Source view. |
| 7 | Chooses **Newest per feed** | Options: `Use default (<global value>)`, `All`, `First 1`, `First 3`, `First 5`, `First 10`, `Custom…`; validation as F-18. Override applies to Feed only for this source; persisted. |
| 8 | Closes controls/back | Feeds/source view reflect changes; no counts; toast optional "Source settings updated". |
| 9 | Source view empty state | If no visible cards: "No articles from this source right now." with Show read action if hiding read and finished items exist; no counts. |

**Accessibility:** source name within card is a button with accessible label "Open source view: Field Notes"; nested action targets are at least 44px; sheets trap/return focus; notes are text, not colour-only; no counts.

---
