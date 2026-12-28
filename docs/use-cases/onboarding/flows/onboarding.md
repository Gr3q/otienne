# F-17 — Onboarding: Welcome → first feed → success

```mermaid
flowchart TD
    A[SSO success S-01] --> B{Has source feeds?}
    B -- yes --> C[Feed S-03 — no onboarding]
    B -- no --> D{Onboarding skipped or completed?}
    D -- yes --> E[Empty Feed S-03]
    D -- no --> F[S-17 Welcome]
    F -- Add your first feed --> G[Add feed S-10 → S-11/S-12]
    F -- Import feeds if in scope --> H[F-20 OPML import]
    F -- Maybe later --> I[Mark onboarding skipped; Empty Feed S-03]
    G -- feed added first time --> J[S-18 First-feed success]
    G -- error/none/duplicate --> G
    J -- optional choice Everything / First 5 / First 10 --> J
    J -- Start reading --> K[Feed S-03]
    J -- Add another feed --> G
    H -- imported with feeds --> C
    H -- cancel/error --> F
```

| Step | Screen / reader action | Behavior & feedback |
| --- | --- | --- |
| 1 | App checks onboarding state after SSO | If sources exist or onboarding already completed/skipped, go straight to Feed/empty Feed. No Welcome shown. |
| 2 | **S-17 Welcome** | One calm screen: headline "A quieter way to read", support line, three-point strip (No unread counts / Swipe left to dismiss / Swipe right to star). Primary **Add your first feed**; optional **Import feeds** secondary; **Maybe later** exit. No forms, themes, notifications, or carousel. |
| 3 | Reader taps **Add your first feed** | Opens normal Add feed at S-10 (F-11) within onboarding. Back/Close returns to Welcome; if URL entered, discard confirmation. Errors stay inline; Maybe later still available. |
| 4 | First feed added | Continue to **S-18 First-feed success** (instead of the standard Add feed success screen). |
| 5 | **S-18 First-feed success** | Confirmation: mark, "Your first feed is in.", feed title, "New articles will appear in your Feed when you refresh." (or "It's already got something for you." if items exist). One-time gesture hint rows (swipe left dismiss / swipe right star / tap read) + note "You can always use the buttons on each card instead." Optional content choice: **"How much from each feed?"** with Everything (preselected), First 5 per feed, First 10 per feed; helper explains older articles stay unread and available from source; note changable in Feed controls. |
| 6 | Reader chooses a limit option | Selecting updates the default/global First X per feed setting (CUR-02); Everything = All. No confirmation needed; helper text remains. |
| 7 | Reader taps **Start reading** | Onboarding marked completed; open Feed. If the first feed has no articles yet, show "Your feed is ready" empty state with Refresh / View Feed controls. Onboarding never auto-refreshes. |
| 8 | Reader taps **Add another feed** | Opens Add feed again (pre-filled none); on success return to S-18 with the newly added feed confirmed; category remembered per F-11. |
| 9 | Reader taps **Maybe later** on Welcome | Onboarding marked skipped; land on empty Feed with Add a feed CTA (and maybe Import feeds if in scope). No repeat Welcome later. |
| 10 | Reader adds first feed later after skipping | Normal Add feed success confirmation only (no full S-18); if gesture hint never seen, an optional quiet inline hint may appear (OQ-22). |

**Edge cases:** session expires during onboarding → preserve S-17/S-18/S-10 step and input, show S-02, resume after SSO. Offline on Welcome/Add feed → normal inline offline/error states; Maybe later works; S-18 works offline with cached/empty Feed. No counts in any copy. Back from Welcome after skip? N/A; Welcome has no back.

---
