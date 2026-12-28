# F-13 — Session expiry during use

```mermaid
flowchart TD
    A[User performs action or opens page] --> B{Session valid?}
    B -- yes --> C[Continue]
    B -- no --> D[Preserve current screen/input/scroll]
    D --> E[Show session expired dialog S-02:<br/>Sign in again to continue]
    E --> F{Reader choice}
    F -- Sign in --> G[Redirect to SSO S-01]
    G --> H{Success?}
    H -- yes --> I[Return to preserved context;<br/>retry failed action or confirm clearly]
    H -- cancel/error --> J[Return to dialog; cached screen stays visible;<br/>actions keep prompting]
    F -- Not now --> K[Close dialog; stay on screen read-only for synced actions]
```

- Cached content remains visible while the dialog is dismissed; any new sync action re-opens the prompt.
- In Epoch 1, Add-feed form input is also preserved and restored after re-authentication (ADD-09); Epoch 0 preserves any unsaved form input.

---
