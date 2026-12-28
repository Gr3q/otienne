# J5 — Jonas adds a protected, full-content feed (long-term)

> **Deferred to Epoch 1 (OQ-09 resolved).** Advanced Add feed / feed settings moved to Epoch 1; design retained for Epoch 1.


**Primary use case:** [UC-14](../use-case.md)

**Persona:** Jonas · **Duration:** 2–3 minutes · **Device:** desktop browser

1. He opens Add feed, enters a subscription URL, and reaches the Preview.
2. The preview shows a login-required notice or he knows this site needs credentials. He opens **More options**.
3. Under **Access & fetching** he expands HTTP credentials, enters username/password, and taps **Test access**. A confirmation shows the feed can be read. A timeout, user-agent, or SSL option is available with plain-language help.
4. Under **Content & cleanup** he enables full-article retrieval, enters a CSS selector for the article body and another to remove the comments block. He taps **Preview** and sees sample extracted content.
5. Under **Refresh & archiving** he sets the feed to a longer refresh interval and keeps the default archive policy.
6. Under **Rules** he optionally adds a simple rule: posts whose title contains "Open Thread" are marked read, with a preview of matching existing items.
7. He taps **Add feed**. Success confirms the feed and that advanced settings were saved. If anything was missing, an inline summary points to the field without losing anything he typed.

**Design implication:** power exists behind progressive disclosure. The common path never requires knowing what a CSS selector is.

---
