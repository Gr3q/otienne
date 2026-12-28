# UC-14 — Add a feed with advanced feed options (long-term path)
> **Deferred to Post-Version 0 (OQ-09 resolved).** Advanced Add feed/feed settings kept as Post-Version 0 design.
- **Actor:** Reader (typically Jonas)
- **Goal:** Add authenticated/custom-parsed/advanced feed with full option coverage.
- **Preconditions:** Post-Version 0 Add feed "More options" or edit feed later.
- **Main scenario:**
  1. Start Add feed, URL → preview.
  2. Expand **More options**: Details, Access & fetching, Refresh & archiving, Content & cleanup, Rules.
  3. Expand only needed; helpers + sensible defaults visible; Test/Preview where offered.
  4. Add feed applies settings; success; advanced values saved.
- **Extensions:** Invalid advanced field inline message + summary near Add, focus field; edit existing feed reuses prefilled form + Reset defaults; unsubscribe separate confirm/no undo except re-add.
- **Postconditions:** Feed subscribed/updated with options; common path never requires advanced fields.
