# F-13 — Session expiry during use

```mermaid
flowchart TD
    A[User performs action or opens page] --> B{Session valid?}
    B -- yes --> C[Continue]
    B -- no --> D[Preserve current screen/input/scroll]
    D --> E[Show session expired dialog S-02:<br/>Sign in again to continue]
    E --> F{Reader choice}
    F -- Sign in --> G[S-01 backend sign-in:<br/>redirect · credentials]
    G --> H{Success?}
    H -- yes --> I[Return to preserved context;<br/>retry failed action or confirm clearly]
    H -- cancel/error --> J[Return to dialog; cached screen stays visible;<br/>actions keep prompting]
    F -- Not now --> K[Close dialog; stay on screen read-only for synced actions]
```

1. Any screen/session expiry → S-02 dialog over preserved dimmed screen with Sign in / Not now.
2. Not now closes dialog; cached content remains visible read-only; next sync action prompts again; focus trapped/Escape Not now/return focus.
3. Sign in → backend's sign-in method (redirect or credentials) → return exact page/article/scroll/form input (Post-Version 0 Add feed form preserved, ADD-09); current action retried or clearly shown not applied; no silent loss/duplicates.
4. Action-triggered: "Sign in again to save this change." accessibility announced.
