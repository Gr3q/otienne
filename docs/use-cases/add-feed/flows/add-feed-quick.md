# F-11 — Add feed: quick path (Post-Version 0 — deferred)

```mermaid
flowchart TD
    A[Post-Version 0: Feed controls → Your sources → Add a feed / empty-state CTA] --> B[S-10 Enter website or feed address]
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

**S-10 Enter address** — title "Add a feed"; field "Website or feed address" placeholder `example.com/feed`; helper "Paste a website address and we'll look for its feed, or paste the feed address directly."; Cancel; Continue disabled empty/Enter; no scheme required; malformed inline "That doesn't look like a web address." keeping text.

**Discovery loading** — "Looking for a feed…" calm activity; Cancel returns S-10 with address preserved.

**S-11 Choose feed (multiple)** — heading "We found more than one feed", subtext "Choose the one you want to follow."; rows title, site/domain, description/latest sample; tap → Preview; Back retains address.

**S-12 Preview & details** — title/site/feed address/description if provided; Recent articles 1–3 titles; editable name prefilled detected title; **no category picker**; **More options** collapsed → S-13/F-12; primary Add feed loading "Adding…" disabled/double-submit blocked; back/close confirms discard if edited, else retains URL/candidates; errors inline/preserved.

**Already subscribed** — "You're already following this feed." + feed name if known; Done / View in Feed; no duplicate; Back edits address.

**None found / blocked** — "We couldn't find a feed on that page."; try direct feed address/hidden feed/More options long-term/admin; Edit address / Try again. Network: "We couldn't reach that site." + Try again/Edit address keeping input.

**S-14 Success** — "Feed added" + feed title (no category); Done returns previous page/Feed; Add another returns S-10 fresh (URL cleared); no counts.
