# F-22 — Reading settings & long-article navigation

```mermaid
flowchart TD
    A[Account menu → Reading settings S-24] --> B[Adjust preset or controls<br/>live preview updates]
    B --> C[Text size / line spacing / page width / typeface<br/>progress visibility / immersive mode]
    C --> D[Saved per reader; sync when available]
    D --> E[Open article in Reader S-06]
    E --> F[Metadata: source, date, read time, word count]
    E --> G{Article has multiple headings?}
    G -- yes --> H[More → Contents → outline sheet<br/>tap heading scrolls]
    G -- no --> I[No Contents entry]
    E --> J[Footnote link → note view/jump + return]
    E --> K{Immersive enabled?}
    K -- yes --> L[Tap non-link area toggles chrome<br/>no auto-hide on scroll]
    K -- no --> M[Chrome stays visible]
    H --> N[Back returns to article position]
    J --> N
```

1. Account → **Reading settings** S-24 with live preview; presets Compact/Open/Relaxed; text size, line spacing, page width, reading font serif/sans/accessibility (default serif direction; final tested later); Show reading progress; Immersive reading Tap page to show/hide (default)/Off; Reset reading settings.
2. Changes update preview immediately/save per user/sync; Reader respects; progress toggle hides visual lines only (In progress state/Later In progress/resume remain); no stats/counts.
3. Reader Contents: when multiple headings, sheet lists headings; select scrolls/marks current section; no counts; focus returns.
4. Footnotes/endnotes: links open readable note view/popover or jump with clear return/Back to article position.
5. Immersive: tap non-link body toggles Reader chrome; scrolling never auto-hides; links/controls work; Escape/keyboard focus reveals; screen-reader access kept; reduced motion instant; no trap/lost controls.
