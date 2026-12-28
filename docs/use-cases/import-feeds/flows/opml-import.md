# F-20 — OPML import (deferred to Post-Version 0 if implemented)

```mermaid
flowchart TD
    A[Welcome S-17 or Empty Feed] --> B[Tap Import feeds]
    B --> C[File picker for .opml/.xml]
    C -- cancel --> A
    C -- file chosen --> D[Processing: Importing your feeds…]
    D --> E{Result}
    E -- success --> F[Confirmation: Your feeds were imported<br/>Start reading]
    E -- some failed --> G[Partial result: list problem sources in plain language<br/>Continue · Retry]
    E -- none found/invalid --> H[We couldn't find any feeds in that file.<br/>Try another file · Add a feed manually]
    E -- network/session error --> I[Explain; Retry; input preserved<br/>Session expired → S-02 then resume]
    F --> J[Feed S-03]
    G -- Continue --> J
    G -- Retry --> D
    H -- Try another file --> C
    H -- Add a feed manually --> K[S-10 Add feed]
```

1. Welcome S-17 or empty Feed → **Import feeds** (Post-Version 0 deferred if implemented).
2. File picker `.opml`/`.xml`; Cancel returns previous screen.
3. "Importing your feeds…" activity; cancel if safe.
4. Success: confirmation listing/summarizing imported feeds (avoid counts; "Your feeds were imported" + **Start reading**); partial errors plain language list + Continue/Retry, valid remain.
5. Land Feed with imported sources; first populated list shows one quiet gesture hint if not shown; no duplicate feeds/explained.
6. No valid feeds → explain + Try another file/Add a feed manually. Session expiry/error preserves selected file/retry; no counts in messages.
