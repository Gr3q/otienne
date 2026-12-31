# F-17 — Onboarding: Welcome → first feed → success (Post-Version 0 — deferred)

```mermaid
flowchart TD
    A[Backend sign-in success S-01] --> B{Has source feeds?}
    B -- yes --> C[Feed S-03 — no onboarding]
    B -- no --> D{Onboarding skipped or completed?}
    D -- yes --> E[Empty Feed S-03]
    D -- no --> F[S-17 Welcome]
    F -- Add your first feed --> G[Add feed S-10 → S-11/S-12]
    F -- Skip for now --> I[Mark onboarding skipped; Empty Feed S-03]
    G -- feed added first time --> J[S-18 First-feed success]
    G -- error/none/duplicate --> G
    J -- Start reading --> K[Feed S-03]
    J -- Add another feed --> G
```

| Step | Screen / reader action | Behavior & feedback |
| --- | --- | --- |
| 1 | App checks onboarding state after backend sign-in | Sources exist or already completed/skipped → Feed/empty Feed, no Welcome |
| 2 | **S-17 Welcome** | Mark, primary **Add your first feed**, **Skip for now**; no headline or supporting copy. No Import unless OPML later; no principle strip/forms/themes/notifications/carousel |
| 3 | Taps **Add your first feed** | Normal Add feed S-10 (F-11) in onboarding; Back/Close returns Welcome (typed URL discard confirm); inline errors/Skip always available |
| 4 | First feed added | Continue **S-18 First-feed success** instead of standard success |
| 5 | **S-18 First-feed success** | Confirmation "Your first feed is in.", feed title, "New articles will appear in your Feed when you refresh." (or "It's already got something for you."); **Start reading** / **Add another feed**; no hint/limit question |
| 6 | **Start reading** | Onboarding complete; Feed; if cards visible show one-time dismissible inline gesture hint; if no articles "Your feed is ready" (Refresh/View Feed controls); no auto-refresh after the initial snapshot |
| 7 | **Add another feed** | Opens Add feed again; success returns S-18 newly added feed (URL cleared; no category) |
| 8 | **Skip for now** on Welcome | Marks skipped; empty Feed; no repeat Welcome later |
| 9 | Adds first feed later after skip | Normal Add feed success only (no full S-18); hint appears first populated list if not shown, recallable Help |

**Edge cases:** session expiry during onboarding → preserve S-17/S-18/S-10 step/input, S-02 resume after backend sign-in. Offline on Welcome/Add feed → inline errors, Skip works, S-18 works cached/empty Feed. No counts. Welcome no back.
