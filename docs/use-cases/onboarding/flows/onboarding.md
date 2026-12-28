# F-17 — Onboarding: Welcome → first feed → success (Epoch 1 — deferred)

> **Deferred to Epoch 1 (OQ-09 resolved).** First-run onboarding moves with Add feed to Epoch 1; Epoch 0 opens directly to Feed (no Welcome). The one-time first-list gesture hint and Help remain Epoch 0 (M-27). Design retained for Epoch 1.


```mermaid
flowchart TD
    A[SSO success S-01] --> B{Has source feeds?}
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
| 1 | App checks onboarding state after SSO | If sources exist or onboarding already completed/skipped, go straight to Feed/empty Feed. No Welcome shown. |
| 2 | **S-17 Welcome** | One calm screen: headline "A quieter way to read", support line, primary **Add your first feed**, and **Skip for now** exit. No Import feeds unless OPML is later implemented (OQ-23 resolved). No principle strip, forms, themes, notifications, or carousel. |
| 3 | Reader taps **Add your first feed** | Opens normal Add feed at S-10 (F-11) within onboarding. Back/Close returns to Welcome; if URL entered, discard confirmation. Errors stay inline; Skip for now still available. |
| 4 | First feed added | Continue to **S-18 First-feed success** (instead of the standard Add feed success screen). |
| 5 | **S-18 First-feed success** | Confirmation: mark, "Your first feed is in.", feed title, "New articles will appear in your Feed when you refresh." (or "It's already got something for you." if items exist). Actions: **Start reading** (primary) and **Add another feed** (secondary). No gesture hint or content-limit question. |
| 6 | Reader taps **Start reading** | Onboarding marked completed; open Feed. If cards are visible, show the one-time dismissible inline gesture hint at the top of the list. If the first feed has no articles yet, show "Your feed is ready" empty state with Refresh / View Feed controls; the hint appears when cards first become visible. Onboarding never auto-refreshes. |
| 7 | Reader taps **Add another feed** | Opens Add feed again (URL cleared); on success return to S-18 with the newly added feed confirmed. |
| 8 | Reader taps **Skip for now** on Welcome | Onboarding marked skipped; land on empty Feed with Add a feed CTA. No repeat Welcome later. |
| 9 | Reader adds first feed later after skipping | Normal Add feed success confirmation only (no full S-18); the quiet inline gesture hint appears on the first populated list if it has not been shown yet, and can be re-found in Help. |

**Edge cases:** session expires during onboarding → preserve S-17/S-18/S-10 step and input, show S-02, resume after SSO. Offline on Welcome/Add feed → normal inline offline/error states; Skip for now works; S-18 works offline with cached/empty Feed. No counts in any copy. Back from Welcome after skip? N/A; Welcome has no back.

---
