# F-12 — Add feed: advanced path (long-term full parity)

> **Deferred to Epoch 1 (OQ-09 resolved).** Advanced Add feed / feed settings moved to Epoch 1; design retained for Epoch 1.


Reached from S-12 "More options" → S-13. The user may jump into any section; unchanged options remain at defaults. The same form pattern is reused for editing an existing feed.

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

1. **Feed details**
   - Feed name (prefilled, editable)
   - Website address and feed address (show; editable in advanced)
   - Category (choose or create inline)
   - Visibility: show in main Feed / category only / hidden (plain-language labels)
   - Importance / priority if applicable (plain-language: "Treat as important")
2. **Access & fetching**
   - HTTP username + password (with show/hide toggle; helper: "Some private feeds require a sign-in")
   - Test access action ("Check access")
   - Timeout; SSL certificate verification (with warning if disabled)
   - User agent; cookies; custom headers or request data where supported
   - Feed type / format when auto-detection is ambiguous: standard feed, HTML page scraping, plain text, etc.
3. **Refresh & archiving**
   - Mute/active for automatic refreshing
   - Refresh interval override
   - Archive/purge policy: use default (from category/global) or custom retention; clear explanation of what is deleted
4. **Content & cleanup**
   - Retrieve full article content when feed only provides a summary (on/off)
   - Article content CSS selector (with helper + "Preview extraction" action using a current/recent article)
   - Elements to remove selector (optional)
   - How retrieved content combines with feed content (replace / before / after)
   - Conditions for retrieval (which articles to fetch fully)
   - Fetch-specific cookies/user agent if different
5. **Rules**
   - Feed-derived direct filtering (CUR-12): extract concrete filter options from the feed's items (authors, feed categories/tags, recurring title phrases, link domains, etc.) and present plain-language rules — not raw FreshRSS query syntax — with a preview of matching items
   - Simple filters for incoming articles: condition builder + action (visibility from Feed; auto-mark read only if explicit and previewed; never silent auto-dismiss — Dismissed stays an explicit reader state; tag actions deferred under OQ-44)
   - Rules apply on explicit refresh only, are visible, editable, and reversible; optional apply-to-existing requires confirmation
   - Note: fuller faceted rule builder is part of Epoch 1 content-controls work (CUR-12).

**Validation & behavior rules**
- Errors appear next to the field and in a compact summary near Add feed for long forms; focus moves to first error.
- "Add feed" never partially subscribes on invalid input. If network fails mid-add, show retry with all values preserved.
- "Reset to defaults" resets changed fields in that section only, with undo or confirmation for large sections.
- Collapsed sections show a one-line summary when values differ from defaults (e.g., "Credentials added", "Content customised") so power users see what is set without opening every section.
- **Editing a feed:** same layout pre-populated; Save changes → success toast; destructive unsubscribe lives elsewhere with explicit confirmation.

---
