# F-11 — Add feed: quick path (Epoch 1 — deferred)

> **Deferred to Epoch 1 (OQ-09 resolved).** The entire Add feed flow moved to Epoch 1; Epoch 0 has no Add feed entry points. Design retained for Epoch 1.


```mermaid
flowchart TD
    A[Epoch 1: Feed controls → Your sources → Add a feed / empty-state CTA] --> B[S-10 Enter website or feed address]
    B --> C{URL valid?}
    C -- no --> D[Inline validation message; stay on S-10]
    C -- yes --> E[Loading: Looking for a feed…]
    E --> F{Result}
    F -- one feed --> G[S-12 Preview & details]
    F -- multiple feeds --> H[S-11 Choose a feed]
    H --> G
    F -- none --> I[No feed found guidance<br/>Edit address · Try another]
    F -- already subscribed --> J[Already following this feed<br/>Done / Open Feed]
    F -- network/blocked --> K[Couldn't reach this site<br/>Try again · Edit address]
    G --> L{User actions}
    L -- More options --> M[Advanced path F-12]
    L -- Add feed --> N[Loading: Adding…]
    N --> O{Result}
    O -- success --> P[S-14 Feed added<br/>Done · Add another]
    O -- failure --> Q[Inline error; keep form values<br/>Try again]
    O -- duplicate --> J
    P -- Add another --> B
    P -- Done --> R[Feed page]
```

### Step details

**S-10 Enter address**
- Title: "Add a feed". Field: "Website or feed address" placeholder `example.com/feed`.
- Helper: "Paste a website address and we'll look for its feed, or paste the feed address directly."
- Actions: Cancel; Continue (disabled with empty; submits on Enter).
- No scheme required: `example.com` is accepted. Malformed input → inline "That doesn't look like a web address." and keep text.

**Discovery loading**
- Screen/overlay shows "Looking for a feed…" with a calm progress hint; Cancel returns to S-10 with typed address preserved.

**S-11 Choose a feed (multiple)**
- Heading: "We found more than one feed". Subtext: "Choose the one you want to follow."
- List rows: feed title, site domain, one-line description or latest item sample; tap selects → Preview. Back returns to S-10 with address retained.

**S-12 Preview & details**
- Preview card: feed title, website, feed address, description (if provided), and a "Recent articles" mini-list (1–3 titles) to build confidence.
- Editable name field (prefilled with detected title). No category picker in the quick path (dropped, OQ-09).
- "More options" disclosure (collapsed by default) → S-13/F-12.
- Primary: Add feed. Secondary/back: Back (returns to S-10 with address if no edits, or confirms discard if edited? See below).
- Notice: submitting does not navigate away until result; loading state "Adding…" disables Add button and prevents double-submit.

**Already subscribed state**
- "You're already following this feed." Shows feed name if known; actions Done / View in Feed; does not create duplicate. Back returns to edit address.

**None found / blocked**
- "We couldn't find a feed on that page." Helpful bullets: try the direct feed address; some sites hide their feed; if credentials are needed, More options (long-term) or contact admin. Actions: Edit address / Try again.
- Network failure: "We couldn't reach that site." + Try again / Edit address; keep input.

**S-14 Success**
- "Feed added" with feed title; actions: Done (returns to previous page/Feed) and Add another (returns to S-10 fresh).
- No modal blocking; no unread count added.

---
