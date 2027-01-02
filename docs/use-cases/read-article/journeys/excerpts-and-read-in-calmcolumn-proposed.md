# J20 — Maya meets excerpts, unavailable content, and Read in CalmColumn (proposed — OQ-42 validation)

> **Proposed — pending OQ-42 validation.** This journey is a proposal, not approved canonical behavior. Proposed states, labels, extraction UI, and rules are provisional; canonical rules and approved requirements are unchanged.

**Primary use case:** [UC-05](../use-case.md)

**Step mocks:** [M-158–M-163 storyboard](excerpts-and-read-in-calmcolumn-proposed-mocks.html)

**Persona:** Maya · **Duration:** 2 minutes · **Device:** phone

1. Opens a known excerpt/summary or unknown-completeness item: proposed no auto-fit-read and no auto-finish at excerpt end; whether the first user-driven scroll starts In progress is an open OQ-42 question (not settled); manual Mark read/unread works.
2. While the body is loading, the item stays unread/current: skeleton or stub height never starts In progress or Read.
3. When content is temporarily unavailable, metadata with Retry / Open original appears; stub height or metadata layout never starts In progress or Read; manual state still works.
4. **Read in CalmColumn** is an explicit reader action only, never automatic on refresh/open. With multiple candidates, the reader chooses which link to bring in; Article and Comments stay separate; no paywall/login bypass.
5. Successful extraction supplies in-app text and enters the normal in-app reading matrix: extraction itself does not mark Read; the first user-driven scroll starts In progress and the end marks Read. Original feed item state and candidate links are preserved; cache/provenance stay separate.
6. Failed extraction leaves the original item, content, and state intact and falls back to **Open original** / **Try again**; failure is normal, with no automatic fetch/retry and no paywall/login bypass.

**Emotional arc:** incomplete content is clear → explicit choice → readable result or plain fallback.

**Design implication:** Proposed non-body and extraction flows never infer reading from stub height or automatic fetching; extracted content follows the normal reading matrix only after explicit success; extraction is a new capability needing its own design and OQ-42 validation.
