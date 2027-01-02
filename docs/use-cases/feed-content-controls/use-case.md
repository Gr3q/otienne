# UC-19 — Use controls to shape Feed content
- **Actor:** Reader
- **Goal:** Shape what appears in Feed and find content beyond limits/exclusions.
- **Preconditions:** Signed in.
- **Trigger:** Sliders icon → Feed controls (S-19) from Feed/Later/Favourites; Source controls from Your sources/Source view.
- **Main scenario:**
  1. Open Feed controls; adjust Show read, First X per feed, Include in Feed via Your sources; reset presentation settings confirmed resets inclusion/limits only.
  2. Changes immediate/persist; capped/excluded items stay unread/available in Source view/Favourites/Later; no counts.
  3. Source controls open from Your sources: Include switch, per-source Newest override, Open source view; source view shows all eligible no cap.
- **Extensions:** No sources → "No sources yet." (no Add a feed row Version 0); save failure reverts + message; Source view limit/exclusion notes with Change/Include.
- **Postconditions:** Presentation choices persisted locally per user; no state mutation/deletion; no counts.
