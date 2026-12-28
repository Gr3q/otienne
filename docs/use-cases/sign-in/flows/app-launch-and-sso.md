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

1. Open app: active session → Feed/requested screen; else S-01 "Signing you in…" → SSO redirect.
2. Return success authorised → Feed (Version 0 lands directly, no onboarding check; no sources shows empty "No sources yet" state). If already signed in skip redirect.
3. Failure: cancelled/denied → "Sign-in wasn't completed" + Try again/help; unauthorised → access-not-enabled/contact admin + Try again/Sign out; network → retry, no private content.

**Edge cases:** cancelled sign-in, MFA timeout, IdP unreachable, account not mapped, disabled account, deep link to page after sign-in; destination resolves or falls back to Feed with explanation. Session expiry/destination preservation handled via S-02.
