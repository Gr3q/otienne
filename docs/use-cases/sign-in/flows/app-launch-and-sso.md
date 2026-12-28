# F-01 — App launch & SSO sign-in

```mermaid
flowchart TD
    A[Open app] --> B{Active session?}
    B -- yes --> C[Open Feed / requested screen]
    B -- no --> D[S-01 Signing you in…]
    D --> E[Redirect to organisation SSO]
    E --> F{Result}
    F -- success --> G{Account authorised?}
    G -- yes --> C
    G -- no --> H[S-01 Access not available<br/>Contact administrator · Try again]
    F -- cancelled/denied --> I[S-01 Sign-in not completed<br/>Try again]
    F -- network error --> J[S-01 Could not reach sign-in<br/>Try again · details]
    C --> K{Feed state}
    K -- no sources --> L[Empty Feed: No sources yet · Refresh / Feed controls]
    K -- has sources --> M[Feed cards or empty state]
```

| Step | Reader sees | Action / system behavior |
| --- | --- | --- |
| 1 | App opens to a calm loading/redirecting page with app name and "Signing you in…" | If a valid session exists, skip steps 2–3 and continue to Feed. |
| 2 | Brief "Signing you in…" | Redirect to identity provider. Preserve originally requested destination (e.g., shared article URL) if present. |
| 3 | Identity provider sign-in / MFA | Managed outside app. No app password field. |
| 4 | Return to app: loading skeleton → Feed | If authorisation fails, show explanation and contact guidance; never show private content. |
| 5 | Feed state check | Epoch 0 has no Welcome/onboarding: readers land on Feed; if the account has no sources, Feed shows the **"No sources yet"** empty state (Refresh / Feed controls). Epoch 1 onboarding (S-17/F-17) is deferred with Add feed. |

**Edge cases:** sign-in cancelled, MFA timeout, IdP unreachable, account not mapped, disabled account, deep link to a dismissed/favourites page after sign-in. Destination must still resolve or cleanly fall back to Feed with explanation.

---
