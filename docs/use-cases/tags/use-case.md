# UC-12 — Explore automatic tags

- **Actor:** Reader
- **Goal:** See automatic tags and find articles by topic across feeds.
- **Preconditions:** Some articles have tags.
- **Trigger:** Taps a tag chip on a card/reader, or opens the Tags index.
- **Main scenario:**
  1. Tapping a chip opens the Tag view for that tag: non-dismissed cards from all feeds newest first, with the normal controls and Show read behavior.
  2. Tapping the tag icon in the top bar opens the Tags sheet: alphabetical/searchable list of all tags, no counts.
  3. Selecting a tag opens its Tag view.
- **Extensions:**
  - *Tag not yet on a new article:* card simply shows fewer/no chips; tagging updates appear without moving cards.
  - *Tag has no visible articles (e.g., all dismissed/hidden by Show read):* empty state with Show read guidance where relevant.
  - *Dismissed articles:* never shown in Tag view.
- **Postconditions:** Reader can browse by tag without managing tags.
