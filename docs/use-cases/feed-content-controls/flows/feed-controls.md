# F-18 — Feed controls & First X per feed

```mermaid
flowchart TD
    A[Sliders icon in list top bar] --> B[S-19 Feed controls sheet]
    B --> C{Section / action}
    C -- Reading toggle --> D[Show read toggled;<br/>synchronized with top-bar toggle]
    C -- Newest per feed row --> E[Single-choice list:<br/>All / First 1 / First 3 / First 5 / First 10 / Custom…]
    E --> F{Selected}
    F -- preset --> G[Apply global default;<br/>sheet reflects new value]
    F -- Custom --> H[Numeric input; validate positive whole number]
    H -- invalid --> I[Inline error: Enter a whole number from 1 to 100, or choose All.<br/>Value not saved]
    H -- valid --> G
    C -- Your sources row --> J[Open Source view F-19 or Source controls S-20]
    C -- Reset presentation settings --> K[Confirmation dialog]
    K -- Cancel --> B
    K -- Reset --> L[Include in Feed on; limits/overrides back to All/default;<br/>reading/progress/read later/star/dismiss/ unchanged]
    G --> M[Close sheet: Feed updates calmly;<br/>toast Feed limit updated; no counts]
```

### Step details

| Step | Reader sees / does | Behavior |
| --- | --- | --- |
| 1 | Taps sliders icon in top bar of Feed, Later, or Favourites | Opens **S-19 Feed controls** bottom sheet (desktop: dialog). Focus moves into sheet; title "Feed controls". |
| 2 | **Reading** section | **Show read** row mirrors the top-bar Show read toggle; toggling either updates both. Helper: "Off hides finished articles. Unread and in-progress articles stay visible." |
| 3 | **Each feed** section | **Newest per feed** row shows current global value (e.g., "All" or "First 5") + chevron. Tapping opens single-choice list with descriptions. Helper explains limits and that older articles stay unread and available from the source. |
| 4 | Chooses **First 5** | List closes; row shows "First 5"; setting applies globally at next list update. No count shown. |
| 5 | Chooses **Custom…** | Numeric input appears/opens (inputmode numeric) with label "Articles per source", validation: whole number 1–100. Empty/zero/decimal/out-of-range shows inline error; saved only when valid. "Update" applies. |
| 6 | **Your sources** | Search field "Find a source" (when many) and list rows showing source name + summary (e.g., "First 5 · Included" or "Not in Feed"). No counts. Tapping a row opens Source controls (S-20) / Source view (F-19). Empty if no sources: "No sources yet." No Add a feed row in Epoch 0 (Add feed is Epoch 1). |
| 7 | **Reset presentation settings** | Confirmation: "Reset Feed controls? Sources will be included again, and per-source and newest-per-feed limits return to All. Dismissed articles, read later, stars, reading state, and progress won't change." Cancel/Reset. |
| 8 | Closes sheet | Changes apply to Feed; brief toast "Feed limit updated" when a limit changed; focus returns to sliders icon; scroll anchored; no counts. If saving fails, setting reverts with explanation. |

**Behavior notes:** changes are per-reader and persist across sessions; they sync across devices when server-side user preferences are available (otherwise local per user on the device — see [Backend seam](../../../foundations/technical/seams/backend.md)). Dismissing, deferring, or finishing cards does not backfill capped cards during the session — recalculation happens on initial Feed load and explicit refresh, not on app open/resume (CUR-05). Opening/in progress does not remove a card from Feed. Feed-only limit does not change Later, Favourites, Dismissed, , or Source views. Empty Feed state when no sources included: *"No sources are included in Feed"* + **Open Feed controls**.

---
