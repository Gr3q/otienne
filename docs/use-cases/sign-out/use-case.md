# UC-02 — Sign out on a shared device
- **Actor:** Reader
- **Goal:** Sign out safely by removing saved credentials/session and active connection while keeping local user data isolated and hidden until the same user signs in again, especially on a shared device.
- **Trigger:** Account → Sign out.
- **Main scenario:**
  1. Confirmation explains saved sign-in/credentials and active connection will be removed while local articles, settings, state, and queued changes stay on device hidden until the same user signs in again.
  2. If unsynced changes exist, explicit scrollable list grouped by type naming affected article/reader state (no counts/badges; Version 0 preferences are device-local and never queued as pending changes); explains they stay on device and sync after signing in again; **Keep me signed in** (safe default) / **Sign out anyway** (keeps queued changes, signs out).
  3. Confirm → clear saved credentials/session and active backend connection; sign out at the backend where supported; return signed-out state with local data hidden. If no pending, normal Cancel/Sign out.
- **Extensions:** Backend sign-out fails → still clear saved credentials/session and active connection, keep local data hidden + explain. No-auth backend has no sign-in session to end but still clears session material. Queued changes are never discarded; no silent loss/forced block.
- **Postconditions:** A credential-less saved account remains on device; other saved accounts are unaffected; next person on device cannot see previous user's content, settings, or active connection; signing in again as the same user restores their local data and queued changes, while another user sees a clean scope.
