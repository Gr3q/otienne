# F-10 — Tags: tag chip, Tag view, Tags index

```mermaid
flowchart TD
    A[Card/Reader tag chip] --> B[Open Tag view S-07]
    C[Top bar tag icon] --> D[Open Tags sheet S-08]
    D --> E{Search or select tag}
    E -- select --> B
    D -- no match --> F[No tags match message]
    B --> G[Tag view: non-dismissed cards with tag,<br/>all feeds, same controls/Show read default off]
    G --> H[Card actions identical to Feed]
    G --> I[Back returns to previous screen]
    A -. tags arrive later .-> A2[Chips appear on card without moving it]
```

- Tag chips show up to two per card (no numeric overflow). Reader shows all tags.
- Tags index: alphabetical list, search field "Find a tag", no counts, dismissible sheet; keyboard focusable.
- Tag view title `#tagname`; empty state: "No articles with this tag right now." (if all dismissed or hidden by Show read, offer Show read).
- Dismissed articles never appear in Tag views; dismiss from Tag view removes card there and everywhere else.

---
