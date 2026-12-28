# F-20 — OPML import (optional / later)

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

- **Scope:** Optional; included only if OQ-23 confirms it for first release. If not included, **Import feeds** is omitted from Welcome and empty Feed.
- **Presentation:** Same calm style as onboarding: one heading, plain explanation, file picker; no counts in confirmation/errors (avoid "N feeds imported"; use "Your feeds were imported" and a list/link if helpful).
- **Errors:** Invalid file/no feeds found/partial failures are explained in plain language; successful feeds stay imported; retry or manual add offered; no dead end.
- **Accessibility:** file picker button labelled; processing status announced politely; errors focusable and linked to Try again; reduced motion.
- **Onboarding interplay:** Importing feeds counts as having sources → skip first-feed success (S-18); land in Feed. If imported feeds are empty of articles, normal waiting state handles it.
