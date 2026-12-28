# F-12 — Add feed: advanced path (long-term full parity)

```mermaid
flowchart TD
    A[S-12 Preview] --> B[Expand More options -> S-13]
    B --> C[Sections: Details / Access & fetching /<br/>Refresh & archiving / Content & cleanup / Rules]
    C --> D{Edit any section}
    D --> E[Inline validation & helper text]
    E --> F{Test/Preview available?}
    F -- Test access / Preview content --> G[Show result inline:<br/>success sample or error]
    F -- no test --> H[Continue editing]
    G --> H
    H --> I[Reset section/defaults optional]
    I --> J[Add feed]
    J --> K{Valid?}
    K -- no --> L[Field messages + summary near Add; keep all values]
    K -- yes --> M[Loading -> Success S-14<br/>or error preserved for retry]
```

### Sections and fields (vision for full parity; implementation not yet discussed)

1. **Feed details:** Feed name (prefilled/editable); website/feed address (show/editable advanced); category (advanced; OQ-20); visibility: main Feed / category only / hidden plain language; importance/priority "Treat as important".
2. **Access & fetching:** HTTP username/password (show/hide; helper "Some private feeds require a sign-in"); Test access inline result; timeout; SSL verify on default + warning if off; user agent/cookies/custom headers/request data collapsible helper/placeholders; feed type auto-detect or standard/page/plain text.
3. **Refresh & archiving:** mute/active (manual refresh still possible); refresh interval default/custom; archive/purge policy default/custom retention with plain explanation.
4. **Content & cleanup:** retrieve full article when truncated (on/off); CSS selector for article body (monospace/helper/Preview sample); elements to remove selector; combine replace/before/after; retention?; retrieval conditions only matching articles helper/search hint; per-feed fetch cookies/UA separate.
5. **Rules:** incoming rule basics condition (keyword/title/author/condition builder) → action (mark read/star; more later; tag actions deferred OQ-44); Preview matches; Apply to existing with explicit confirmation; note fuller faceted/feed-derived filtering separate Post-Version 0 surface (CUR-12).

**Validation & behavior rules:**
- Inline errors beside field + compact summary near Add; focus first error; add never partial-subscribes on invalid; network failure preserves values/retry.
- Reset to defaults per section only with undo/confirmation for large sections; collapsed sections show one-line custom summary ("Credentials added"/"Content customised").
- Editing feed: same layout prefilled; Save changes → success toast; destructive unsubscribe separate explicit confirmation.
- Test access/Preview inline; values survive errors/session expiry; conditional fields show only relevant; accessible accordions/helper/error links/keyboard/sticky footer.
