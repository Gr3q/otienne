# UC-02 — Sign out on a shared device

- **Actor:** Reader
- **Goal:** Leave the app safely on a shared device.
- **Preconditions:** Reader is signed in.
- **Trigger:** Opens the account menu and chooses Sign out.
- **Main scenario:**
  1. Confirmation explains sign-out also removes cached content from this device.
  2. Reader confirms.
  3. App clears cached articles, settings, and queued actions, signs out of the identity provider, and shows the signed-out screen.
- **Extensions:** Reader cancels → remains signed in, nothing changes.
- **Postconditions:** No previous user's article content is visible without signing in again.
