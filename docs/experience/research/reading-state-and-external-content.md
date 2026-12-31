> **Status:** Research report (2026-12-30) — cited evidence and proposals. Only the first-user-driven-scroll reading-start rule is approved and reflected in canonical docs; fit-viewport flow, external/media/summary handling, expanded signals, and candidate-link/extraction proposals remain unvalidated and are not approved design direction. See the [technical research index](../../foundations/technical/research/README.md) for review notes and [OQ-42](../../decisions.md) for the open validation question. Where a proposal conflicts with the approved [Auth](../../foundations/technical/design/auth.md) / [Backend](../../foundations/technical/design/backend.md) docs or the design corpus, the latter win. OQ-42 remains open until validated; no thresholds, copy, screens, extraction UI, or new backend capability are approved here.

# Reading state, duration signals, and external content

- **Date:** 2026-12-30
- **Purpose:** cited findings and a proposal for reading-start/finish detection (OQ-42), content classes and length/viewport geometry, reading-time/dwell signals, link-only and external/media entries, candidate links from feeds, and explicitly bringing linked content into the app ("Read in Otium").
- **Method:** primary platform/spec sources fetched and re-checked 2026-12-30 (MDN, W3C, IETF, IANA, RSS Advisory Board, JSON Feed, Mozilla Readability, npm registry metadata, Rust crate docs.rs/crates.io API metadata); repo research and installed `greader_api` 0.8.0 source checked locally. Quotes are verbatim where quoted. **[F]** marks observed facts, **[R]** marks Otium proposals pending validation (not approved design direction); the approved first-user-driven-scroll rule is marked **Approved (canonical)**; **[U]** marks unverified items or checks still needed.
- **Scope:** product wording, approved state semantics, Auth/Backend contracts, and screen/mock design stay in the canonical docs. This report records evidence and proposed heuristics/capabilities only.

---

## 1. Summary

1. **No single signal can determine reading completion.** Long/scrollable pages provide structural evidence (user-driven scroll and end position), fit-viewport pages provide none, and link-only/external/media items may have no in-app body. Rules must be explicit per content class and viewport geometry, with manual confirmation only where evidence is genuinely ambiguous and manual Mark read/unread always available. **[F/R]**
2. **Article length/viewport changes the rule.** **Approved and canonical:** scrollable text (short-scroll or long-scroll) moves from unread to in progress on the **first user-driven scroll** — any actual scroll movement by the reader, with no distance threshold or scaling; keyboard and assistive scrolling count as user scroll, and non-user-driven movement (restore, anchor/footnote jumps, layout shifts, resize, programmatic scroll) never starts or finishes. **Existing canonical behavior:** user-driven end and content fitting without scrolling mark read. **Proposal pending OQ-42 validation (not canonical; conflicts with current content-fits-marks-read):** fit-viewport pages have no scroll and would use a fit-specific flow: immediate accidental back stays unread, ambiguous dwell shows a leave prompt (**Mark as read**, **Mark in progress**, **Keep unread** as safe default), and dwell above the confidence threshold marks read automatically. **[R]**
3. **Proposal pending OQ-42 validation (not canonical): non-body or stub content must never auto-fit-read.** Link-only/external-only, media-only, unavailable/loading items, and known excerpts/summary-only bodies would not become read merely because their stub or excerpt fits the viewport. Proposed external-only flow: **Open original** marks in progress; returning to an active reader/session shows a quiet one-time confirmation (**Mark as read** / **Keep in progress**); outside/background time and process kills never imply finish. Proposed media-only flow: starts on play and finishes only on verified natural end or manual action. Summary/excerpt scroll-start behavior remains an open question. **[R]**
4. **Browser/WebView lifecycle signals are partial, not reliable finalizers.** `visibilitychange` to hidden is the last reliably observable event; `beforeunload`, `pagehide`, and especially `unload` are not reliable on mobile, and `unload` blocks bfcache. Persist progressively and flush on hidden/pagehide; treat process kill as an interrupted session and never infer completion from it. **[F/R]**
5. **Reading-rate estimates are population averages, useful only for scaling confidence.** Brysbaert's meta-analysis (190 studies, 18,573 participants) estimates adult silent English reading at **238 wpm for non-fiction** and **260 wpm for fiction** (most adults 175–300 / 200–320), with lower rates for children, older adults, and second-language readers, and variation by language and word length. Store estimated reading time vs actual active dwell for calibration; never show timers, countdowns, percentages, or time pressure. **[F/R]**
6. **Reading signals are stored separately from derived state and heuristic version.** Useful local semantic data includes open/first-open timestamps, visible/focused/foreground time, background/lock/kill handling, scroll depth/position/settled layout, interactions (selection/copy, footnotes, links, media), content class/length, estimated reading time vs actual dwell, and external open/return. They are per-user reading state only — never analytics, telemetry, raw pointer/key logs, or behavioural profiling. **[R]**
7. **Feeds do not reliably express completeness or a single article link.** RSS `description` may be full text or a synopsis and items carry separate `link`, `comments`, and `enclosure` URLs; Atom entries have optional `content`/`summary` and multiple `atom:link` elements with IANA relations including `replies`; JSON Feed distinguishes permalink `url` from linkblog `external_url` and supports multiple attachments; FreshRSS/GReader compatibility returns a truncated `summary` (500,000 characters) with no completeness marker. Preserve candidate links and let the reader choose which to open or extract; never assume every link is the article. **[F/R]**
8. **Bringing content into the app is feasible for static text pages, not guaranteed.** Mozilla Readability extracts from a DOM but does not fetch, execute JavaScript, or sanitize untrusted HTML; its own documentation recommends a sanitizer and CSP. Rust crates `dom_smoothie`, `readability-rs`, and `ammonia` exist with verified docs/metadata but are not benchmarked by Otium. JS-rendered, login/paywalled, anti-bot, and non-article pages will fail or extract poorly; there is no paywall/login bypass. **Proposal pending design/validation (not approved capability):** explicit reader choice, multiple candidate links, sanitization/CSP, remote media privacy, failure fallback, caching/provenance, and a new Backend/app capability design. **[F/R]**
9. **This report proposes validation, not settled fit-dwell thresholds or copy.** OQ-42 stays open until usability and accessibility validation; fit-dwell thresholds belong to a versioned heuristic so signals survive calibration. Scroll start has no distance threshold. **[R]**

