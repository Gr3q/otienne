# J5 — Jonas adds a protected, full-content feed (long-term)

**Primary use case:** [UC-14](../use-case.md)

**Step mocks:** [M-58–M-64 storyboard](add-protected-feed-mocks.html)

**Persona:** Jonas · **Duration:** 2–3 minutes · **Device:** desktop browser · **Scope:** Post-Version 0 deferred (OQ-09)

1. Opens Add feed, subscribes URL, reaches Preview.
2. Preview shows login-required notice or he knows credentials needed; opens **More options**.
3. **Access & fetching:** expands HTTP credentials, enters username/password, taps **Test access**; confirmation; timeout/UA/SSL options available.
4. **Content & cleanup:** enables full-article retrieval, CSS selector for body + comments removal; Preview shows sample extracted content.
5. **Refresh & archiving:** longer refresh interval, default archive policy.
6. **Rules:** optional rule title contains "Open Thread" → mark read, preview existing matches.
7. Add feed → success confirms feed + advanced settings saved; inline summary points to missing field without losing input.

**Design implication:** power behind progressive disclosure; common path never requires knowing CSS selector.
