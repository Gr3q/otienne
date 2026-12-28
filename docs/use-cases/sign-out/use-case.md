# UC-02 — Sign out on a shared device
- **Actor:** Reader
- **Goal:** Sign out safely, clearing local data and the backend connection, especially on a shared device.
- **Trigger:** Account → Sign out.
- **Main scenario:**
  1. Confirmation explains cached articles, settings, credentials, and connection to the reader on device will be removed.
  2. If unsynced changes exist, explicit scrollable list grouped by type naming affected article/preference (no counts/badges); **Keep me signed in** (safe default) / **Sign out anyway** (discards queued changes, clears local data, signs out).
  3. Confirm → clear local cached articles/settings/state/credentials/backend connection; sign out at the backend where supported; return signed-out state. If no pending, normal Cancel/Sign out.
- **Extensions:** Backend sign-out fails → still clear local cache/credentials/connection + explain. No-auth backend has no sign-in session to end but still clears local data/connection. Sign out anyway discards queued changes, no silent loss/forced block.
- **Postconditions:** Next person on device cannot see previous user's content or connection.
