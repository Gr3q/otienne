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
1. **Entry:** sliders icon top bar Feed/Later/Favourites (Dismissed none; Source view has own sliders).
2. **Reading:** Show read mirrors top-bar toggle; off hides finished, keeps unread/in-progress with progress lines.
3. **Each feed:** Newest per feed current value; selection list All/First 1/3/5/10/Custom with plain descriptions; Custom whole 1–100 validation; applies Feed only; no counts.
4. **Your sources:** search when long; rows summary (`First 5 · Included`, `Not in Feed`, `Default (All)`, no counts); tap → Source controls/Source view; no Add a feed row Version 0; empty "No sources yet."
5. **Reset presentation settings:** confirmed; resets Include + limits/overrides only; no reading/progress/later/star/dismiss/onboarding/gesture-hint changes.
6. Changes immediate; closing applies Feed with optional "Feed limit updated"; first window on load/refresh, no backfill on dismiss/defer/finish; save failure reverts/message; focus/scroll/reduced motion preserved.
