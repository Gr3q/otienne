# F-02 — Sign out

```mermaid
flowchart TD
    A[Account menu in top bar] --> B[Choose Sign out]
    B --> C[S-09 Confirmation:<br/>Clear cached content & sign out]
    C -- cancel --> D[Return to app, unchanged]
    C -- pending changes --> P[Explicit list of unsynced changes<br/>Keep me signed in / Sign out anyway]
    P -- Keep me signed in --> D
    P -- Sign out anyway --> E[Discard queued changes + clear local content]
    C -- confirm, no pending --> E
    E --> F[Sign out at identity provider]
    F --> G[Signed-out screen / SSO start]
```

1. Entry: avatar/profile in top bar → Account menu.
2. Confirmation copy: *"Sign out? Cached articles and settings on this device will be removed. You'll need to sign in again to read."* Buttons: Cancel / Sign out.
3. If unsynced changes exist: confirmation lists exactly what hasn't synced yet, grouped by change type with affected article or preference names, no counts. Reader chooses **Keep me signed in** (stay; sync later) or **Sign out anyway** (discard those changes and continue).
4. On confirm/sign-out-anyway: locally cached cards/images and queued changes are removed; then sign out of SSO.
5. Postcondition: no previous user content visible without signing in.

---
