# F-05 — Read article & return

```mermaid
flowchart TD
    A[Tap a card] --> B[Open Reader S-06]
    B --> C{Content fits without scrolling?}
    C -- yes --> D[Mark read]
    C -- no --> E[Stay unread at top]
    E --> F{User-driven scroll?}
    F -- yes --> G[Move to In progress; save position<br/>show quiet progress indicator]
    F -- no --> H[Back at top: stays unread, no bar]
    G --> I{Reach end?}
    I -- yes --> D
    I -- no --> J[Back: in-progress card keeps progress line]
    D --> K[Back: read card stays dimmed in place]
    J --> L[Next explicit refresh: card stays if Show read off]
    K --> M[Next explicit refresh: hidden if Show read off]
    H --> N[Stays in Feed as unread]
```

1. Tap card/focused Enter → Reader (skeleton if uncached; cached immediate); calm transition.
2. Reading state: unread stays unread at top; first user-driven scroll (any actual movement) → in progress + progress line; in-progress resumes saved position; end/fits marks read; manual reading actions by state (unread Mark as read only; in progress Mark as read and Mark as unread; read Mark as unread only); no counts/percentages/timers/stats.
3. Reading settings apply (typeface/size/spacing/width/progress visibility/immersive); Contents opens headings sheet/jumps; footnotes open note/jump with return; Open original opens outside app.
4. Back restores previous list/scroll/toggle/position; read card stays in place until explicit refresh; in-progress line stays; opening from Later/Favourites/Dismissed/Source returns there.
5. Bookmark/star toggle states independent; dismiss closes to list + Undo without reopening; offline cached/unavailable/error states per interaction spec.
