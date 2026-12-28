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

| Step | Reader sees / does | Behavior |
| --- | --- | --- |
| 1 | Account menu → **Reading settings** | Opens S-24 with a live preview paragraph; focus moves to heading; no separate Aa button in Reader. |
| 2 | Chooses **Compact / Open / Relaxed** or adjusts text size, line spacing, page width, reading font | Preview updates immediately; fine controls stay editable; persisted per reader; sync where preferences sync. |
| 3 | Toggles **Show reading progress** off | Hide visual progress lines on cards and Reader; In progress state, Later → In progress, and resume position remain; hidden only visually. |
| 4 | Chooses **Immersive reading** | Options: Tap page to show/hide controls (default) or Off. In Reader, tapping a non-link area toggles top bar/chrome; scrolling never auto-hides; Escape/keyboard focus/screen reader can reveal controls. |
| 5 | Opens a long article | Reader meta shows estimated read time and word count when content is available; omitted for missing/link-only content. No countdown/time-left estimate. |
| 6 | More → **Contents** | Appears only when multiple headings exist; sheet lists headings; selecting scrolls and marks current section; no counts; focus returns. |
| 7 | Taps a footnote/endnote | Opens readable note view or jumps to note with a clear return-to-position control; Back restores position. |
| 8 | `Esc` / Back / close | Returns to previous screen or article position; no settings or reading state are lost. |

**Notes:** Reading settings never alter article content, feed layout, reading state, or progress. Immersive mode is tap-only, never automatic scroll hiding. Word count and read time are metadata, not goals or countdowns. Link-only feeds are recorded in OQ-43 for future handling.

---
