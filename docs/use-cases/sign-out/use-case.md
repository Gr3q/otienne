# UC-02 — Sign out on a shared device
- **Actor:** Reader
- **Goal:** Sign out safely, especially on a shared device.
- **Trigger:** Account → Sign out.
- **Main scenario:**
  1. Confirmation explains cached content/settings on device will be removed.
  2. If unsynced changes exist, explicit scrollable list grouped by type naming affected article/preference (no counts/badges); **Keep me signed in** (safe default) / **Sign out anyway** (discards queued changes, clears cache, signs out).
  3. Confirm → clear local cached articles/settings/state + IdP/session sign-out; return signed-out state. If no pending, normal Cancel/Sign out.
- **Extensions:** IdP sign-out fails → still clear local cache + explain. Sign out anyway discards queued changes, no silent loss/forced block.
- **Postconditions:** Next person on device cannot see previous user's content.