---

## 2. Web platform signals and their limits

### 2.1 Visibility, focus, lifecycle, and persistence

- **Page Visibility API [F]:** `document.visibilityState` is `visible` or `hidden`; `visibilitychange` fires when the tab/document becomes hidden by backgrounding, minimizing/obscuring the window, or device screen off. MDN notes `blur`/`focus` alone do not tell whether the page is actually hidden; hidden pages get timer throttling and stopped `requestAnimationFrame` work. ([MDN Page Visibility API])
- **Reliability for saving state [F]:** MDN calls the transition to `hidden` "the last event that's reliably observable by the page" and recommends treating it as the likely end of the user's session. `beforeunload` and `pagehide` are not reliably fired, especially on mobile; `unload` is especially unreliable and prevents bfcache; Chrome has stopped firing `unload` by default. Use `visibilitychange` as the primary lifecycle signal, `pagehide` as a fallback for unload/navigation, and do not rely on `beforeunload`/`unload` for normal state persistence. ([MDN visibilitychange], [MDN pagehide], [MDN beforeunload], [MDN unload])
- **Window focus [F]:** `focus`/`blur` fire when the window gains/loses focus; focus can leave the page content for browser chrome while the document remains visible. ([MDN focus], [MDN blur])
- **Process kill [F/R]:** No web event is guaranteed before an OS process kill or app swipe-away. Treat an unclean close as an interrupted session; persist progressively and on hidden/pagehide; never infer completion from kill or from elapsed wall time after a broken session. **[R]**
- **Active reading time [R]:** Count dwell only while the document is visible **and** the app has focus; pause on hidden/blur and resume on visible/focus. Track active duration with a monotonic clock and store wall-clock timestamps for provenance. Store background/outside gaps separately from active dwell so long background periods never inflate reading time. Verify whether hidden-state persistence completes in each target WebView; do not rely on a single async write at hide time. **[U]**

### 2.2 Geometry and scroll signals

- **IntersectionObserver [F]:** asynchronously reports when observed targets cross intersection thresholds relative to the viewport or a root element; options include `root`, `rootMargin`, `scrollMargin`, and thresholds. `trackVisibility` additionally tests visual (non-obscured) visibility but is experimental, computationally intensive, and requires a delay; default reporting is geometry intersection only. Intersection ratio is percentage-based and cannot trigger on exact pixel overlap. Useful for content blocks, sentinels, and end markers. ([MDN IntersectionObserver])
- **ResizeObserver [F]:** reports changes to an element's content/border box or SVG bounding box. Implementations invoke resize notifications before paint; cyclic resizing can produce "ResizeObserver loop completed with undelivered notifications" errors, so resizing work can be deferred to `requestAnimationFrame`. Use it to detect layout settling/content size changes, not as a reading signal itself. ([MDN ResizeObserver])
- **`scrollend` [F]:** fires when scrolling completes after pending updates and user gestures end; covers smooth/instant wheel, keyboard, snap, and other APIs; it does not fire if scroll position did not change. Baseline 2025 per MDN. Because programmatic/API scrolls also fire it, `scrollend` signals scroll completion timing, not user intent by itself. ([MDN scrollend])
- **User-driven vs programmatic movement [R]:** Distinguish user-driven scroll (recent wheel/touch/key/scrollbar input) from restore, anchor jumps, contents/footnote navigation, resize adjustments, and layout shifts. Only user-driven movement may start or finish reading; restoring position must never mark start or finish. Keyboard and assistive scrolling count as user-driven when they produce user-initiated scroll/focus movement. **[R]**
- **Viewport-dependent classification [R]:** define `scrollableDistance = contentScrollHeight - readingViewportHeight` after layout settles. A page can move between fits-viewport, short-scroll, and long-scroll when text size, viewport, orientation, images/fonts, or content change. Classify only after `layoutSettled`; a layout change never counts as progress or completion by itself. **[R]**

### 2.3 Interaction and assistive-technology signals

- **Useful supporting signals [R]:** user scroll intent, keyboard scroll keys, text selection/copy (flag/count only, not selected text), in-article link/footnote/contents activation, media play/ended, external handoff/return, and active visible+focused duration. Store only aggregate flags, counts, timestamps, and content references needed for detection; never raw pointer paths, keystroke logs, mouse histories, clipboard content, or page content for analytics. **[R]**
- **Screen-reader/keyboard limits [F/R]:** screen-reader virtual cursors and some keyboard/AT navigation may not emit DOM scroll events or may move focus without predictable geometry changes. WCAG timing guidance requires users with disabilities to have adequate time and control. Manual Mark read/unread and leave-prompt actions are required accessible alternatives; test with screen readers, keyboard-only, reduced motion, text scaling, and zoom. ([WCAG 2.2 SC 2.2.1])
- **Target WebView verification gap [U]:** MDN documents web platform behavior, but Otium runs in Tauri system WebViews on desktop/mobile. Exact `visibilitychange`, focus/blur, `pagehide`, ResizeObserver, `scrollend`, and background-media behavior must be verified on each target WebView before relying on them; no platform-specific behavior is claimed here.

---

## 3. Reading speed, dwell, and timing evidence

