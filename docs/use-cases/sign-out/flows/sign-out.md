# F-02 — Sign out

```mermaid
flowchart TD
    A[Account menu in top bar] --> B[Choose Sign out]
    B --> C[S-09 Confirmation:<br/>Clear cached content & sign out]
    C -- cancel --> D[Return to app, unchanged]
    C -- confirm --> E[Clear local content & pending items]
    E --> F[Sign out at identity provider]
    F --> G[Signed-out screen / SSO start]
```

1. Entry: avatar/profile in top bar → Account menu.
2. Confirmation copy: *"Sign out? Cached articles and settings on this device will be removed. You'll need to sign in again to read."* Buttons: Cancel / Sign out.
3. On confirm: locally cached cards/images are removed, pending offline changes are warned about if any ("1 pending change hasn't synced yet. Sign out anyway?") — see open question OQ-13; then sign out of SSO.
4. Postcondition: no previous user content visible without signing in.

---
