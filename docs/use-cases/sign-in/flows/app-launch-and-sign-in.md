# F-01 — App launch, backend connection & sign-in

```mermaid
flowchart TD
    A[Open app] --> B{Active session?}
    B -- yes --> F[Open Feed / requested screen]
    B -- no --> C{Saved accounts?}
    C -- yes --> SA[S-01 Saved accounts<br/>identity · service/server · Remove]
    SA -- select with stored access --> R[Restore session locally<br/>validate/renew when online]
    SA -- select needing sign-in --> H[S-01 Sign in to your reader<br/>connection/identity prefilled]
    SA -- Add another account --> CON[S-01 Connect to reader<br/>service selector unselected · FreshRSS (GReader), FreshRSS (extension), or On this device<br/>data location and server address when selected]
    SA -- Remove --> RC[Remove account confirmation<br/>Cancel / Remove account]
    C -- no --> CON
    RC -- Cancel --> SA
    RC -- confirm --> C
    CON --> D{Backend auth method}
    D -- redirect --> G[S-01 Signing you in…<br/>→ reader / identity provider · Open browser / Cancel]
    D -- credentials --> H
    D -- none --> F
    R -- success/authorised --> F
    R -- offline / unreachable / timeout / inconclusive --> OF[Activate saved account<br/>cached content + offline indicator]
    OF --> F
    R -- needs sign-in (missing / rejected / interactive) --> H
    G --> I{Result}
    H --> I
    I -- success --> J{Authorised?}
    J -- yes --> F
    J -- no --> K[S-01 Access not available<br/>Contact administrator · Try again]
    I -- cancelled/denied/invalid credentials --> L[S-01 Sign-in not completed<br/>Try again]
    I -- network error --> M[S-01 Could not reach your reader<br/>Try again · Change server]
    F --> N{Feed state}
    N -- no sources --> O[Empty Feed: No sources yet · Refresh / Feed controls]
    N -- has sources --> P[Feed cards or empty state]
```

1. Open app: active or restorable session → Feed (or requested screen); offline launch or validation that cannot connect, times out, or is inconclusive restores/activates with cached content + offline indicator and no sign-in. No active session but saved accounts exist → S-01 Saved accounts (identity, `FreshRSS (GReader) · server`, `FreshRSS (extension) · server`, or `On this device`, Sign in needed status only when saved access is missing, Add another account, per-account Remove). No saved accounts → S-01 Connect (Service selector starts unselected with disabled placeholder "Select a service"; selecting `FreshRSS (GReader)`, `FreshRSS (extension)`, or `On this device` shows its data-location help, plus the server address only for the FreshRSS services; Continue stays disabled until a service is selected and a required server address is non-empty) → Continue; backend reports redirect, credentials, or none. Prefilled contextual returns keep the existing service and address.
2. Saved accounts: selecting an account with stored access restores/activates its session locally, validates/renews online when available, then opens Feed; offline or validation that cannot connect, times out, or is inconclusive activates it with cached content + offline indicator and opens no sign-in flow, keeping previous account data hidden/isolated and deleting no credentials/data. Selecting an account needing sign-in (missing stored access, genuine backend rejection/expiry, or required interactive sign-in/redirect/MFA) opens its sign-in form prefilled; Add another account opens a fresh unselected Connect; Remove opens confirmation and removes only that account (credentials, local data, connection) after confirm. Saved-account/storage rules follow [Auth](../../../foundations/technical/design/auth.md#saved-accounts-and-account-actions).
3. Backend-directed sign-in: redirect sends the reader to the reader/IdP (FreshRSS (extension) Form/HTTP auth through FreshRSS's login flow, or direct OIDC/SSO to the configured identity provider); while waiting, **Open browser** reopens the same pending handoff in the system browser without starting a new attempt or replacing state, and **Cancel** (same as system Back or leaving `/redirect`) cancels the pending attempt and returns quietly to the previous Connect/accounts state (or Feed if a late exchange completes); returning from an external sign-in failure while signed out (denied/error callback, failed exchange, or a callback after the pending attempt expired or was lost without in-app cancellation) shows "Sign-in wasn't completed" with Try again/Change server, on launch or while the app is already running, instead of silently discarding the callback, while callbacks arriving when a reader is already signed in are ignored; credentials shows S-01 credential form with provider-supplied fields/help (FreshRSS (GReader): username + API password; local: single username, provisional no password — existing username signs in, new creates a local user on device); none proceeds directly (FreshRSS extension uses the configured default user through the ClientAuth bridge). Return success authorised → Feed (Version 0 lands directly, no onboarding check; no sources shows empty "No sources yet" state, including a local or FreshRSS extension account with no sources). If already connected and signed in, skip connect/sign-in. Switching accounts from Account reuses the saved-accounts view and hides the previous account's data until the target session is restored or authentication completes; local usernames switch local users offline.
4. Failure: cancelled/denied → "Sign-in wasn't completed" + Try again/help; invalid credentials → plain error, preserve entered values (password stays masked); unauthorised → access-not-enabled/contact admin + Try again/Sign out; network/unreachable while connecting or in interactive sign-in → retry and Change server (returns to Connect with the selected service and address prefilled), no private content. On Android 17+, server-backed FreshRSS connections check/request local network permission lazily (never at launch or for `On this device`); a denial still attempts the connection, and a network/unreachable failure while permission is still missing offers **Allow local network** when Android can prompt again or **Open settings** (Nearby devices) when it cannot, plus Try again/Change server (M-167, M-168). Saved accounts with stored access follow offline cached behavior instead of showing sign-in failure. Session expiry follows [F-13](../../session-expiry/flows/session-expiry.md): silent re-auth first; S-02 prompt only when saved access is missing, genuinely rejected/expired, or interactive sign-in/redirect/MFA is required; network/timeout/inconclusive validation or renewal failures are offline and do not open S-02.

**Edge cases:** invalid or unreachable server address, backend auth method changed/disabled, cancelled sign-in, MFA timeout, IdP unreachable, account not mapped, disabled account, deep link to page after sign-in, app restart while the browser handoff is pending (resumes from the callback deep link when the protected attempt is still valid and waits without automatically reopening the browser; while waiting, Open browser reopens the same pending handoff and Cancel returns quietly to Connect/accounts; a failed or expired/lost attempt returns to the plain-language sign-in error with Try again/Change server instead of silence, while a stale callback after explicit in-app Cancel stays silently ignored and callbacks arriving while already signed in are ignored); opener failure recovers through the plain unreachable error with Try again/Change server; destination resolves or falls back to Feed with explanation. Signing in as a different user creates a new `(connectionId, userId)` scope and never exposes the prior account's data. Session expiry/destination preservation handled via S-02.
