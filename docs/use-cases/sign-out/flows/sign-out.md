# F-02 — Sign out

```mermaid
flowchart TD
    A[Account menu in top bar] --> B[Choose Sign out]
    B --> C[S-09 Confirmation:<br/>Remove saved sign-in & active connection, keep local data hidden]
    C -- cancel --> D[Return to app, unchanged]
    C -- pending changes --> P[Explicit list of unsynced changes<br/>Keep me signed in / Sign out anyway]
    P -- Keep me signed in --> D
    P -- Sign out anyway --> E[Keep queued changes + local content hidden]
    C -- confirm, no pending --> E
    E --> F[Clear saved credentials/session and active connection]
    F --> G[Backend sign-out where supported]
    G --> H[S-01 Signed out / saved accounts view]
```

1. Account → Sign out.
2. Pending offline changes? Dialog "Sign out?" explains changes stay on device and sync after signing in again; explicit scrollable list grouped by type + affected article/reader state (no counts/badges; Version 0 preferences are device-local and not pending synced changes); **Keep me signed in** default (cancels) / **Sign out anyway** (keeps queue, signs out). No silent loss/forced block.
3. No pending: normal "Sign out?" confirmation; Cancel / Sign out.
4. Loading; clear saved credentials/session and active connection; sign out at the backend where supported; keep per-user local data/prefs/queue hidden on device; return S-01 signed-out/Connect. If backend sign-out fails, still remove saved credentials/session and active connection, keep local data hidden + explain. A no-auth backend has no session to end but still clears session material.
