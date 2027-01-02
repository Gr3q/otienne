# F-13 — Session expiry during use

```mermaid
flowchart TD
    A[User performs action or opens page] --> B{Session genuinely rejected/expired?}
    B -- no --> C[Continue; network/timeout/inconclusive validation is offline, not expiry]
    B -- yes --> D[Preserve current screen/input/scroll]
    D --> E{Silent renewal with saved access possible?}
    E -- yes --> I[Return to preserved context;<br/>retry failed action or confirm clearly]
    E -- network / timeout / inconclusive --> OF[Keep cached content + offline indicator;<br/>no dialog; retry later]
    E -- no / rejected / interactive required --> F[Show session expired dialog S-02:<br/>Sign in again to continue where you left off]
    F --> G{Reader choice}
    G -- Sign in --> H[S-01 backend sign-in:<br/>redirect · credentials]
    H --> H2{Success?}
    H2 -- yes --> I
    H2 -- cancel/error --> J[Return to dialog; cached screen stays visible;<br/>actions keep prompting]
    G -- Not now --> K[Close dialog; stay on screen read-only for synced actions]
```

1. Genuine screen/session expiry or backend rejection → silent renewal with saved access is attempted first; if it succeeds, continue/retry without a dialog. Network-related, timeout, or inconclusive validation/silent-renewal failure is treated as offline (cached content + offline indicator, no dialog). When saved access is missing, genuinely rejected/expired, or interactive sign-in/redirect/MFA is required → S-02 dialog over preserved dimmed screen with Sign in / Not now.
2. Not now closes dialog; cached content remains visible read-only; next sync action prompts again; focus trapped/Escape or Android Back Not now/return focus. The reauth modal traps focus; Escape or Android Back cancels back to the dialog while the cached screen stays preserved.
3. Sign in → backend's sign-in method (redirect or credentials) → return exact page/article/scroll/form input (Post-Version 0 Add feed form preserved, ADD-09); current action retried or clearly shown not applied; no silent loss/duplicates.
4. Action-triggered: "Sign in again to save this change." accessibility announced.
