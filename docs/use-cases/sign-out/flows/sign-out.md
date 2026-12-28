# F-02 — Sign out

```mermaid
flowchart TD
    A[Account menu in top bar] --> B[Choose Sign out]
    B --> C[S-09 Confirmation:<br/>Clear cached content, settings, connection & sign out]
    C -- cancel --> D[Return to app, unchanged]
    C -- pending changes --> P[Explicit list of unsynced changes<br/>Keep me signed in / Sign out anyway]
    P -- Keep me signed in --> D
    P -- Sign out anyway --> E[Discard queued changes + clear local content]
    C -- confirm, no pending --> E
    E --> F[Clear credentials and backend connection]
    F --> G[Backend sign-out where supported]
    G --> H[S-01 Signed out / Connect to reader]
```

1. Account → Sign out.
2. Pending offline changes? Dialog "Sign out?" / cached content removed; explicit scrollable list grouped by type + affected article/preference (no counts/badges); **Keep me signed in** default (cancels, keeps queue) / **Sign out anyway** (discards queued changes, clears local cache, signs out). No silent loss/forced block.
3. No pending: normal "Sign out?" confirmation; Cancel / Sign out.
4. Loading; clear per-user cached content/prefs/queue, credentials, and backend connection; sign out at the backend where supported; return S-01 signed-out/Connect. If backend sign-out fails, still clear local data/connection + explain. A no-auth backend has no session to end but still clears local data/connection.