- **Brysbaert (2019) [F]:** meta-analysis of 190 studies (18,573 participants) estimating adult silent English reading at **238 wpm for non-fiction** and **260 wpm for fiction**; most adults fall in **175–300 wpm** (non-fiction) and **200–320 wpm** (fiction). Average oral reading was 183 wpm (77 studies, 5,965 participants). Rates are lower for children, older adults, and second-language readers; the abstract notes word length predicts the non-fiction/fiction difference, rates vary by language, and reliable individual differences exist and are not fully understood. ([Brysbaert 2019])
- **Derived reading-time estimate [R]:** derive word count from the actual sanitized in-app text (not from HTML length; Readability's `length` is characters) and estimate duration from a documented WPM basis (e.g. 238 wpm for English non-fiction, with word-length/language adjustment where known). Store the estimate, WPM basis, and estimator version as derived metadata. Do not invent an estimate for external-only, unavailable, loading, or stub content; mark summary/excerpt estimates as excerpt-level. **[R]**
- **Dwell vs estimate [R]:** normalize actual active visible+focused dwell by estimated duration, and store the ratio as a calibration signal rather than treating it as proof of comprehension. Readers skim, re-read, pause, and read slowly; interaction signals may adjust confidence but are supporting evidence, not correctness proof. **[F/R]**
- **Fit-page confidence bands [R]:** use an absolute glance floor below which leaving stays unread; an ambiguous dwell band where leaving shows the leave prompt; and a confidence threshold above which the page marks read automatically. Candidate shape: `auto_threshold = clamp(f(estimated_read_ms), min, max)` with interaction adjustment; glance floor, scaling function, min, max, and adjustment weights are tuning parameters for validation, not settled numbers. Dwell accrues only after layout settles and while visible+focused. **[R]**
- **End-of-scroll signal [R]:** reaching the end is strong evidence, but a surprisingly fast end compared with the estimate is recorded as a low-confidence signal for validation. Existing canonical finish behavior remains: user-driven end marks read; do not silently keep it unread unless testing shows that is right. **[R]**
- **WCAG framing [F/R]:** WCAG 2.2 SC 2.2.1 requires time limits set by content to be turn-off-able, adjustable, or extendable (with defined exceptions); its Understanding text notes that people with disabilities may need more time to read and that any process triggered without user initiation after a set time is a time limit. Apply this as accessibility guidance: no reader-facing timed deadline, countdown, timer, or waiting gate; duration only selects between automatic state and the non-expiring leave prompt, with manual override always available. ([WCAG 2.2 SC 2.2.1])

---

## 4. Content classes, viewport geometry, and completion rules

### 4.1 Content classes

**[R]** Classify content explicitly from backend/feed data and extraction state; never infer completeness from body length or stub height:

- **In-app text:** actual in-app body available (feed content, feed summary, or extracted content). Completeness is tracked separately: `full_known`, `unknown`, or `excerpt_only`. GReader/FreshRSS compatibility content is `unknown` completeness because the `summary` field may be full or truncated and carries no marker.
- **In-app summary/excerpt only (proposal, pending validation):** known excerpt (`excerpt_only`, e.g. Atom summary without content). Proposal: it is readable in-app but does not auto-fit-read or auto-finish as if the complete article were shown; whether a user-driven scroll starts in progress remains an open question (not settled); manual Mark read/unread works, and **Open original** / **Read in Otium** (extraction also proposed) are the routes to full content.
- **In-app media only:** audio/video-only item; text-length/fit rules do not apply.
- **External only:** no in-app body; the item points to an external article/media/other page. The item's stub height is not reading content.
- **Temporarily unavailable / loading:** metadata exists but body is missing (offline/error) or classification/content is not ready. Loading/unavailable stubs must not trigger fit/scroll/end rules.
- **Extraction status:** separate from content class: `none` / `available` / `fetching` / `extracted` / `failed` per candidate URL. Successful extraction supplies an in-app text body (with `body_source = extracted`), then normal in-app rules apply; failure leaves the prior class.

### 4.2 Geometry classes for in-app text

After layout settles, compute `D = contentScrollHeight - readingViewportHeight` and classify:

- **Fits viewport:** `D <= fit_epsilon` (rounding/subpixel tolerance; tunable). No scroll range provides reading evidence.
- **Short scroll:** `0 < D < readingViewportHeight`.
- **Long scroll:** `D >= readingViewportHeight`.

Recompute after text size, viewport, orientation, font/image load, or content changes; classification is provisional while content/layout is still loading or shifting. Pre-settle dwell and geometry do not decide fit/short/long state.

### 4.3 Start and finish rules

**[R]** Unless marked **Approved (canonical)**, the rules in this section and the matrix in §6.2 are proposals pending OQ-42 validation and are not current canonical behavior.

- **Approved (canonical) — Scrollable text (short or long):** the first user-driven scroll — any actual scroll movement by the reader — immediately moves unread to in progress. There is no start distance threshold or scaling; keyboard and assistive scrolling count as user-driven when they produce scroll movement. Existing canonical finish behavior remains: finish (in progress/unread → read) on user-driven end after settled layout; reaching end in one user gesture starts and finishes in order. Restoring position, anchor jumps, footnote jumps, layout shifts, resize, and programmatic scroll never start or finish.
- **Proposal pending OQ-42 validation (not canonical; conflicts with current content-fits-marks-read) — Fits-viewport text:** fit pages have no scroll, so scroll start/end rules do not apply; the proposed fit-specific flow is:
  - Immediate accidental back/leave before the glance floor stays **unread** with no prompt and no progress.
  - Leaving in the ambiguous dwell band (at or above glance floor, below confidence threshold) shows the **leave prompt** with **Mark as read**, **Mark in progress**, and **Keep unread** (safe default; back/dismiss resolves to Keep unread). The prompt is accessible, non-timing, and one-time for that leave. Choosing Mark in progress creates in-progress state with no scroll offset.
  - Active visible+focused dwell reaching the confidence threshold while layout still fits marks **read** automatically (`auto_fit_dwell`). Manual Mark unread still works and sets the article back to unread.
  - Interaction evidence (selection/copy, footnote/contents, in-article links, media) is a support signal that may adjust confidence; external links follow the proposed external flow.
  - If the page becomes scrollable before a fit decision (late image/font/layout), discard pre-settle fit confidence and apply scrollable rules after settle; fit dwell never auto-reads a page that is actually scrollable.
  - Current canonical behavior (content fitting without scrolling marks read) remains in effect until OQ-42 validation accepts a change.
- **Proposal pending OQ-42 validation (open) — Summary/excerpt only:** proposed no auto-fit-read and no auto-finish at excerpt end; whether the first user-driven scroll starts in progress remains an open question (not settled); full-content reading would use **Open original** or proposed **Read in Otium**; manual state always works.
- **Proposal pending OQ-42 validation — External only:** no fit/scroll/end rules; see §6 matrix and §7 extraction.
- **Proposal pending OQ-42 validation — Media only:** starts on explicit play; finishes only on verified natural end (`ended` reaching duration) or manual Mark as read; never from elapsed time, stub height, background/kill, or unverified stillness.
- **Proposal pending OQ-42 validation — Unavailable/loading:** no automatic state change from stub height, metadata layout, or time; metadata + Retry/Open original; manual state still works.
- **Manual override (canonical; proposed details):** manual Mark read and Mark unread work in every state and content class; Mark unread clears saved progress/position as currently designed. Proposed details: reset session completion signals so old dwell/end data cannot re-finish the item, and cancel pending prompts; Mark read sets `completion_source = manual_read`.

### 4.4 Fit-page in-progress progress indicator (open design question)

When a fit-viewport article is explicitly set to in progress (from the leave prompt or manual flow) it has no scroll distance to compute a progress fraction. The state exists and must behave consistently (e.g. appear in Later → In progress), but the quiet indicator representation is unresolved: omit the progress line, use a non-fractional start marker, or another quiet treatment. No percentage or invented fraction. This is an open design question under OQ-42. **[R]**

---

## 5. Feed content, candidate links, and availability

### 5.1 What feeds provide

- **RSS 2.0 [F]:** item elements are all optional except at least one of `title` or `description`; an item may be a story whose `description` is a synopsis and `link` points to the full story, or complete in itself with the description containing the text. `<comments>` is the URL of the comments page for the item; `<enclosure>` describes an attached media object. ([RSS 2.0 spec])
- **Atom 1.0 [F]:** entries may have `content` (inline text/html/xhtml/MIME or out-of-line `src`, which processors MAY use or MAY ignore), optional `summary` ("short summary, abstract, or excerpt"), and multiple `atom:link` elements. `rel` defaults to `alternate` when absent; registered relations include `alternate`, `related`, `self`, `enclosure`, `via`, and `replies` (IANA registry; `replies` from RFC 4685 identifies a resource with responses to an entry). ([RFC 4287], [RFC 4685], [IANA Link Relations])
- **JSON Feed 1.1 [F]:** item `url` is the permalink; `external_url` points to a page elsewhere, especially for linkblogs (`url` is where the author is talking about a thing; `external_url` is the thing being talked about); `content_html` and/or `content_text` must be present; `summary` is optional plain text; `attachments` may contain multiple resources with required `url`/`mime_type`, optional `title`, `size_in_bytes`, and `duration_in_seconds`; multiple attachments sharing a title are alternate representations of the same thing. The spec says `url` should be the default when opening a page and feed readers may give users a choice for `external_url` on linkblogs. ([JSON Feed 1.1])
- **GReader/FreshRSS compatibility [F]:** FreshRSS compat `stream/contents` returns `summary.content` (the diff/full content truncated at `API_MAX_COMPAT_CONTENT_LENGTH = 500000` characters) rather than the full `content` field, plus `canonical[]`/`alternate[]` URLs and `enclosure[]`, with no `guid` and no completeness/truncation marker. The installed `greader_api` 0.8.0 model merges `content`/`summary` into one content field and exposes `alternate` URLs and enclosures but drops unknown fields such as `canonical`; full content above the compat limit is not reachable through the GReader API. ([GReader and FreshRSS] §4; installed `greader_api` 0.8.0 `models/stream.rs`)

### 5.2 Proposed content and candidate-link model

**[R]** Never assume one URL is the article; never guess completeness from length:

- **Candidate links:** preserve an ordered list of candidates, e.g. `{url, role/kind, rel?, label?, mediaType?, hreflang?, length?, source}` where `source` records feed/backend origin. Preserve original relation semantics: RSS `link` / `comments` / `enclosure`; Atom `atom:link` with `rel` (including `alternate`, `replies`, `enclosure`, `related`, `via`) and type/hreflang/title; JSON Feed `url`, `external_url`, and attachments (with duration); GReader `alternate`/available enclosure/other URLs (mark missing/unknown fields as unknown). Keep article and comments/replies distinct; keep multiple enclosures/translations; label roles in the UI and let the reader choose which to open/extract. A primary article candidate may be a default action where confidence is clear (e.g. Atom `alternate` HTML; JSON Feed `url`), but is not the only link and is not guaranteed to exist.
- **Content availability/completeness:** store availability (`in_app_body` / `in_app_media` / `external_only` / `unavailable` / `loading`), completeness (`full_known` / `excerpt_only` / `unknown`), and body source (`feed_content` / `feed_summary` / `extracted` / none) as separate fields. Unknown completeness stays unknown; a one-line microblog may be complete in-app text, while a long summary may still be an excerpt.
- **Extraction records:** keep extraction separate from original feed content and from reading state: one record per candidate URL (status, selected URL, fetched/final URL, extracted title/text/sanitized HTML, metadata, word count, extractor/sanitizer versions, timestamps, error category). A reader can extract article and comments candidates without overwriting each other; how reading state/progress maps across multiple candidates of one item remains open (§9).
- **Word count/read time:** derive only from actual in-app text; summary/excerpt metadata marks estimate as excerpt-level; external-only/unavailable/loading have no estimate until extracted content arrives.
- **GReader implications:** treat compat content as potentially truncated and completeness-unknown; surface **Read in Otium** and **Open original** without claiming the in-app summary is the complete article.

---

## 6. Reading signals, derived state, and action → state proposal

### 6.1 Signals stored separately from derived state

**[R]** Proposed expanded signal model pending OQ-42 validation (not approved). Persist semantic reading signals separately from derived reading state and heuristic version so fit-dwell thresholds can be recalibrated without losing reader intent or manual overrides. Privacy limits apply to every field: per-user local/backend reading state only; never analytics/telemetry, raw pointer/key logs, clipboard content, or behavioural profiling; used only for resume, ordering, detection, and local validation.

| Group | Proposed fields / notes |
| --- | --- |
| Derived reading state | `reading_state` (`unread` / `in_progress` / `read`); `started_at`; `finished_at`; `completion_source` (`auto_scroll_end`, `auto_fit_dwell`, `manual_read`, `manual_unread`, `external_confirm`, `media_end`); `heuristic_version`; manual override flag/source. Manual actions always win and cancel pending prompts. |
| Open/time/lifecycle | `first_opened_at`, `last_opened_at`, `last_active_at` (wall clock); active visible+focused duration (`active_visible_ms`), visible-unfocused/background duration stored separately; session segments; `last_persisted_at`; interrupted-session marker for unclean close/kill. Durations use a monotonic clock where possible. |
| Position/geometry | resume anchor plus `scroll_depth_px`, `max_scroll_depth_px`, `scrollable_distance_px`, `viewport_height_px`, `content_height_px`, `content_revision`/content hash, `layout_settled_at`, `restored_not_user` flag, `fit_epsilon`/classification at settle. Distinguish user-driven scroll from programmatic/restore/footnote/layout movement. |
| Content/length | content class/availability/completeness/body source; `word_count`, `estimated_read_ms`, WPM basis/estimator version, media duration if present; `dwell_ratio` (derived comparison of active dwell vs estimate); candidate links; extraction state. |
| Interaction flags/counts | user scroll intent, keyboard scroll, selection/copy flags/counts (no text), footnote/contents activation, in-article link activation, external open candidate/kind, media play/pause/ended; aggregate only what is needed; no raw event streams. |
| External handoff/return | `external_opened_at`, selected candidate URL/role, handoff session id, pending-return-confirmation state, prompt shown/resolved time; outside/background elapsed time never counted as active dwell or finish. |
| Persistence | write on meaningful transitions (start, state change, settled position, external handoff) with throttling; flush on `visibilitychange` hidden and `pagehide`; tolerate kill using last persisted state; on resume never credit the unobserved gap as reading time. Never derive finish from kill/background. |

### 6.2 Action → state matrix

Only the scrollable-text start rule (first user-driven scroll) is approved and reflected in canonical docs. Fit-flow changes, external-only/media-only/summary/unavailable handling, extraction, and multiple-candidate behaviors below are proposals pending OQ-42 validation and are not current canonical behavior.

| Content class / event | Reader action or condition | Resulting state | Progress / notes |
| --- | --- | --- | --- |
| Any content | Open reader | Unchanged (existing read stays read) | Record open/first-open and session; classify after content/layout settles; loading/unavailable stubs block fit/end decisions. |
| Programmatic restore / anchor jump / footnote jump / layout shift / resize / font-size change | Any non-user-driven movement | No state change | Recompute geometry after settle; never false start/finish; pre-settle fit dwell discarded. |
| `in_app_text` fits viewport (unread) | Immediate back/leave before glance floor | Unread | Accidental open; no prompt; end session; no progress. |
| Fit viewport (unread) | Leave during ambiguous dwell band | **Leave prompt** | **Mark as read** / **Mark in progress** / **Keep unread** (safe default; back/dismiss keeps unread). Accessible, non-timing, one-time. |
| Fit viewport | Choose Mark as read / Mark in progress / Keep unread | Read / In progress / Unread | Mark in progress sets `started_at`, no scroll offset; progress indicator representation open (§4.4); manual source recorded. |
| Fit viewport (unread) | Active visible+focused dwell reaches confidence threshold, layout still fits | Read | Auto-fit completion; manual Mark unread still works; record dwell vs estimate and interactions. |
| Fit viewport | Interaction evidence (selection/copy/footnote/link/media) | State unchanged unless threshold/action | Support signal may adjust confidence; external link routes external flow; selection/copy alone is not proof. |
| Fit viewport → becomes scrollable | Image/font/layout change before decision | Unchanged, reclassify | Apply scrollable rules after settle; never auto-fit-read from transient fit. |
| `in_app_text` scrollable (short `0 < D < viewport` or long `D >= viewport`) | First user-driven scroll (any actual scroll movement; no distance threshold) | In progress | Keyboard/assistive scrolling counts; save anchor/depth/start timestamp; update resume on settled scroll. |
| Scrollable text (short or long) | User-driven end (settled) | Read | Strong evidence; record dwell vs estimate; end in same gesture applies start then finish; unexpectedly fast end recorded as low-confidence signal, not silently unread. |
| `in_app_summary_only` / excerpt | Fit or scroll on excerpt | Proposed: no auto-fit read; no auto-finish at excerpt end | Proposed: user-driven scroll start in progress is an open question (not settled); manual Mark read works; Open original / Read in Otium (proposal); estimate marked excerpt-level. |
| `temporarily_unavailable` / `loading` | Open/wait/retry | Stay unread/current | Never infer from stub height or metadata layout; metadata + Retry/Open original; manual state works offline; content loading never auto-fit-reads. |
| `external_only` | Open reader | Unread (unless existing state) | No in-app body; stub height ignored; no fit/scroll/end rules. |
| `external_only` | Open original (explicit handoff) | In progress (if unread; read stays read) | Record handoff timestamp/candidate; outside time not counted as dwell; no auto-finish from time. |
| `external_only` | Return to app while reader/session active | Pending quiet one-time confirmation | **Mark as read** / **Keep in progress**; safe default/dismiss keeps in progress; never infer from background/outside time. |
| `external_only` | Confirmation resolved or ignored | Read or In progress | One-time per handoff; ignored/back keeps in progress; a new handoff may prompt once. |
| `external_only` | Process killed/reopened | In progress remains | Never infer finish from kill; whether to show a later confirmation after restart is open (§9). |
| `in_app_media_only` | Explicit play | In progress | No text fit/scroll rules; store media duration if present. |
| `in_app_media_only` | Verified natural end or manual Mark read | Read | Only verified natural end (playback actually reaches duration/`ended`) or manual; if end cannot be verified, no auto-finish. |
| Background / lock / hidden | Any state | Unchanged; active dwell paused | Persist position/signals; gap not reading time; same-session resume only when process alive; no finish inference. |
| Reader leave / navigation | Persist current state | Current state | Unread at top remains unread; in-progress keeps anchor; read stays read. |
| Manual Mark read / Mark unread | Explicit reader action | Read / Unread | Works for every content class/availability; cancels pending prompts; Mark unread clears saved progress/anchor and resets session completion signals. |
| Read in Otium extraction | Reader chooses candidate URL | Content reclassified as in-app text when extracted | Normal in-app matrix; item state unchanged until heuristics/manual; failure falls back to external/open original; multiple candidates keep separate records. |
| Multiple candidate links | Reader picks candidate to open/extract | Choice recorded per action | Preserve article/comments/media/translations; never merge comments into article or assume every link is the article. |

---

## 7. Bringing linked content into the app ("Read in Otium")

### 7.1 Observed extraction capabilities and limits

- **Mozilla Readability [F]:** a standalone version of Firefox Reader View's library, licensed Apache-2.0 (`@mozilla/readability` 0.6.0 verified in npm registry metadata; published 2025-03-03). It operates on a DOM document and modifies it (clone to avoid), returning `title`, `content` HTML, `textContent`, `length` (characters), `excerpt`, `byline`, `dir`, `siteName`, `lang`, `publishedTime`. It does not fetch pages or execute scripts itself; its Node example disables jsdom script execution/remote resource fetching and says to pass the page URL so relative URLs resolve. `isProbablyReaderable` is explicitly "quick-and-dirty" with likely false positives/negatives; default `charThreshold` is 500 characters, so short pages can return nothing. Its security guidance: for untrusted input, strongly recommends a sanitizer such as DOMPurify plus CSP; sanitizing is explicitly not part of Readability. ([Mozilla Readability README], [npm readability metadata])
- **Rust extraction crates [F]:** `dom_smoothie` 0.20.0 (MIT, Rust 1.85; published 2026-11-21; docs: `Readability`, `Config`, `Article`, `Metadata`, `Extracted`, `ParsePolicy`, `is_probably_readable`, `Readability::parse`/`parse_with_policy`/`extract`, errors including `TooManyElements`/`GrabFailed`; README says it closely follows readability.js and accepts HTML plus optional absolute document URL to resolve relative URLs). `readability-rs` 0.5.0 (MIT; published 2024-12-18; Rust port forked from kumabook/readability aiming for Mozilla test-suite compatibility; `extract` over a reader and `Url`). Both are extraction libraries, not fetchers; neither is benchmarked by Otium. ([dom_smoothie docs], [dom_smoothie crate], [readability-rs docs], [readability-rs crate], [crates.io versions metadata])
- **Sanitization and CSP [F]:** `ammonia` 4.2.8 (MIT OR Apache-2.0, Rust 1.85; published 2026-12-28) is a whitelist-based HTML sanitizer built on html5ever, designed to prevent XSS, layout breaking, and clickjacking; it offers `Builder` configuration and `UrlRelative` policies for relative URL handling. Allowing `img`/media elements can still cause remote requests; remote media must be controlled separately. CSP controls which resources a page may load and restricts script/style/etc. origins, providing defense-in-depth alongside sanitization. ([ammonia docs], [ammonia crate], [MDN CSP header], [crates.io versions metadata])
- **Hard limits [F/R]:** a static HTTP fetch plus DOM extraction cannot see JavaScript-rendered content, requires login/cookies or bypasses paywalls/anti-bot challenges, or handle DRM media; some comments pages and non-article pages extract poorly; short pages may fall below extraction thresholds. No paywall, login, or anti-bot bypass is proposed. Extraction failure is normal and must fall back gracefully. **[R]**

### 7.2 Proposed capability shape

**[R]** Proposed capability pending design and OQ-42 validation (not approved). This is a new Backend/app capability that needs its own design before implementation; it is not part of approved Version 0 Backend/Auth behavior.

1. **Explicit reader action only:** offer **Read in Otium** only as a reader-initiated action for chosen HTTP(S) candidate links (especially on link-only/summary-only/unknown-completeness items, and optionally elsewhere). Never fetch linked pages automatically on refresh/open, never prefetch in the background, and never auto-follow in-article links. This aligns with the no-automatic-refresh/no-attention-automation rules.
2. **Candidate choice first:** when an item has multiple candidates (article, comments/replies, alternate/translation, enclosure/media, related/other), present them as labeled choices and fetch only the reader's selected URL. Preserve all candidates; keep article and comments distinct; respect JSON Feed `url` vs `external_url` and Atom/RSS relations.
3. **Fetch in Rust core:** explicit HTTP(S) GET with bounded redirects/timeouts/response size and content-type handling, descriptive user agent, no cookies/credentials for arbitrary sites, no JavaScript execution, no crawling, and no paywall/login bypass. Reject non-HTTP(S) schemes (`file:`, `data:`, `javascript:`). If a future server-side/backend fetch path is introduced, add SSRF/private-network and rate-limit safeguards as part of that design. No third-party tracking/analytics. Respect site rate limits/terms; one explicit request per reader action.
4. **Extract + resolve + sanitize:** parse fetched HTML with a chosen Rust extractor (`dom_smoothie`/`readability-rs`, benchmarked against representative pages; a JS/browser path would need separate sandboxing and is not proposed here). Resolve relative URLs against the final redirected page URL (and document base if applicable). Sanitize output with `ammonia` or equivalent allowlist, stripping scripts, styles, forms, iframes/objects/embeds, event handlers, unsafe URL schemes, and ping/background-style attributes; configure a restrictive CSP for the rendering context (`default-src 'none'`-style) and never execute extracted scripts. Test with `{@html}`/WebView rendering path.
5. **Remote media privacy:** do not load remote images, video, audio, fonts, or iframes from extracted content by default; replace with alt-text placeholders/link or omit, keeping the original link available. Any opt-in image/proxy policy is a separate design decision tied to the privacy promise and existing remote-image open questions; a proxied/opted-in load is never automatic.
6. **Failure fallback and provenance:** if fetch fails, times out, returns a login/challenge/paywall/non-article page, or extraction returns empty/unsafe output, mark extraction `failed` (category only, no raw remote error text) and keep **Open original** / retry available; never replace original feed content or states with garbage. Short pages may need a lower threshold than Readability's default 500 characters, but tune carefully to avoid extracting navigation/footers; record extractor/sanitizer versions and flags.
7. **Cache and classify:** cache sanitized extracted content locally per user with source/final URL, fetched time, extractor/sanitizer versions, word count, and provenance so it works offline and can be discarded/re-fetched explicitly. Successful extraction supplies in-app text and enters the normal in-app reading matrix (no auto read just because extraction succeeded); preserve original summary/body and candidate links. Cache records are per candidate URL, not destructive to the item or other candidates.
8. **No approved UI yet:** placement/copy of **Read in Otium**, candidate picker, loading/failure states, per-candidate progress/state behavior, and whether extraction belongs to the Backend adapter or app core need design and OQ-42 validation. Keep approved Backend/Auth docs unchanged until accepted.

---

## 8. Validation plan for OQ-42

Fit-viewport validation compares the proposed fit flow with the current canonical content-fits-marks-read behavior; the proposal only replaces canonical behavior if OQ-42 accepts it. Canonical journey storyboards J12–J16 cover approved reading-state cases; proposed journey storyboards J17–J20 (marked proposed — pending OQ-42 validation) illustrate the pending proposals below and do not change canonical default rules. See [use cases and journeys](../../use-cases/README.md).

- **Fit viewport:** test microblogs, one-screen essays, images/fonts/layout shifts, text resize, orientation/window resize. Verify immediate accidental back stays unread (no prompt); ambiguous dwell shows leave prompt with **Mark as read / Mark in progress / Keep unread** and safe default; auto-read threshold; layout-change reclassification; manual overrides; fit in-progress appearing consistently without fake progress fraction.
- **Scrollable text (short and long):** verify the first actual user-driven scroll immediately moves unread to in progress with no distance threshold or scaling (touch, wheel, keyboard, scrollbar, assistive scrolling); restores/anchors/footnotes/layout shifts/resize/programmatic scroll never start or finish; user-driven end marks read; fast-end low-confidence recorded.
- **Proposed content classes:** verify external-only, media-only, unavailable/loading, and summary/excerpt items never auto-fit-read from stub height; external **Open original** marks in-progress; return while active shows one-time quiet confirmation (**Mark as read / Keep in progress**); kill/background never finishes; media play starts, verified natural end/manual finishes, unverified end does not; summary scroll-start policy tested.
- **Lifecycle:** background/switch app/lock/kill/restore, hidden timer throttling, `visibilitychange`/`pagehide` flush, interrupted-session resume; verify active time excludes gaps and no false finish/start; verify behavior on each target WebView (desktop/mobile) and with background audio.
- **Accessibility:** keyboard, screen reader, reduced motion, zoom/text scaling, focus return/trapping for leave prompt and external confirmation; prompt has no timing; no timer/percentage/time-pressure copy; manual Mark read/unread and all prompt actions work with assistive tech.
- **Feed/link model:** RSS `link`/`comments`/`enclosure`, Atom multiple links incl. `replies`, JSON Feed `url`/`external_url`/attachments, GReader compat truncated/unknown content; verify candidate labels, no assumption every link is article, and comments/article preserved separately.
- **Read in Otium (if pursued):** representative static articles, short pages, JS-heavy pages, paywalled/login pages, anti-bot/challenge pages, comments pages, image/video-heavy pages; verify no automatic fetch on refresh/open, candidate choice, sanitization/XSS/CSP, relative URL resolution, no remote image/media requests by default, failure fallback, offline cache/provenance, extraction failure categories, and normal heuristics only after extraction; benchmark `dom_smoothie` vs `readability-rs` and threshold tuning.
- **Calibration/privacy:** tune fit-dwell thresholds as versioned parameters; validate using local per-user signals only (no telemetry/analytics); update OQ-42 and then canonical docs/mocks only after outcomes settle rules.

---

## 9. Open questions

1. **Fit in-progress indicator:** what quiet progress indicator (if any) represents in-progress state for a fit-viewport page with no scroll offset? State exists; indicator design undecided.
2. **Fit-dwell thresholds and formula:** initial glance floor, fit confidence function/min/max, interaction adjustment weights, fast-end low-confidence fraction, fit geometry epsilon; calibrate and version. Scroll start has no distance threshold.
3. **Leave prompt details:** final copy, dialog/sheet form, focus/back/keyboard/screen-reader behavior, whether prompt repeats on a later leave, and how backgrounding (non-explicit leave) is treated.
4. **External return confirmation:** exact quiet UI form/copy; active-session definition on desktop/mobile; whether to show any confirmation after kill/reopen (proposal: keep in progress, no stale prompt); repeated handoffs.
5. **Summary/unknown completeness:** whether summary-only items start in progress on scroll; how unknown-completeness GReader content is labelled/presented; whether extracted text from an unknown-completeness item is considered complete enough for auto-finish.
6. **Fit manual/auto interaction:** whether a fit page manually set to in progress auto-finishes on a later dwell or waits for explicit action; whether auto-read threshold applies to previously manually marked unread/in-progress.
7. **Extraction capability:** ownership (Backend adapter vs app core), contract/UI design, fetch security/SSRF policy, extractor benchmark (`dom_smoothie` vs `readability-rs`), sanitizer allowlist/CSP integration, short-page threshold, and cache retention/schema.
8. **Multiple candidate extraction:** default candidate and label design; whether extracted article and comments candidates share item reading state/progress or have separate per-candidate state; how auto-finish behaves per candidate.
9. **Remote media policy:** omit/placeholder vs explicit opt-in/proxy for extracted (and feed) images/media; privacy tradeoffs; relation to existing remote-image question.
10. **Media natural end:** how to verify natural end (including background audio/desktop/mobile WebViews) and fallback when unobservable.
11. **Target WebView behavior [U]:** verify visibility/focus/lifecycle/ResizeObserver/scrollend/persistence behavior on each target Tauri WebView before implementation.
12. **Reading estimate presentation:** whether/when estimated reading time derived with the 238/260 wpm evidence is shown as quiet metadata on cards/reader; keep separate metadata, never timers/countdowns/percentages/pressure.

---

## 10. Sources

All web sources fetched/re-checked 2026-12-30; repo sources are local files at this commit.

- Brysbaert, M. (2019). *How many words do we read per minute? A review and meta-analysis of reading rate.* Journal of Memory and Language 109, 104047. DOI: https://doi.org/10.1016/j.jml.2019.104047 ; abstract/metadata: https://biblio.ugent.be/publication/8647789
- MDN, *Page Visibility API*: https://developer.mozilla.org/en-US/docs/Web/API/Page_Visibility_API
- MDN, *Document: visibilitychange event*: https://developer.mozilla.org/en-US/docs/Web/API/Document/visibilitychange_event
- MDN, *Window: pagehide event*: https://developer.mozilla.org/en-US/docs/Web/API/Window/pagehide_event
- MDN, *Window: beforeunload event*: https://developer.mozilla.org/en-US/docs/Web/API/Window/beforeunload_event
- MDN, *Window: unload event*: https://developer.mozilla.org/en-US/docs/Web/API/Window/unload_event
- MDN, *Window: blur event*: https://developer.mozilla.org/en-US/docs/Web/API/Window/blur_event
- MDN, *Window: focus event*: https://developer.mozilla.org/en-US/docs/Web/API/Window/focus_event
- MDN, *Intersection Observer API*: https://developer.mozilla.org/en-US/docs/Web/API/Intersection_Observer_API
- MDN, *ResizeObserver*: https://developer.mozilla.org/en-US/docs/Web/API/ResizeObserver
- MDN, *Document: scrollend event*: https://developer.mozilla.org/en-US/docs/Web/API/Document/scrollend_event
- MDN, *Content-Security-Policy header*: https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy
- W3C WAI, *Understanding SC 2.2.1: Timing Adjustable (Level A)*: https://www.w3.org/WAI/WCAG22/Understanding/timing-adjustable.html
- RSS Advisory Board, *RSS 2.0 Specification* (2.0.11, 2009): https://www.rssboard.org/rss-specification
- IETF RFC 4287, *The Atom Syndication Format*: https://www.rfc-editor.org/rfc/rfc4287.html
- IETF RFC 4685, *Atom Threading Extensions* (`replies` relation): https://www.rfc-editor.org/rfc/rfc4685.html
- IANA, *Link Relations* registry (last updated 2026-06-12): https://www.iana.org/assignments/link-relations/link-relations.xhtml
- JSON Feed 1.1: https://jsonfeed.org/version/1.1
- Mozilla Readability README: https://github.com/mozilla/readability/blob/main/README.md ; `@mozilla/readability` npm registry metadata: https://registry.npmjs.org/@mozilla/readability
- `dom_smoothie` 0.20.0 docs: https://docs.rs/dom_smoothie/latest/dom_smoothie/ ; crate metadata: https://docs.rs/crate/dom_smoothie/latest ; README: https://github.com/niklak/dom_smoothie
- `readability-rs` 0.5.0 docs: https://docs.rs/readability-rs/latest/readability/ ; crate metadata: https://docs.rs/crate/readability-rs/latest ; README: https://github.com/quambene/readability-rs
- `ammonia` 4.2.8 docs: https://docs.rs/ammonia/latest/ammonia/ ; crate metadata: https://docs.rs/crate/ammonia/latest ; README: https://github.com/rust-ammonia/ammonia
- crates.io API versions metadata (verified 2026-12-30): https://crates.io/api/v1/crates/dom_smoothie/versions ; https://crates.io/api/v1/crates/readability-rs/versions ; https://crates.io/api/v1/crates/ammonia/versions
- Local repo research: [Feed standards and identity](../../foundations/technical/research/feed-standards-and-identity.md) §4.8/§7.2; [GReader and FreshRSS](../../foundations/technical/research/greader-and-freshrss.md) §4; installed `greader_api` 0.8.0 model source (`src/models/stream.rs`) in Cargo registry.
