# F-01 — App launch & SSO sign-in

```mermaid
flowchart TD
    A[Open app] --> B{Active session?}
    B -- yes --> C[Open Feed / requested screen]
    B -- no --> D[S-01 Signing you in…]
    D --> E[Redirect to organisation SSO]
    E --> F{Result}
    F -- success --> G{Account authorised?}
    G -- yes --> N{First visit, no source feeds,<br/>onboarding not skipped/completed?}
    G -- no --> H[S-01 Access not available<br/>Contact administrator · Try again]
    N -- yes --> O[S-17 Welcome onboarding F-17]
    N -- no --> C
    F -- cancelled/denied --> I[S-01 Sign-in not completed<br/>Try again]
    F -- network error --> J[S-01 Could not reach sign-in<br/>Try again · details]
    C --> K{Feed state}
    K -- no feeds --> L[Empty Feed with Add a feed CTA]
    K -- has feeds --> M[Feed cards or empty state]
```

| Step | Reader sees | Action / system behavior |
| --- | --- | --- |
| 1 | App opens to a calm loading/redirecting page with app name and "Signing you in…" | If a valid session exists, skip steps 2–3 and continue to onboarding check / Feed. |
| 2 | Brief "Signing you in…" | Redirect to identity provider. Preserve originally requested destination (e.g., shared article/tag URL) if present. |
| 3 | Identity provider sign-in / MFA | Managed outside app. No app password field. |
| 4 | Return to app: loading skeleton → onboarding Welcome or Feed | If authorisation fails, show explanation and contact guidance; never show private content. |
| 5 | Onboarding check | First visit with no sources and onboarding not skipped/completed → S-17 Welcome (F-17). Existing readers with sources, or returning after skip/completion, skip onboarding and land on Feed. |

**Edge cases:** sign-in cancelled, MFA timeout, IdP unreachable, account not mapped, disabled account, deep link to a dismissed/favourites/tag page after sign-in. Destination must still resolve or cleanly fall back to Feed with explanation.

---
