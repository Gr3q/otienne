# UC-02 — Sign out on a shared device

- **Actor:** Reader
- **Goal:** Leave the app safely on a shared device.
- **Preconditions:** Reader is signed in.
- **Trigger:** Opens the account menu and chooses Sign out.
- **Main scenario:**
  1. Confirmation explains sign-out also removes cached content from this device.
  2. Reader confirms. If any changes are still unsynced, the confirmation explicitly lists what hasn't synced and offers **Keep me signed in** or **Sign out anyway**.
  3. On confirmation, app clears cached articles, settings, and queued actions, signs out of the identity provider, and shows the signed-out screen.
- **Extensions:** Reader cancels or chooses Keep me signed in → remains signed in, nothing changes; queued changes stay so they can sync later.
- **Postconditions:** No previous user's article content is visible without signing in again.
