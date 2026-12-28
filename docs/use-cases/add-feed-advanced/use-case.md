# UC-14 — Add a feed with advanced feed options (long-term path)

- **Actor:** Reader (typically Jonas)
- **Goal:** Add an authenticated, custom-parsed, or otherwise advanced feed with full feed-options coverage.
- **Preconditions:** Triggered from Add feed premium path ("More options") or Edit feed later.
- **Main scenario:**
  1. Reader starts from Add feed, enters URL, gets to Preview.
  2. Expands **More options** and sees grouped sections: Details, Access & fetching, Refresh & archiving, Content & cleanup, Rules & tags.
  3. Reader expands only what they need; helper text explains each setting and sensible defaults remain visible.
  4. Uses Test/Preview where offered (e.g., credentials, content selector) to validate.
  5. Reader adds the feed; success; advanced settings applied.
- **Extensions:**
  - *Validation error* on an advanced field: inline message next to field, focus moves there, summary shown near Add button.
  - *Editing existing feed:* same form opens with saved values; Reset to defaults available; saving confirms.
  - *Unsubscribe later:* requires confirmation and explains effect (not undoable except re-adding).
- **Postconditions:** Feed is subscribed/updated with all specified options; common users never see advanced fields unless they expand More options.
