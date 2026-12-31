# Experience research and evidence

Sources, implications, and separation of observed evidence from proposals for triage, onboarding, accessibility, reading state, and external content. Canonical behavior lives in the experience docs ([interaction spec](../interaction-spec.md), [screen specs](../screen-specs.md), [onboarding](../onboarding.md), [content controls](../content-controls.md)); proposals and pending validation are flagged. Product and UX evidence lives in [product and UX research](../../ethos/research.md), visual research in [visual research](../../foundations/visual/research.md), and technical research in [technical research](../../foundations/technical/research/README.md). Detailed reading-state and extraction report: [Reading state and external content](reading-state-and-external-content.md). All URLs used across sections are consolidated at [Source links](#source-links).

## Triage, content controls, tags, and gestures

**Sources:** Pong & Malacria 2019 swipe-revealed widgets discoverability (moderate-strong); Li 2017 NN/g contextual swipe (guidance); WCAG 2.5.1 pointer gestures (normative); Hsu et al. 2020 feed control discoverability (strong, Facebook-specific); Storms et al. 2022 transparency/control; Vaccaro et al. 2018 placebo control settings (strong caution); Jo et al. 2023/2024 read-it-later (qualitative); Kim & Rieh 2011 tags (45 interviews); Strohmaier 2012 tagging; Kyriakou 2020 OpenTag bias/subjectivity; Bergman 2021; Feeder 2020 filters (37.6% positive/12.3% most important); Choi & Chandrasekharan 2025 (small preprint).

**Observed:** swipe actions unevenly discovered (moderate knowledge; discovery via exploration 42.6%/accidental 15.9%). Swipe conventions skew destructive; warns state-dependent/nonstandard meanings, unexpected positive actions, accidental loss; Otium right-swipe Read later + left Dismiss/Restore needs testing esp. with Star visible. WCAG/Apple require alternatives for important/path gestures. Controls often not found/understood: ~half no better than chance recognising feed settings; 94% changed one when shown; transparency without control frustrates, control without transparency impact unclear. Controls can create placebo satisfaction/self-blame (satisfaction rose even random; users blamed selves when expectations failed); cap applying only refresh/restore Source not Feed risks feeling ineffective. Read-it-later deliberate save model; retrieval difficulty/need multiple nav strategies; accidental open removing from Feed conflates unseen/deferred; bookmarks finding supports visible saving not unread-as-proxy. First X untested; default Everything may recreate firehose given news volume; per-feed defaults may work better; caps interact with deferred (deferred excluded not capped; capped unread/in-progress still Source view + Later In progress if started). Tags confusing without provenance (users unsure purpose/assume automatic; disagreement categorising; algorithmic tags subjective/biased; same-name-same-concept unsupported). Dismiss not archive to all (email archives searchable in context; hiding from Source/Later/Favourites may surprise/feel delete-like; recovery means scrolling Dismissed). Cards/excerpts/Dismiss-without-open fits news checking; menu-not-inbox metaphor untested.

**Implications:** explicit Later + three reading states + quiet resume (test OQ-42); visible buttons/menus for every swipe; test mapping/accidental triggers; surface active controls in context (e.g., quiet note when First X limiting) + test discoverability; tags deferred; Post-Version 0 research-first provenance/correction/bias/cross-feed; test Dismiss expectations/recovery incl. future Dismissed search/context; restored lists keep a fixed 32px sliver (about an excerpt line) of the previous card above the saved top card as position context (Otium proposal, test on device); First X/default Everything remain open questions.

## Onboarding, help, and refresh accessibility

**Sources:** WCAG 2.2 (contrast, visual presentation, non-text contrast, text spacing, keyboard, pointer gestures, dragging, status messages, pause/stop/hide, animation interaction — normative); W3C COGA design guide (patterns 4.9.1/4.8.4/4.8.5); Apple HIG accessibility/gestures/progress indicators; Android swipe-to-refresh guidance (overflow Refresh alternative required); NN/g Kendrick 2020 mobile onboarding (measured study 70 users/4 apps), Laubheimer 2023 tutorials vs contextual help, Harley 2014 overlays, Nielsen 1998 active user/2006 progressive disclosure/2011 mobile usability, Loranger 2017 back-to-top; Wroblewski 2012 pull-to-refresh; UI-Patterns.

**Observed:** skip onboarding where possible, avoid feature decks, use contextual pull help: measured similar task success tutorials vs skipped (91% vs 94%, n.s.), tutorial slower perceived ease (SEQ 4.92 vs 5.49) and no time benefit; active-user paradox explains skipping. Contextual help works when dismissible/recallable; brief optional explained content customisation can fit, not visual customisation. Prior S-18 carried too much (confirmation + 3-row hint + content-limit question + 2 actions) and Welcome duplicated hint as principle strip → remove duplicates/move help to cards. Refresh core not secondary: pull-to-refresh no visual affordance; swiping less discoverable; progressive disclosure doesn't justify hiding frequent action; Android requires overflow Refresh alternative. Pull-only risks WCAG 2.5.7/2.1.1 keyboard; keyboard shortcut alone insufficient for 2.5.7. Platform expects auto-refresh (Apple HIG), raising discoverability/feedback stakes. Silent completion undefined without status (WCAG 4.1.3 requires refreshing/zero-result/errors programmatically determinable). Pull-to-refresh not automatically calm (casino pattern); calm only finite/predictable/unranked. Refresh scope ambiguous on non-arrival lists (Feed/Source where items arrive, not Favourites/Later/Dismissed). Relative publication labels refresh from the device clock at each minute boundary while visible and catch up on visibility/focus return, with timers paused while hidden; this is presentation only and never fetches feed content (MDN Page Visibility reports hidden pages throttle timers). Back-to-top guidance: use on long pages (more than ~4 screens), lower-right placement, descriptive text label "Back to Top" rather than icon-only (arrow ambiguity), show after scrolling deep and indicating upward intent, keep stationary once visible, and never auto-scroll content. Platform/OS hidden shortcuts are not known to most users. Pull-to-refresh can conflict with horizontal card swipes and native overscroll, so arm only from the top on vertical downward intent and keep a visible Refresh control.

**Implications:** simplified onboarding specified (no principle strip; S-18 confirmation/Start reading/Add another; hint once first populated list + recallable Help S-22); refresh visible Feed/Source + top-of-list pull on touch + `r` + status; long lists get a labelled floating Back to top after scrolling about three screens and keep it stationary until near top (title stays a heading; no icon-only ambiguity; earlier than NN/g's ~4-screen guidance, around two swipes on a phone, and the three-screen depth threshold avoids virtualized scroll-anchoring noise from upward-intent detection); test Skip wording and hint noticed; test refresh placement/status/trust and pull conflict with horizontal card swipes; keep transient action feedback distinct from freshness cue.

## Reading state, duration signals, and external content

**Sources:** [Reading state and external content](reading-state-and-external-content.md) and its primary sources: Brysbaert 2019 meta-analysis; MDN Page Visibility API, visibilitychange/pagehide/beforeunload/unload/focus/blur, IntersectionObserver, ResizeObserver, scrollend, and CSP header; WCAG 2.2 SC 2.2.1; RSS 2.0; RFC 4287, RFC 4685, and IANA link relations; JSON Feed 1.1; Mozilla Readability README; `dom_smoothie` 0.20.0, `readability-rs` 0.5.0, and `ammonia` 4.2.8 docs/metadata; local feed-standards and GReader/FreshRSS research; installed `greader_api` 0.8.0 source; OQ-42.

**Observed:** Browser lifecycle signals are partial: `visibilitychange` to hidden is the last reliably observable event, `beforeunload`/`pagehide` are unreliable especially on mobile, `unload` blocks bfcache, and no event is guaranteed on kill; `focus`/`blur` do not equal visibility. IntersectionObserver reports geometry thresholds (pixel-exact overlap unavailable), ResizeObserver reports box changes before paint and can loop, `scrollend` signals completed scrolling but also fires for programmatic scrolls. Brysbaert (2019), 190 studies/18,573 participants, estimates adult silent English reading at 238 wpm non-fiction and 260 wpm fiction (most 175–300/200–320), lower for children, older adults, second-language readers, varying by language and word length. Feed formats do not guarantee completeness or a single article link: RSS `description` may be full or synopsis with separate `link`/`comments`/`enclosure`; Atom has optional content/summary and multiple links with IANA relations including `replies`; JSON Feed has permalink `url`, linkblog `external_url`, and multiple attachments; FreshRSS GReader compat exposes a 500,000-character-truncated `summary` with no completeness marker and `greader_api` 0.8.0 drops fields such as `canonical`. Mozilla Readability extracts from a DOM but does not fetch, execute JavaScript, or sanitize untrusted input; its README recommends a sanitizer plus CSP, warns `isProbablyReaderable` is quick-and-dirty, and defaults to a 500-character threshold. `dom_smoothie` 0.20.0 (MIT, Rust 1.85), `readability-rs` 0.5.0 (MIT), and `ammonia` 4.2.8 (MIT/Apache-2.0, Rust 1.85) exist as Rust extraction/sanitization options, not benchmarked by Otium. WCAG 2.2 SC 2.2.1 treats user-untriggered timed changes as time limits and requires controls; JS-rendered, login/paywalled, anti-bot, and non-article pages limit extraction.

**Implications:** **Approved and reflected in canonical docs:** scrollable text (short or long) starts in progress on the first user-driven scroll — any actual scroll movement by the reader, no distance threshold or scaling — with keyboard/assistive scrolling counted and non-user-driven movement (restore, anchor/footnote jumps, layout shifts, resize, programmatic scroll) never starting or finishing; canonical finish-on-end and content-fits behavior remain. **Proposals pending OQ-42 validation (not approved; current canonical content-fits-marks-read remains until validation):** fit-viewport flow change, non-body/stub/external/media/summary handling, expanded semantic reading-signal model, and explicit **Read in Otium** extraction with candidate-link preservation; see [OQ-42](../../decisions.md#oq-42--reading-start-and-finish-detection-calibration-important-validation) for the full proposals, open questions, and data basis, and [the report](reading-state-and-external-content.md) for evidence and implementation details. Reading-state data stays per-user for reading state/resume/ordering/detection only, never telemetry/analytics/raw pointer or key logs/clipboard content/profiling, and no user-facing timers/percentages/time pressure. Derive read-time estimates from sanitized text with cited WPM, never for stubs/external content; extraction research covers sanitization/CSP, relative URL resolution, no automatic remote media loads, failure fallback, and cache/provenance. OQ-42 remains open for validation; fit in-progress indicator with no scroll offset is an open design question.

## Open research questions

1. Reading-start/finish calibration across lengths/images/footnotes/assistive scrolling (OQ-42)?
2. Word count/read time on cards help decisions without pressure? Test density/format/hideability?
3. Outline/footnote interactions long articles without clutter/position loss?

## Source links

- https://doi.org/10.1145/3343055.3359713
- https://www.nngroup.com/articles/contextual-swipe/
- https://www.w3.org/WAI/WCAG22/Understanding/pointer-gestures
- https://doi.org/10.1145/3313831.3376583
- https://doi.org/10.1145/3555130
- https://doi.org/10.1145/3173574.3173590
- https://doi.org/10.1145/3544549.3585858
- https://doi.org/10.1080/10447318.2024.2402119
- https://doi.org/10.1145/1978942.1979039
- https://pmc.ncbi.nlm.nih.gov/articles/PMC3587461/
- https://www.humancomputation.com/2020/assets/2020/wip_demos/HCOMP_2020_paper_76.pdf
- https://arxiv.org/abs/2509.19615
- https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
- https://www.w3.org/WAI/WCAG22/Understanding/visual-presentation.html
- https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
- https://www.w3.org/WAI/WCAG22/Understanding/text-spacing.html
- https://www.w3.org/WAI/WCAG22/Understanding/keyboard.html
- https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements
- https://www.w3.org/WAI/WCAG22/Understanding/status-messages
- https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html
- https://www.w3.org/TR/coga-usable/design_guide.html
- https://developer.apple.com/design/human-interface-guidelines/accessibility
- https://developer.apple.com/design/human-interface-guidelines/gestures
- https://developer.apple.com/design/human-interface-guidelines/progress-indicators
- https://developer.android.com/develop/ui/views/touch-and-input/swipe/add-swipe-interface
- https://www.nngroup.com/articles/mobile-app-onboarding/
- https://www.nngroup.com/articles/onboarding-tutorials/
- https://www.nngroup.com/articles/mobile-instructional-overlay/
- https://www.nngroup.com/articles/active-user/
- https://www.nngroup.com/articles/progressive-disclosure/
- https://www.nngroup.com/articles/mobile-usability-2nd-study/
- https://www.nngroup.com/articles/back-to-top/
- https://www.lukew.com/ff/1643/mobile-design-details-pull-to-refresh
- https://doi.org/10.1016/j.jml.2019.104047
- https://biblio.ugent.be/publication/8647789
- https://developer.mozilla.org/en-US/docs/Web/API/Page_Visibility_API
- https://developer.mozilla.org/en-US/docs/Web/API/Document/visibilitychange_event
- https://developer.mozilla.org/en-US/docs/Web/API/Window/pagehide_event
- https://developer.mozilla.org/en-US/docs/Web/API/Window/beforeunload_event
- https://developer.mozilla.org/en-US/docs/Web/API/Window/unload_event
- https://developer.mozilla.org/en-US/docs/Web/API/Window/blur_event
- https://developer.mozilla.org/en-US/docs/Web/API/Window/focus_event
- https://developer.mozilla.org/en-US/docs/Web/API/Intersection_Observer_API
- https://developer.mozilla.org/en-US/docs/Web/API/ResizeObserver
- https://developer.mozilla.org/en-US/docs/Web/API/Document/scrollend_event
- https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy
- https://www.w3.org/WAI/WCAG22/Understanding/timing-adjustable.html
- https://www.rssboard.org/rss-specification
- https://www.rfc-editor.org/rfc/rfc4287.html
- https://www.rfc-editor.org/rfc/rfc4685.html
- https://www.iana.org/assignments/link-relations/link-relations.xhtml
- https://jsonfeed.org/version/1.1
- https://github.com/mozilla/readability/blob/main/README.md
- https://registry.npmjs.org/@mozilla/readability
- https://docs.rs/dom_smoothie/latest/dom_smoothie/
- https://docs.rs/crate/dom_smoothie/latest
- https://github.com/niklak/dom_smoothie
- https://docs.rs/readability-rs/latest/readability/
- https://docs.rs/crate/readability-rs/latest
- https://github.com/quambene/readability-rs
- https://docs.rs/ammonia/latest/ammonia/
- https://docs.rs/crate/ammonia/latest
- https://github.com/rust-ammonia/ammonia
- https://crates.io/api/v1/crates/dom_smoothie/versions
- https://crates.io/api/v1/crates/readability-rs/versions
- https://crates.io/api/v1/crates/ammonia/versions
