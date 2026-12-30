# Research and references

All UX, visual, and technical choices must be grounded in real research/verified evidence. This records sources, implications, and separation of observed evidence vs proposals. Design docs stay stack-agnostic; implementation-stack sources are recorded here as evidence for technical decisions. Contradictions with proposals are raised/discussed. All URLs used across sections are consolidated at [Source links](#source-links).

## Detailed implementation research notes

Detailed cited reports for implementation architecture (RSS API landscape, FreshRSS/GReader, feed standards, reading state and external content, local storage, HTTP wire contract, credential storage/device unlock, domain contract, and Rust deadlock prevention) live in [research/](research/README.md). They record evidence and proposals, not approved design direction; review decisions taken after the research are noted there and supersede report proposals where they conflict.

## Evidence quality and limits

Evidence levels used: **Normative/platform** (WCAG 2.2, COGA, Apple HIG, Material); **peer-reviewed empirical** (quality varies; some small/lab/abstract-only); **HCI/UX guidance** (NN/g, Baymard; recurring findings, not controlled); **vendor/self-selected RSS surveys** (Feeder; relevant but tech-skewed); **essays/community** (Dynomight, Lobsters, The Verge; framing not proof); **our proposals** (design choices, not findings).

Direct RSS research is thin/old/self-selected; stronger evidence is adjacent (email overload, news avoidance, notifications, social attention), not proof of effects in Otium. No user testing of Otium yet: no unread counts, no notifications, explicit Later + three-state reading, manual-only refresh, Dismiss as distinct state, deferred tags remain unvalidated with real readers.

## Calm feed-reader principles

**Sources:** Dynomight *Why people don't use RSS readers*; Lobsters *Feed readers have design issues*.

**Observed:** (1) unread counts create phantom obligation/dread; replace with calm state (last publication time, subtle visited styling; NetNewsWire dots/“what was published today”); (2) flat firehose lets prolific source dominate; propose per-subscribed-blog last N posts sorted by last publication + calm menu; (3) curate without homework — optional easy curation/levels (show everything/latest N/triage/quiet/bookmark-only) avoid obligation; (4) multiple views/tradeoffs, no single magic design; (5) transparent lightweight rules: easy create/visible/preview/edit; behaviour suggestions better than mandatory rule authoring; (6) podcast analogy: no unread counts, triage/queues/per-show rules; blogs skimmable and should be as pleasant; (7) details matter: search, remembered position, working footnotes, share-to-subscribe, speed, tables/equations, typography (some deferred in Otium).

**Implications:** no counts anywhere; subtle read styling + Read marker; calm newest-first Feed with First X + Include controls and future levels; Dismiss distinct durable state; explicit Later queue; three reading states + quiet progress/resume; defer tags/auto-tagging; minimal skippable onboarding with one hint; Source view/Dismissed recovery transparency.

## Feed-reader adoption and user behaviour

**Sources:** Reuters Digital News Report 2025 (~100k, 48 markets; strong news avoidance, not RSS); Pew Email Newsletters 2026 (US survey; adjacent); Costera Meijer & Groot Kormelink 2015 & Groot Kormelink 2018 (qualitative; checking/skimming); Feeder State of RSS 2020 (>800 self-selected, 82% male, tech-skewed; low-moderate) and Q4 2026 telemetry (descriptive); The Verge Google Reader history (journalistic); Tarhini & Scott 2015 (small student survey); Yahoo/Ipsos 2005 (very dated); email studies Mark/Voida/Cardello 2012, Whittaker & Sidner 1996, Dabbish et al. 2005/2006, Grevet 2014, Hanrahan 2016; Bergman 2021 bookmarks (50 participants); Guess et al. 2023 chronological-vs-algorithmic experiment (strong for Facebook/Instagram, not feeds); YouGov 2026 preference poll.

**Observed:** Overload mainstream: Reuters 40% sometimes/often avoid news (29% 2017); avoiders cite negative mood 39%/worn out by volume 31%; 79% never get/disabled news alerts. Pew: 62% US newsletter readers don't read most issues; 71% read fewer than five → low-volume alert-free reading. Skimming normal: checking/snacking/scanning/monitoring; not clicking ≠ disinterest; 30 considerations behind click → cards/excerpts/Dismiss-without-open fit. Email triage beyond binary read/unread: inboxes as reminders/tasks, meanings for keep/archive/delete; high unread counts (not inbox size) accompany overwhelm; volume linked to overload; notifications more than counts drive attention. RSS niche/adoption scarce: 2005 ~12% aware/4% knowingly use; students 21% (Lebanon)/36% (UK) ever used; Google Reader peaked >30M still shut; "RSS renaissance" mostly vendor/blog/GitHub evidence, not representative. Existing RSS users value what Otium removes: Feeder 2020 67.5% positive keeping unread count/28.5% most important; notifications 44% positive/19% most important; real-time 54% positive; sample self-selected/old, best direct evidence; Otium may attract lapsed/casual while losing incumbents. Privacy leading RSS motivation: 69% positive; 36% most important (ahead unlimited sources 35%/folders 29%) → make visible. Discovery/feed health barriers: casual users put off finding sites; 61% value following sites without RSS; 9.5% followed feeds broken (Q4 2026); new follows include YouTube 5.1%/newsletters 4.6%; Reddit ended public RSS Nov 2026 → URL entry only first release, OPML Post-Version 0 if ever; curated feeds/health/quality later. Feed volume varies enormously: median news ~129 posts/week/89.7% daily; food ~2.2/week; comics ~1.0 → caps/Source view fit variance; First X untested. Two user types in history: completionists (Google Reader) vs scroll-until-catch-eye; Otium targets latter. Sharing was proven discovery loop (Google Reader sharing/Twitter as RSS reader); no sharing is defensible scope but removes loop. Power-user quality valuable for retention: search, full text, offline, remembered position, footnotes/tables, speed (some deferred). Hidden bookmark queues rarely retrieved (Bergman: 16% bookmarked targets retrieved via bookmarks, 4% menu) → visible Later queue. Algorithmic-vs-chronological unsettled: Guess found chronological reduced time/increased political/untrustworthy exposure; YouGov under-30s 43% vs 31% and heavy users 44% vs 38% favour algorithmic; mostly social, no-ranking is value choice.

**Implications:** calm/alert-free/skimmable is motivated but RSS audience/business tradeoff unproven; keep no-count/no-notification choices accepting audience cost; make privacy explicit quietly; URL-only discovery Version 0, OPML/curated/health/quality Post-Version 0; social/shared discovery non-goals (external share later); test First X, Dismiss/Later/reading model.

## Counts, notifications, refresh, and attention

**Sources:** Bartoli & Benedetto 2022 (N=1009 experiment; badge salience); Wiradhany et al. 2024 (mixed badge interference); Kushlev & Dunn 2015; Kushlev/Proulx/Dunn 2016 (N=221 field); Stothart et al. 2015 (lab attention); Pielot et al. 2014 (15 users; low-moderate); Fitz et al. 2019 (n=237 randomised; batching); Dekker et al. 2024/25 (preregistered RCT N=205 notifications-off); Oulasvirta 2012; Mark 2008; Ghibellini & Meier 2025 meta-analysis (59 publications; Zeigarnik/Ovsiankina); Monge Roffarello 2023 attention-capture review & 2025 heuristics; Clark & Zack 2023 reward variability; Feeder 2020; Apple HIG notifications/tab bars; Material 3 badges; NN/g indicators/notifications; WCAG 2.2.2/4.1.3.

**Observed:** badges attract attention (one badge on one of 15 icons sharply raised first-click share; platform treats badges as critical/unread attention claims). Badge harm mixed/no direct numeric unread-count feed-reader study; no evidence counts worse than dots. Notifications impair sustained attention even unchecked; alerts linked to inattention/hyperactivity; volume correlated stress; batching 3×/day improved attention/mood/stress. Removing notifications not automatically calming: notifications-off RCT changed neither checking nor screen time; reduced perceived habit strength but increased FOMO; no-alert group more anxious/unlocked no less (communication phones, not reader). Quick-access feeds reinforce checking habits; interruptions raise stress/time pressure. Unfinished-task resumption supported (meta-analysis: no memory advantage but reliable tendency to resume) → stable restore supports resumption without urgency. Attention-capture patterns include "casino pull-to-refresh"/infinite scroll; heuristics support agency/informed usage/customisation; manual refresh not calm if variable/slot-like feedback. No freshness cue creates trust question (stale? refresh worked?); informed usage argues honest feedback; transient result addresses without ambient cue. Platform norms lean badges/auto-refresh; Otium departs deliberately.

**Implications:** no-count/no-notification value choices with audience cost acknowledged; manual-only refresh plus visible control/shortcut/status; calm predictable announced feedback, no playful/slot refresh; test transient "Up to date" enough trust without ambient cue; avoid wellbeing overclaims; measure felt pressure/awareness/trust/return.

## Triage, content controls, tags, and gestures

**Sources:** Pong & Malacria 2019 swipe-revealed widgets discoverability (moderate-strong); Li 2017 NN/g contextual swipe (guidance); WCAG 2.5.1 pointer gestures (normative); Hsu et al. 2020 feed control discoverability (strong, Facebook-specific); Storms et al. 2022 transparency/control; Vaccaro et al. 2018 placebo control settings (strong caution); Jo et al. 2023/2024 read-it-later (qualitative); Kim & Rieh 2011 tags (45 interviews); Strohmaier 2012 tagging; Kyriakou 2020 OpenTag bias/subjectivity; Bergman 2021; Feeder 2020 filters (37.6% positive/12.3% most important); Choi & Chandrasekharan 2025 (small preprint).

**Observed:** swipe actions unevenly discovered (moderate knowledge; discovery via exploration 42.6%/accidental 15.9%). Swipe conventions skew destructive; warns state-dependent/nonstandard meanings, unexpected positive actions, accidental loss; Otium right-swipe Read later + left Dismiss/Restore needs testing esp. with Star visible. WCAG/Apple require alternatives for important/path gestures. Controls often not found/understood: ~half no better than chance recognising feed settings; 94% changed one when shown; transparency without control frustrates, control without transparency impact unclear. Controls can create placebo satisfaction/self-blame (satisfaction rose even random; users blamed selves when expectations failed); cap applying only refresh/restore Source not Feed risks feeling ineffective. Read-it-later deliberate save model; retrieval difficulty/need multiple nav strategies; accidental open removing from Feed conflates unseen/deferred; bookmarks finding supports visible saving not unread-as-proxy. First X untested; default Everything may recreate firehose given news volume; per-feed defaults may work better; caps interact with deferred (deferred excluded not capped; capped unread/in-progress still Source view + Later In progress if started). Tags confusing without provenance (users unsure purpose/assume automatic; disagreement categorising; algorithmic tags subjective/biased; same-name-same-concept unsupported). Dismiss not archive to all (email archives searchable in context; hiding from Source/Later/Favourites may surprise/feel delete-like; recovery means scrolling Dismissed). Cards/excerpts/Dismiss-without-open fits news checking; menu-not-inbox metaphor untested.

**Implications:** explicit Later + three reading states + quiet resume (test OQ-42); visible buttons/menus for every swipe; test mapping/accidental triggers; surface active controls in context (e.g., quiet note when First X limiting) + test discoverability; tags deferred; Post-Version 0 research-first provenance/correction/bias/cross-feed; test Dismiss expectations/recovery incl. future Dismissed search/context; First X/default Everything remain open questions.

## Onboarding, help, and refresh accessibility

**Sources:** WCAG 2.2 (contrast, visual presentation, non-text contrast, text spacing, keyboard, pointer gestures, dragging, status messages, pause/stop/hide, animation interaction — normative); W3C COGA design guide (patterns 4.9.1/4.8.4/4.8.5); Apple HIG accessibility/gestures/progress indicators; Android swipe-to-refresh guidance (overflow Refresh alternative required); NN/g Kendrick 2020 mobile onboarding (measured study 70 users/4 apps), Laubheimer 2023 tutorials vs contextual help, Harley 2014 overlays, Nielsen 1998 active user/2006 progressive disclosure/2011 mobile usability; Wroblewski 2012 pull-to-refresh; UI-Patterns.

**Observed:** skip onboarding where possible, avoid feature decks, use contextual pull help: measured similar task success tutorials vs skipped (91% vs 94%, n.s.), tutorial slower perceived ease (SEQ 4.92 vs 5.49) and no time benefit; active-user paradox explains skipping. Contextual help works when dismissible/recallable; brief optional explained content customisation can fit, not visual customisation. Prior S-18 carried too much (confirmation + 3-row hint + content-limit question + 2 actions) and Welcome duplicated hint as principle strip → remove duplicates/move help to cards. Refresh core not secondary: pull-to-refresh no visual affordance; swiping less discoverable; progressive disclosure doesn't justify hiding frequent action; Android requires overflow Refresh alternative. Pull-only risks WCAG 2.5.7/2.1.1 keyboard; keyboard shortcut alone insufficient for 2.5.7. Platform expects auto-refresh (Apple HIG), raising discoverability/feedback stakes. Silent completion undefined without status (WCAG 4.1.3 requires refreshing/zero-result/errors programmatically determinable). Pull-to-refresh not automatically calm (casino pattern); calm only finite/predictable/unranked. Refresh scope ambiguous on non-arrival lists (Feed/Source where items arrive, not Favourites/Later/Dismissed).

**Implications:** simplified onboarding specified (no principle strip; S-18 confirmation/Start reading/Add another; hint once first populated list + recallable Help S-22); refresh visible Feed/Source + pull optional + `r` + status; test Skip wording and hint noticed; test refresh placement/status/trust; keep transient action feedback distinct from freshness cue.

## Visual system: colour, themes, typography, and motion

**Sources:** Valdez & Mehrabian 1994 (lab; saturation/brightness strong, hue weak); Wilms & Oberfeld 2018; Jonauskaite & Mohr 2025 review (132 articles/42,266 participants; emotion associations); Reinecke 2013 (548 participants/450 sites; complexity/colorfulness first impressions); Reinecke & Gajos 2014 (2.4M ratings cross-cultural); Rello & Bigham 2017 (341 participants backgrounds); Piepenbrock 2013/2014, Dobres 2017, Palmen 2023 (459 participants; polarity/evidence); Arditi & Cho 2005 (no serif rate difference); Minakata & Beier 2022 (serif × stroke contrast); NordiCHI 2016 light-weight eye tracking; Aleman 2018 (n=7; emerging); Chang 2015 (strong evening eReader light/sleep, not dark/warm UI test); NN/g Budiu 2020 dark mode/Laubheimer animation duration/Nielsen serif/NN/g Skeleton Screens 101; Baymard line length; Apple HIG dark mode; Material dark theme/motion; Spectrum motion; Ge 2024 animation fluency; Ding & Kyung 2025 wait animations; Schaeffer & Blyth-Hill 1993 (AIC BPG Annual 12; CIELAB D65 10° of aged/stained paper samples); Stephens et al. 2007 (AIC BPG Annual 26; 40 naturally aged European papers 1477–1793, yellowness index).

**Observed:** low chroma/low complexity support calm: saturation strongest arousal driver/negative pleasantness (Arousal=−.31B+.60S; Pleasure=.69B+.22S); saturated colours high-arousal; low visual complexity/colorfulness predicted better first impressions → monochrome chrome, sparse accents, max one accented element/screen, restrained cards. Warm backgrounds help reading (peach/orange/yellow better than cool), but warm=calm not established: yellow/orange associated positive high-arousal, blue/green positive low-arousal, grey negative low-arousal, black negative high-arousal; low chroma/light tone does calm work; warmth is brand/comfort choice keep subtle. Aged paper is a light warm ivory, not brown: measured samples give L*≈94–96, b*≈8–12 (Whatman 1956 aged L*95.15 a*−0.20 b*9.88 ≈ #F9F0DE; stained L*94.41 a*−0.05 b*11.88 ≈ #F9EED8; Whatman #1 stained L*94.90 a*0.60 b*7.81 ≈ #F8EFE1; Kenaf aged L*89.72 a*1.87 b*10.35 ≈ #EEE0CE); 40 naturally aged 15th–18th-century European papers split into light specimens YI 9.2–18.1 and dark specimens YI 16.7–38.6. Higher yellowness/darker samples drift toward tan/brown and should not carry light surfaces. Monochrome preference not universal (varies gender/education/culture) — defensible default not objectively best. Dark mode not performance-equal: positive polarity (dark text/light) outperforms for acuity/proofreading across ages, especially small text; some low-vision cloudy-media users do better dark; subjective dark comfort; longer-term benefits weak; don't claim sleep/myopia benefits. Pure black/white avoidance is convention not universal (Material dark grey; iOS black base/lighter surfaces); avoiding pure black/white reduces halation/glare not mandatory. Serif-vs-sans inconclusive: no rate difference; Nielsen no clear speed advantage; Minakata stroke-contrast-dependent; light/ultralight weights reduce legibility/cognitive load esp. dark (NordiCHI); measure/leading/contrast/alignment carry readability. Motion: ~100–150ms micro, ~180–240ms standard, ~300–400ms large, exits shorter; decelerate in/accelerate out; interruptible; <~500ms; large sheet ~400ms; moderate-speed wait animations perceived shorter than none/slow/fast (wait context); banning bounce/overshoot brand choice; ambient loops/scroll-jack attention-capture (WCAG 2.3.3/reduced motion). Contrast/spacing floors: AA 4.5:1 normal/3:1 large-UI; muted/read states meet computed contrast not low opacity; WCAG 1.4.12 spacing overrides (line-height 1.5/paragraph 2em/letter .12em/word .16em) without clipping; accents need chroma caps/contrast checks. Dark mode separately: off-white on warm charcoal, no thin weights, desaturated accents, tone elevation; test low-vision/astigmatism speed/comprehension not preference. Don't animate restored content; animate changes not cached content on resume.

**Implications:** warm low-chroma direction with measured chroma/lightness + AA contrast both themes; warmth brand not calm claim; light theme anchored to measured aged-paper samples as a light tint near white (field L*≈98, between near-white Whatman #1 aged and aged Whatman 1956 samples), with near-white raised surfaces, soft surfaces/lines from the same samples, AA contrast checked (not beige/brown); dark mode separate test speed/comprehension/Increase Contrast/no thin reading weights; choose typeface by mobile reading test not category; motion tiers above + reduced-motion parity; test accent hues contrast/calm or rely on non-colour cues.

**Skeleton motion decision (unvalidated):** VIS-19 initially forbade pulsing skeletons outright; direct skeleton-specific evidence is limited. Moderate-speed wait animations have been found to reduce perceived waiting time compared with static/blank feedback (Ding & Kyung 2025), while NN/g notes animated skeletons can signal activity but also distract or cause accessibility problems, and WCAG 2.2.2 requires pause/stop/hide for automatically moving content lasting more than five seconds alongside other content. The current corpus therefore allows one slow, low-contrast skeleton opacity pulse (no shimmer), stops it under reduced motion, and keeps the rule provisional until tested for calm and perceived loading.

## Reading surfaces and ebook-reader patterns

**Sources:** Librera features/modes/changelog; KOReader user guide; Amazon Kindle notes/highlights export + customization; COR Reading Themes CHI 2024 (hundreds of readers; strong for few presets Compact/Open/Relaxed, not endless sliders alone); dyslexia readable text 2015 (larger text/char spacing improved speed with/without dyslexia); EBSCO eBook accessibility guide (text size/spacing/OpenDyslexic/TTS highlighting); IDEAL dyslexia ebook reader ASSETS 2012 (moderate/old; customization).

**Observed:** ebook readers treat reading as long-form surface with durable personal state: position sync (Librera/KOReader/Kindle), optional progress display omitting pressure (Kindle None), typography/spacing/width, reading modes, notes/highlights/bookmarks, dictionary/translation, TTS highlighting, TOC/footnote nav. Typography/accessibility: Librera font/background/theme/CSS/day-night/tap zones/many modes; KOReader deep typography (margins/line spacing/fonts/hyphenation); research supports few well-designed presets + accessible spacing/larger text, not only infinite sliders; Kindle OpenDyslexic/font/colour/margin/layout. Annotations/export mature knowledge features; social/popular highlights/rainbow categories add pressure/noise. Reading modes: Librera scroll/book/musician auto-scroll; KOReader progress stats/speed estimates; auto-scroll/RSVP conflict calm non-automated stance; stats can create guilt/goals. Kindle Time to Read/time-left optional; many value length before starting; same info can cause avoidance ("83 min — close"); word count/read time quiet metadata user-requested not proven calm default. TTS/read-aloud with speed/highlighting supported; dyslexia/accessibility research supports TTS alternative; background playback/media controls need non-notification care. Link-only feeds: many RSS items title+link+commentary not full article; omit word count/read time when no content.

**Implications:** Reading settings Account live preview/presets/type/spacing/width/accessible option/progress visibility/configurable immersive tap; word count/read time quiet metadata only, never countdown/time-left/goals/streaks/stats, omit for link-only/truncated; add outline/Contents + footnote handling; keep highlights/notes export + search later (user deferred); no stats/streaks/goals/auto-scroll/RSVP/popular highlights; link-only future.

## Reading state, duration signals, and external content

**Sources:** [Reading state and external content](research/reading-state-and-external-content.md) and its primary sources: Brysbaert 2019 meta-analysis; MDN Page Visibility API, visibilitychange/pagehide/beforeunload/unload/focus/blur, IntersectionObserver, ResizeObserver, scrollend, and CSP header; WCAG 2.2 SC 2.2.1; RSS 2.0; RFC 4287, RFC 4685, and IANA link relations; JSON Feed 1.1; Mozilla Readability README; `dom_smoothie` 0.20.0, `readability-rs` 0.5.0, and `ammonia` 4.2.8 docs/metadata; local feed-standards and GReader/FreshRSS research; installed `greader_api` 0.8.0 source; OQ-42.

**Observed:** Browser lifecycle signals are partial: `visibilitychange` to hidden is the last reliably observable event, `beforeunload`/`pagehide` are unreliable especially on mobile, `unload` blocks bfcache, and no event is guaranteed on kill; `focus`/`blur` do not equal visibility. IntersectionObserver reports geometry thresholds (pixel-exact overlap unavailable), ResizeObserver reports box changes before paint and can loop, `scrollend` signals completed scrolling but also fires for programmatic scrolls. Brysbaert (2019), 190 studies/18,573 participants, estimates adult silent English reading at 238 wpm non-fiction and 260 wpm fiction (most 175–300/200–320), lower for children, older adults, second-language readers, varying by language and word length. Feed formats do not guarantee completeness or a single article link: RSS `description` may be full or synopsis with separate `link`/`comments`/`enclosure`; Atom has optional content/summary and multiple links with IANA relations including `replies`; JSON Feed has permalink `url`, linkblog `external_url`, and multiple attachments; FreshRSS GReader compat exposes a 500,000-character-truncated `summary` with no completeness marker and `greader_api` 0.8.0 drops fields such as `canonical`. Mozilla Readability extracts from a DOM but does not fetch, execute JavaScript, or sanitize untrusted input; its README recommends a sanitizer plus CSP, warns `isProbablyReaderable` is quick-and-dirty, and defaults to a 500-character threshold. `dom_smoothie` 0.20.0 (MIT, Rust 1.85), `readability-rs` 0.5.0 (MIT), and `ammonia` 4.2.8 (MIT/Apache-2.0, Rust 1.85) exist as Rust extraction/sanitization options, not benchmarked by Otium. WCAG 2.2 SC 2.2.1 treats user-untriggered timed changes as time limits and requires controls; JS-rendered, login/paywalled, anti-bot, and non-article pages limit extraction.

**Implications:** **Approved and reflected in canonical docs:** scrollable text (short or long) starts in progress on the first user-driven scroll — any actual scroll movement by the reader, no distance threshold or scaling — and keyboard/assistive scrolling counts as user scroll, while non-user-driven movement (restore, anchor/footnote jumps, layout shifts, resize, programmatic scroll) never starts or finishes; existing canonical finish-on-end and content-fits behavior remain. **Proposals pending OQ-42 validation (not approved; current canonical content-fits-marks-read remains until validation):** fit-viewport flow change (accidental back unread; ambiguous dwell leave prompt with Mark as read/Mark in progress/Keep unread safe default; above fit confidence threshold auto-read); non-body/stub/external/media/summary handling (never auto-fit-read from stub height; external Open original enters in progress and active-session return shows one-time quiet Mark as read/Keep in progress confirmation, never finish from outside time/kill; media starts on play and finishes only on verified natural end/manual; summary scroll-start open); expanded local semantic reading-signal model stored separately from derived state and heuristic version; candidate-link preservation and **Read in Otium** explicit extraction capability needing its own design, never automatic fetch on refresh/open, no paywall/login bypass. Privacy limits: per-user reading state only, no telemetry/analytics/raw pointer or key logs/clipboard content/profiling, no timers/percentages/time pressure. Derive read-time estimates from sanitized text with cited WPM, never for stubs/external content. Extraction research covers sanitization/CSP, relative URL resolution, no automatic remote media loads, failure fallback, and cache/provenance. OQ-42 remains open for validation; fit in-progress indicator with no scroll offset is an open design question.

## Backend authentication and FreshRSS access modes

**Sources:** FreshRSS Admin manual *Access control* (form, HTTP, external/reverse-proxy, OIDC, no authentication); FreshRSS User manual *Mobile access* (API access + per-user API password); FreshRSS Developer manual *Google Reader compatible API implementation* (client login with username + API password); FreshRSS source `p/api/greader.php`, `p/api/.htaccess`, and `Docker/FreshRSS.Apache.conf`; local FreshRSS 1.31.0 Docker prototype observation.

**Observed:** FreshRSS offers three access-control modes: Form authentication (standard HTML form), HTTP Authentication (web-server credentials; reverse proxies can pass `REMOTE_USER`/`Remote-User`/`X-WebAuth-User`, and OIDC runs through HTTP authentication with a trusted proxy), and No Authentication (available but unsafe if the server is reachable). Mobile/native clients use FreshRSS's API access: the user enables API access and sets an API password in Profile; clients sign in with API address, username, and API password, separate from the main password.

**Implications:** connect to a reader by service representation and server address (representations map many-to-one to backend kinds; Version 0 exposes FreshRSS over GReader); sign-in is backend-directed with three UI modes — redirect (SSO/OIDC/reverse proxy), credentials (backend- or representation-defined fields, typically username/password or API password, with supplied labels/help), and none (no sign-in step). GReader Version 0 reader access maps to GReader API-password credentials through the approved [Auth](foundations/technical/design/auth.md) doc regardless of server web access-control mode; FreshRSS works through its standard GReader API; FreshRSS extension-only behavior including SSO/redirect remains Post-Version 0 (unimplemented), and redirect is a first-class option for the future fully self-hosted backend. Future backends use the same approved behavior and may offer multiple options per deployment. No SSO-only or passwordless assumption; account creation and password reset stay with the backend.

**FreshRSS API auth finding (prototype):** FreshRSS authenticates Google Reader API requests only through `Authorization: GoogleLogin auth=<user>/<hash>`, where the hash derives from the per-user API password (`p/api/.htaccess` maps that header to `REMOTE_USER`; the Docker reference config applies HTTP/OIDC auth to `p/i`, not the API directory). In a local FreshRSS 1.31.0 Docker check, a valid web form-login session cookie received `401` on `/api/greader.php/reader/api/0/user-info`; `ClientLogin` with the API password succeeded; a no-auth instance also returned `401` on that API without API auth.

**Implication:** FreshRSS web access-control mode (form, HTTP/OIDC, or none) does not by itself authorize reader API data; the API password remains required for API access. The approved [Auth](foundations/technical/design/auth.md) doc therefore uses GReader API-password credentials for Version 0 reader access regardless of web access mode; plain FreshRSS works through the standard GReader API. FreshRSS-specific behavior, including SSO/redirect, becomes extension-only (Post-Version 0, unimplemented) and migration is deferred; redirect remains a first-class option for the future fully self-hosted backend.

## Other self-hosted RSS backends and auth patterns

**Sources:** Miniflux API Reference, Configuration, and How-To's; Tiny Tiny RSS API Reference, Authentication and Authorization, and Global Configuration; CommaFeed README, configuration reference, and API-key authentication source; Nextcloud News API v1-3 and Nextcloud Authentication manual; Yarr documentation.

**Observed:** Miniflux's REST API accepts per-application API keys in `X-Auth-Token` (preferred) or HTTP Basic username/password; configuration supports OAuth2 (Google or generic OIDC), reverse-proxy header authentication (`AUTH_PROXY_HEADER` with trusted proxy networks), and WebAuthn/passkeys; `DISABLE_LOCAL_AUTH` hides the password form and rejects password authentication in the API Basic path, requiring API keys or another method. Tiny Tiny RSS has a stateful API: `login` returns a `session_id`, later JSON POST calls carry `sid`, explicit `logout`/`isLoggedIn` methods exist, API access can be enabled/disabled per user, and session cookie lifetime is configurable; bundled auth plugins are `auth_internal` (database, default) and `auth_remote` (external/remote identity, disabled by default). CommaFeed supports local accounts with encrypted cookie sessions (the cookie encryption key is random per startup unless configured, so sessions are invalidated on restart otherwise), OIDC login, and API keys generated/revoked from the authenticated profile; its API-key authentication mechanism applies `apiKey` query-parameter authentication to GET requests, while its Google Reader mechanism uses the API key as a token; unauthenticated server information reports whether OIDC is enabled. Nextcloud News is stateless per its API docs: clients send HTTP Basic username/password on every request (SSL strongly recommended), while Nextcloud owns accounts and authentication and documents app passwords for client login. Yarr documents Basic auth for remote access on a single-binary self-hosted app; its documentation does not describe a multi-user account model.

**Implications:** the Auth contract must treat credentials as ordered backend-defined fields (including token-only API keys/app passwords), keep session material opaque (cookie jars, session IDs, static credentials, or tokens), allow multiple or changeable auth options, support backend/IdP browser handoffs and redirect exchanges, distinguish session expiry from authorization/API-disabled failures, and report remote sign-out as ended/not supported/failed while always clearing local material. Existing servers are research input to check contract flexibility; they are not additional approved backend variants or planned adapters.

## GReader client library adoption

**Sources:** `greader_api` 0.8.0 crate metadata/README/source; NewsFlash repository; crate license and package dependencies.

**Observed:** `greader_api` 0.8.0 is a GPL-3.0-or-later Rust Google Reader API implementation used by NewsFlash, listing FreshRSS, FeedHQ, Inoreader, and The Old Reader as supported servers. It provides login/auth helpers, subscriptions, stream/items, tags, preferences, and OPML; uses async `reqwest` 0.13 with caller-supplied TLS-enabled client; does not enable a TLS backend itself; MSRV 1.88. Its `GReaderApi` embeds `AuthData::Google` with username/password/auth token/post token and automatically retries rejected requests through a stored-credential relogin. Its API surface also exposes unread-count helpers/models.

**Implications:** adopt `greader_api` for the GReader backend, switch the repository license to GPL-3.0-or-later, keep Auth as a mandatory app-facing boundary, and wrap the library in a private GReader session runtime: auth provider is the only component that logs in/validates/clears sessions; Backend adapter gets a data-only capability; runtime stores a token-only client after login so expiry maps to session expiry instead of silent re-authentication. Adapt the Auth/Backend traits and Tauri commands to async, and never call or surface unread-count helpers.

## Rust deadlock prevention and Surelock

**Sources:** Brooklyn Zelenka *Surelock*; `surelock` 0.3.1 docs.rs; Coffman, Elphick, and Shoshani *System Deadlocks* (1971, via Wikipedia deadlock-prevention summary); *How HappyLock Works* and `happylock` crate; detailed report in [research/concurrency-deadlock-prevention.md](research/concurrency-deadlock-prevention.md).

**Observed:** Deadlock requires all four Coffman conditions simultaneously (mutual exclusion, hold-and-wait, no preemption, circular wait); preventing any one prevents deadlocks. Surelock prevents circular wait among its own locks with `LockSet` (same-level locks sorted by a monotonic `LockId`) and `Level<N>`/`LockAfter` type bounds with a move-only `MutexKey` for incremental cross-level acquisition; it supports sync and async locks (`AsyncMutex` with per-task `async_key::run`). Its docs state it only prevents lock-order deadlocks among Surelock locks and cannot see joins, channels, `Condvar`, barriers, or other libraries' locks; mixing sync and async worlds can still deadlock (on `std`, taking an async lock while holding a sync guard panics), and the crate is pre-release. The Auth implementation currently has one `tokio` mutex in the Tauri layer (held across provider/network awaits; serializes all auth commands) and one short-lived `std` mutex in the GReader runtime (map insert/remove/clone only, never held across an await), nested one way only; the coordinator and provider hold no locks, so no circular wait exists. Holding the global auth mutex across network calls blocks other auth commands (including `auth_get_snapshot`) until the request times out — contention, not deadlock.

**Implications:** do not adopt Surelock in Auth now; it solves a lock-ordering problem the code does not have and does not fix the contention issue. Re-evaluate when Auth/runtime state has two or more locks acquired in one path, conflicting lock orders, or dynamic multi-lock acquisition (or async tasks sharing multiple locks across awaits); prefer a single-owner task/message passing before adding lock-ordering machinery. If adopted later, convert every lock participating in an ordering to Surelock or keep non-Surelock locks outside paths that wait on Surelock locks. The held-across-network-await contention should be handled separately when it matters (narrow lock scope or single-owner task).

## GReader-compatible service landscape

**Sources:** [GReader-compatible services research](research/greader-compatible-services.md) and its cited server/service docs and client source: FreshRSS, Miniflux, CommaFeed, Stringer, Fusion, RSSMonster, FeedHQ, Ebi Furai, FeedFerret, Konpeito, Near-RSS, TT-RSS FreshAPI, Inoreader, The Old Reader, BazQux, Birchfeed, Castor Feed, Feedmesh, Lion Reader; client evidence from RSS Guard, Read You, Fluent Reader, Newsboat, `greader_api`, and `google-reader-api-tests`.

**Observed:** GReader-compatible servers are a family of overlapping subsets, not one wire contract. Base paths, credential models (API password, integration password, API key, app password, account password, OAuth Bearer), token/CSRF rules, endpoint coverage, feed/item ID forms, pagination, timestamp/cutoff units, mutation limits, folders/labels, content fields, error shapes, and unknown-route behavior vary materially. Some servers return `200 []` for unknown routes or default unknown streams to the reading list; several require profile-specific IDs or timestamp units. Real clients encode server identity explicitly (separate FreshRSS/Inoreader/The Old Reader/etc. service types or settings).

**Implications:** GReader needs a shared transport/normalization core plus an explicit per-service behavior profile. App/core resolves a service representation to backend kind + profile and passes the profile (not the reader-facing service id) to the provider. Profiles carry base path, auth/token policy, ID/stream conventions, timestamp units, endpoint support/limits, and server-specific streams; optional read-only probing is only for safe feature discovery. Version 0 keeps only the FreshRSS-over-GReader profile until other profiles are implemented and tested.

## Auth and HTTP wire contract

**Sources:** FreshRSS Developer manual *Writing extensions* (extension controllers, hooks, and API endpoint support); FreshRSS source `p/api/misc.php` (extension API endpoint); OpenAPI Specification 3.2.1 (latest).

**Observed:** FreshRSS extensions can register controllers and hooks, and can expose an extension-owned API endpoint through the `ApiMisc` hook. `p/api/misc.php` serves `/api/misc.php/<Extension>/...` (or `?ext=`) only when FreshRSS API access and that extension are enabled; it loads system configuration and invokes the extension hook without authenticating the user automatically. OpenAPI is a language-agnostic interface description for HTTP APIs, covering operations, schemas, and HTTP security schemes.

**Implications:** keep authentication in the separate Auth docs rather than tying it to an HTTP API or data contract: auth varies independently by backend/deployment and may offer more than one method, and local or plain-FreshRSS auth is not necessarily HTTP API auth. Otium's own HTTP backend wire contract is OpenAPI-compatible and describes wire operations/security schemes only; it does not define the app's auth flow. A FreshRSS extension serving an Otium HTTP backend must enforce FreshRSS access-control itself and validate every access mode; this remains a risk to prototype before relying on it.

## Product landscape patterns

User-facing observations, not technology choices.

### FreshRSS (current server context)
Labels/tags, filter actions (auto mark read/favourite/label), user queries, categories, feed visibility/priority, OPML import/export, extensive per-feed settings, "Phantom Obligation" hide unread badges (1.30). Implication: readers expect power/control; make common path calm/beautiful while advanced feed options reachable via progressive disclosure (Add feed → More options); FreshRSS tags/labels unexposed in the initial design.

### Capy Reader
Selectable unread badges (exact count/simple dot/hide), per-feed badge visibility, labels/editing. Implication: count-free display is proven desire; Otium goes further no counts anywhere while keeping quiet state/progress.

### FeedFlow
Cross-platform simple timeline; Appearance hide unread counts; swipes mark read/unread/bookmark/open browser; read-later via bookmarks; blocked words; minimal chronological feed. Implication: hiding counts/swipes understood; gestures need visible alternatives/onboarding; Dismiss/Read later/Favourites/progress must be distinguishable from generic bookmark pile.

### Readwise Reader
Separates Feed/Library with triage (Inbox/Later/Archive/Shortlist); new items triaged. Implication: triage valuable but counted inbox/mandatory queue adds obligation; Otium explicit Dismiss (only Dismissed), Read later (explicit Later Read later + In progress), Favourites shelf, three reading states quiet resume; no counted inbox.

### Miniflux
Minimalist mobile PWA; OPML import, categories/bookmarks, rule-based filtering block/keep by title/URL/content/author/tags/date globally/per feed, full-text extraction, keyboard shortcuts, optional gestures. Implication: power users value content rules/concise UI; roadmap faceted per-feed rules with preview/transparency (Tier 2); first release simple manual controls.

### Feedly
Mute/keyword filters remove unwanted topics; popular. Implication: demand exists but automatic filtering opaque; rules visible/previewable/editable/opt-in, nothing auto-dismissed without explicit setup.

### Feed reader extensions and community patterns (observed product behaviors)
In-context filtering from article (author/title/keyword/tag) into per-feed rules recurring desire; existing "hide" typically means mark as read not separate hidden state. Automatic tagging incoming (rules/LLM/embedding) emerging; often per-feed/tag-only/limited cross-feed management. Calm UI tweaks/compact themes/tag sidebars popular but incremental; none reimagines core reading/triage. Implication: distinct Dismiss/Later/reading model addresses gaps; tags/auto-tagging deferred pending research-backed presentation/editing.

## Settled value choices

Deliberate choices, not empirical claims; canonical rules live in the design docs and requirements.

| Choice | What research says | What Otium does |
| --- | --- | --- |
| No unread counts | Many RSS users value counts (Feeder self-selected); no direct harm evidence; badge evidence mixed; dots vs numbers untested; audience cost | No counts anywhere; test awareness/pressure |
| No notifications | Interruptions/unpredictable alerts cost attention; batching helps; notification-off trials mixed/FOMO | No notifications; no wellbeing-cure claim |
| Manual-only refresh | User-initiated fits autonomy (COGA); platforms expect auto-refresh; pull-only risks WCAG; hiddenness | No auto-refresh; visible Refresh/`r`/status, optional pull |
| Read later & reading progress | Deliberate save model useful; hidden queues rarely retrieved; progress/resume valued; exact model untested | Explicit Later + three states + quiet resume; OQ-42 validation |
| Warm low-chroma visuals | Low chroma/complexity calm; warm backgrounds help reading; warm hues high-arousal; monochrome preference varies | Warm low-chroma; warmth=comfort/brand; verify contrast/dark |
| Word count & read time | Utility metadata; estimates can pressure; no direct Otium test | Quiet card/Reader metadata; no countdown/time-left/stats; user-requested |
| Reading settings | Research supports presets + accessible spacing/font + progress visibility | Account Reading settings live preview/presets/accessible options/progress/immersive |
| Automatic tags | Tags confuse; algorithmic tags subjective/biased; cross-feed coherence unsupported | Removed from Version 0; Post-Version 0 research-first |

## Synthesis: what we adopt, adapt, and reject

| Pattern | Decision |
| --- | --- |
| No unread counts | Adopt fully as value choice — no counts anywhere, subtle read state; acknowledge audience cost; test pressure/awareness |
| Flat river of all posts | Adapt — newest-first Feed, user-chosen First X + source inclusion, Source view |
| Last N per source / hybrid | Adapt — First X control default All, per-source presets, Source view escape |
| Subscription levels/batching | Later direction — Tier 3 after first-release controls validated |
| Triage/archive | Adapt — explicit Dismiss durable distinct state, Dismissed recoverable, read later explicit Later queue, three-state reading quiet resume, no counted inbox |
| Starred/Favourites | Adopt — explicit library independent of reading/progress/later/dismiss; Favourites page |
| Filter rules | Adopt as transparent future tier — faceted builder, preview, suggestions, opt-in |
| Automatic tagging | Defer — removed from Version 0; Post-Version 0 research-first |
| Onboarding tours/feature promos | Reject — minimal/skippable value-first; no Welcome principle strip; one hint first populated list; Help recallable |
| Unread badges/dots with counts | Reject counts; quiet read style per card only |
| Visual customisation during onboarding | Reject — later settings if needed |
| Counted inbox / mandatory read-later queue | Reject — no unread counts; Later optional explicit not mandatory |

## Technical ethos and engineering practice

**Sources:** "The Grug Brained Developer" (grugbrain.dev; practitioner essay, not empirical research).

**Observed:** complexity as the primary enemy; saying no; waiting for natural cut points before abstracting; Chesterton's fence; pragmatic testing between unit and end-to-end (integration tests at stable cut points, a small curated end-to-end suite, regression test before bug fix); profiling real workloads before optimising; caller-first layered APIs.

**Implications:** adopted as engineering direction in [Technical ethos](foundations/technical/ethos.md); it is philosophy, not proof, so concrete architecture and technical choices still need evidence.

## Implementation stack and tooling

**Sources:** Tauri *What is Tauri?* and *Develop*; Svelte *bind:*, *transition:*, and *svelte/motion* (`prefersReducedMotion`); SvelteKit *Project structure*, *Routing*, *Static site generation*, and *Single-page apps*; npm package metadata (`typescript@7.1.2`, `svelte-check@4.8.2`, `@sveltejs/ts-content-mapper@0.2.2`, `@sveltejs/acorn-typescript@1.0.13`, `acorn@8.19.2`, `@typescript-eslint/parser@8.78.0`); Oxc *Oxlint*, *Type-aware linting*, *Configuration*, *Compatibility*, and *JS plugins*; the maintainer's rust-book Cargo manifests (`[lints.rust] warnings = "deny"`, `[lints.clippy] pedantic = "deny"`).

**Observed:** Tauri describes small binaries for desktop and mobile using each system's native webview, supporting any frontend that compiles to HTML/JavaScript/CSS plus backend logic in Rust, Swift, or Kotlin. Tauri APIs only work inside the Tauri app window, so once used the frontend cannot also run as a normal browser app without a bridge. SvelteKit documents `adapter-static` with a fallback page and `ssr = false` for single-page apps, explicitly noting wrapping in a mobile app as a use case. TypeScript 7.1.2 ships native platform binaries; svelte-check 4.8.2 supports TypeScript 7.1 with `@sveltejs/ts-content-mapper` configured through `contentMappers`; `@typescript-eslint/parser@8.78.0` has a TypeScript peer range of `>=4.8.4 <6.1.0`; Oxlint supports type-aware rules through `tsrs` (TypeScript 7.1 port) and lints Svelte script blocks without template linting. Oxlint's JS plugins are alpha and do not yet support custom file formats or parsers such as Svelte; `@sveltejs/acorn-typescript` parses TypeScript with Acorn (used by Svelte itself). The rust-book manifests deny compiler warnings and Clippy pedantic; Clippy's `all` group is its recommended default set.

**Implications:** choose Tauri 2 with a Rust core, SvelteKit 3 as a static client-only SPA, Svelte 5, and TypeScript 7.1 or newer (minimum 7.1; currently 7.1.2). Keep Tauri as a thin shell; keep components props-only; the reader is a native desktop/mobile app, not a PWA/web target for Version 0. Use Oxlint with `tsrs` rather than ESLint/typescript-eslint while its parser peer range excludes TypeScript 7.1; use svelte-check with the content mapper, `tsc --noEmit`, Prettier, and pnpm overrides so TypeScript 7.1 or newer is installed and older versions are rejected. Run the repo-local blank-line convention check alongside Oxlint using Acorn + `@sveltejs/acorn-typescript`, since Oxlint has no built-in statement-spacing rule and its JS plugins do not cover Svelte. Disable Oxlint's `import/max-dependencies` rule: composed blocks legitimately import multiple design-system primitives and feedback components, and a hard import count penalizes composition rather than complexity. Copy rust-book lints to the Cargo workspace and deny Clippy `all` + `pedantic`. The stack choice is settled; verify Tauri + SvelteKit static fallback startup/reload behavior and FreshRSS auth transports during implementation before app screens.

## Android build and signing

**Sources:** Tauri 2 *Android Code Signing*; `@tauri-apps/cli@2.13.1` `tauri android build --help`; `rustls-platform-verifier` 0.7.1 docs *Android* and *Gradle setup*; rustls Maven archive `org.rustls:rustls-platform-verifier` metadata.

**Observed:** Tauri's Android build generates release APKs by default, with `--debug`, `--target` (`aarch64`, `armv7`, `i686`, `x86_64`), `--apk`, `--aab`, and `--split-per-abi` options; `--ci` skips prompts. Tauri documents release signing through `src-tauri/gen/android/keystore.properties` (`keyAlias`, `password`, `storeFile`) and a Gradle `signingConfigs` `release` configuration, keeping keystore material out of source control and writing the properties file from CI secrets. `rustls-platform-verifier` requires its JVM support AAR at the version matching `rustls-platform-verifier-android` in `Cargo.lock`, the ProGuard keep rule for `org.rustls.platformverifier.**`, and `init_with_env` before any TLS verification; its documented Gradle setup resolves the version from the lockfile with a Gradle `ValueSource` and uses the published Maven archive.

**Implications:** keep the Android Gradle project checked in, resolve the rustls verifier version from `Cargo.lock` through the documented `ValueSource` and Maven archive, and initialize the platform verifier once in `MainActivity`. Build debug APKs for `aarch64` and `x86_64`, and release APKs for `aarch64`; use the documented `keystore.properties` signing config so release builds are signed when the file exists and unsigned locally otherwise. CI builds the debug APK on changes that can affect it and offers a manual signed release build using repository secrets; the APK artifact is a test distribution path, not a store publishing pipeline.

## Design tokens and design-system tooling

**Sources:** Design Tokens Community Group *Design Tokens Format Module 2025.10*, *Color Module 2025.10*, and *Resolver Module 2025.10* (Final Community Group Reports, 28 October 2025); W3C Design Tokens Community Group announcement; `@storybook/html` npm package and Storybook docs (Web components/HTML frameworks); Pattern Lab repository and site; Fractal repository; Penpot `.penpot` file format docs and Git integration feature request #10943; Tokens Studio remote storage docs; tailwindlabs *prettier-plugin-tailwindcss* README and `prettier-plugin-tailwindcss@0.8.1` (MIT).

**Observed:** DTCG 2025.10 is the first stable version of the vendor-neutral design-token format: JSON token files with `$type`/`$value`/`$description`, aliases; supported color spaces include sRGB, HSL, OKLCH and others, with an optional 6-digit `hex` fallback; the Resolver module models contextual values (such as light/dark themes) with sets, modifiers, and resolution order. Token compilers and tooling exist around the format (for example Style Dictionary). Plain HTML has no native component/include mechanism; component workbenches for HTML/CSS (Storybook for HTML and similar) require Node and a build/dev server. Pattern Lab is archived and no longer actively maintained (May 2026); Fractal's repository is archived. Design tools are not git-native for UI designs: Penpot exports a ZIP + JSON `.penpot` file, but its community notes git cannot produce meaningful diffs/merges for it, and a Git integration feature request is open. Tokens Studio can sync token JSON with Git providers, with Git sync on paid plans. `prettier-plugin-tailwindcss` 0.8.1 requires Prettier 3, resolves Tailwind v4 classes from `tailwindStylesheet` relative to its config, supports function-call class sorting through `tailwindFunctions`, must load last, and explicitly supports `prettier-plugin-svelte`.

**Implications:** document Otium tokens in DTCG 2025.10 format using HSL colour components (matching the mock styles, no hex fallback) and the Resolver module for light/dark themes; keep the design corpus canonical and drive implementation from approved designs, never the reverse. Adopt no design-system workbench or token build pipeline yet: the corpus stays static, mocks stay openable from disk, and token-pipeline/viewer options for the current Vite/Svelte app are tracked in OQ-43. Use `prettier-plugin-tailwindcss` after `prettier-plugin-svelte` with `src/app.css` and `cn`/`cva` configured so class order matches the app theme.

## Iconography

**Sources:** Iconify *Iconify for Tailwind CSS 4* docs and `@iconify/tailwind4@1.2.3` (MIT); Iconify *Phosphor* icon set and `@iconify-json/ph@1.2.2` (MIT); git history of `docs/foundations/visual/components/mocks.html`.

**Observed:** The original mock sprite icons first appeared in commit `7c18f4b` with no source or license note. Exact path comparison of that sprite against Feather, Heroicons, Lucide, Phosphor, Remix Icon, and Tabler icon sets found no matches. Iconify's Tailwind CSS 4 plugin generates CSS mask utilities for the icons referenced in source, so icons inherit `currentColor` and need no runtime network request. The app and static mock sprites now use Phosphor artwork, including filled variants for active/selected states.

**Implications:** Use `@iconify/tailwind4` with Phosphor (`ph`) for app icons, keeping logical app icon names in one local map. Phosphor supplies outline and fill variants for active/selected states and is MIT licensed. Static mocks embed the same Phosphor glyphs as inline SVG symbols so the design references and app share one icon family.

## Client gestures and utilities

**Sources:** `svelte-gestures@5.2.2` README, repository, types, and package source (MIT, zero runtime dependencies, ~3 KB gzipped); `@use-gesture/vanilla@10.3.1` docs and metadata (MIT, vanilla API documented as experimental); `lodash-es@4.18.1` metadata (MIT, ES modules); `es-toolkit@1.54.0` metadata/documentation (MIT, tree-shakable).

**Observed:** `svelte-gestures` 5.2.2 targets Svelte 5 attachments, exposes pointer-event base handlers (`pandown`/`panmove`/`panup`) alongside higher-level `useSwipe` and composition/scroll helpers, applies `touch-action`, and handles pointerup/lostpointercapture/pointerleave. Its `useSwipe` fires only after pointer-up within a distance/time window and exposes direction rather than live drag offset; `usePan` exposes live pointer events but the main recognition event checks element bounds. `@use-gesture/vanilla` is platform-agnostic but its vanilla API is marked experimental and has no Svelte 5 binding. `lodash-es` exports tree-shakable ES modules, including `clamp`; `es-toolkit` is a newer alternative with a smaller bundle but would add another utility dependency for one function.

**Implications:** use `svelte-gestures` `usePan` base events for card pointer tracking with `touchAction: 'pan-y'`, keeping the app's card-specific axis/commit/underlay/click-suppression logic. Use `lodash-es` for `clamp` and percentage normalization instead of a custom clamp helper. Keep `svelte-gestures` out of components where simple DOM events suffice; do not add `@use-gesture/vanilla`. The small custom logic describes card interaction constraints rather than reimplementing generic gesture recognition.

## Translations and localization

**Sources:** i18next *Introduction*, *Getting started*, *Typed keys*, *Configuration options*, *Methods and events*, *Interpolation*, *Formatting*, *Plurals*, *Best practices*, *Security notes*, and *Migration guide*; i18next *Supported frameworks*; `i18next@27.2.17` npm metadata (MIT, Node.js ≥22); Svelte *Basic markup*; `svelte-i18next` repository, README, and npm metadata (2.2.2, last published 2023).

**Observed:** i18next 27.2.17 supports TypeScript `^5 || ^6 || ^7` and Node.js 22 or newer, and requires `Intl`. With resources passed inline to `init()`, the getting-started example states the instance is ready at once; `fallbackLng` defaults to `false` in v27, so the app must set English as both initial and fallback language. Typed keys come from a declaration file augmenting `CustomTypeOptions` with `defaultNS` and `resources` exported `as const`; v27 enables `strictInterpolationChecks` by default, making missing keys and missing interpolation variables compile-time errors (`defaultVariables` can mark app-wide variables optional). i18next's best practices say to name keys by meaning, keep one key per meaning, keep sentences whole with placeholders only for runtime values, use context rather than sentence fragments for variants, use plural forms via `count`, and format numbers and dates through `Intl`-backed formats. i18next escapes interpolated values by default and warns that `escapeValue: false` is only safe when output is not HTML or another layer escapes it; Svelte docs state that text expressions are stringified and escaped by default, while `{@html}` renders raw HTML and requires caller escaping. The Svelte community wrapper `svelte-i18next` wraps an i18next instance in a Svelte store listening to i18next events, but its last npm release was 2023 and Svelte 5 compatibility is unverified.

**Implications:** use `i18next@27.2.17` directly with bundled resources and English as the canonical default/fallback language; add no HTTP backend, detector, or extra framework wrapper dependency yet. Keep the English resource in a TypeScript module exported `as const`, and augment i18next's `CustomTypeOptions` so keys and interpolation variables are type-checked. Use a thin app-local reactive adapter (a Svelte store/`readable` over the instance that updates on `languageChanged`, or equivalent runes) so components re-render when language changes while calling the instance's typed `t`. Set `interpolation.escapeValue: false` because Svelte escapes markup expressions and we never render translated strings through `{@html}`; keep `skipOnVariables` at its safe default. Keep all user-facing copy in the translation resource, remove hardcoded component copy, keep whole sentences with interpolation for runtime article/source names, and name keys by meaning (`card.actions.star`, not `starWord`). Root layout applies the resolved language to `<html lang>` (and direction later). Pass preformatted display labels for article dates/reading metadata now, formatting them with `Intl` at the app boundary when the data layer exists; do not translate user content. Static mocks and design specs remain the canonical English reference; add other locales later without changing components.

## Runtime validation

**Sources:** Zod 4 documentation *Basic usage* and *Defining schemas*; `zod@4.6.7` npm metadata.

**Observed:** Zod 4.6.7 is MIT-licensed with no runtime dependencies and ships ESM, CommonJS, and TypeScript declarations. The documented API supports runtime schemas with inferred output types, discriminated unions, transforms, strict/exact optional properties, and unknown-key stripping on object schemas; `z.toZod<T>()` can enforce exact schema/interface agreement at compile time. Its baked-in validation covers JSON boundary shapes without custom parser helpers for primitives, optionals, arrays, literal unions, or discriminated unions.

**Implications:** use Zod to validate untrusted external JSON at app boundaries, starting with Tauri auth command responses in `tauri-auth-codec.ts`. Keep wire types camelCase with serde so schemas validate payloads directly while omitting null optionals and materializing app-only fields such as `handoffUrl`, treating malformed payloads as the existing internal auth error. Share one Zod literal schema for `AuthErrorCategory` between the boundary decoder and the error guard rather than maintaining a manual switch.

## History, back navigation, and overlays

**Sources:** SvelteKit 3 *Routing*, *Page state & shallow routing*, *`$app/navigation`*, *`$app/state`*, *Snapshots*, *State management*, and *Migrating to SvelteKit v3*; installed Tauri 2.13.1 `TauriActivity.kt` and `AppPlugin.kt`; installed Wry 0.58.2 `WryActivity.kt`, `RustWebViewClient.kt`, and changelog; Tauri `@tauri-apps/api/app` `onBackButtonPress` docs.

**Observed:** SvelteKit 3 associates state with history entries through `goto(url, { state, shallow: true })` and exposes reactive `page.state` from `$app/state`; `pushState`/`replaceState` are deprecated in favour of `goto`, and `replace: true` replaces the current entry. The documentation explicitly uses shallow routing so a modal can be dismissed with the browser/device back action or `history.back()`. Shallow navigation preserves scroll position and focused element by default (`reset: false`), fires normal navigation hooks with `shallow: true`, and restores `page.state` on popstate; reload discards state by default and navigates to the shallow URL if one was set. `snapshot()` can additionally preserve component-local DOM state per history entry through `devalue`/`sessionStorage`. SvelteKit 3 also rejects `goto` to unresolvable routes. On Android, Tauri's `TauriActivity` disables Wry's own back callback, while `AppPlugin` enables an `OnBackPressedCallback` only when the WebView has history (`canGoBack()`) or the app listens for the `back-button` event; back calls `webView.goBack()` when history exists and otherwise calls the activity's back action (finishing the app). Wry notifies history changes on pushState/back/forward so that callback updates. Tauri's `onBackButtonPress` listener takes over that default handling entirely and is Android-only.

**Implications:** use SvelteKit file routes for screens so SvelteKit owns route matching, layouts, and browser/device back history; Android back then works through WebView history without a native handler, so do not register `onBackButtonPress` unless an Android-only root override is later required. Keep `App.PageState` minimal, serializable, and non-secret (navigation depth and overlay identifiers only; never credentials or session material), and validate it with Zod on popstate. Non-Feed tabs return to Feed on back (switching between Later and Favourites replaces the tab entry); overlays use shallow history entries and close via back; the Account sheet stays mounted beneath the sign-out dialog so close returns focus to its opener. Reconcile auth entries that become invalid after sign-in, sign-out, or removal by resetting to one root entry and rejecting stale state, since SvelteKit has no public API to clear earlier history entries.

## Open research questions

1. Does no-count/no-notification reduce felt pressure and support return after breaks for current RSS users and lapsed/casual readers? Measure awareness/trust/control/satisfaction/return, not engagement.
2. Does explicit Later + three-state reading work? Test comprehension, accidental open, cap interaction, retrieval, whether In progress feels helpful not todo-ish (OQ-42).
3. Can people tell stale content/refresh worked without ambient freshness cue? Compare no cue vs transient feedback; test visible mobile Refresh with keyboard/screen-reader/motor-impaired users.
4. Clearest refresh status copy ("Up to date"/"No new articles"/other)? Any wording becoming freshness cue?
5. Best First X default/presentation (Everything/First 5/per-feed)? Active status in Feed helpful/noisy? Caps × read-later/Restore feedback?
6. Does Dismiss-removes-everywhere match mental model? Recovery enough or need later search/context?
7. (Deferred) How readers understand auto-tags? Does provenance/correction increase trust? Cross-feed tag merging reliable enough for same-tag=same-concept?
8. Swipe mapping fewest accidental actions, especially right-swipe Read later/contextual Restore now Star visible?
9. Does simplified onboarding feel complete/premium? Hint noticed/understood/dismissed? Help findable later?
10. Which accent hues calm + contrast, or shape/text only?
11. Best reading typeface sustained light/dark mobile?
12. Dark-mode typography/surfaces balancing measured performance/preference?
13. Motion tiers/durations calm for large sheets/list changes without slowing?
14. Curated source-discovery without ranking/pressure?
15. Privacy/no-tracking prominence onboarding/settings? Sharing explicit non-goal?
16. Reading-start/finish calibration across lengths/images/footnotes/assistive scrolling (OQ-42)?
17. Word count/read time on cards help decisions without pressure? Test density/format/hideability?
18. Best presets/accessible faces/spacing light/dark mobile; preset defaults vs adjustments?
19. Outline/footnote interactions long articles without clutter/position loss?
18. Does a slow, low-contrast skeleton pulse reduce perceived wait without feeling distracting compared with static skeletons?

## Source links

- https://dynomight.net/feed-readers/
- https://lobste.rs/s/0tev1o/feed_readers_have_design_issues
- https://reutersinstitute.politics.ox.ac.uk/digital-news-report/2025/dnr-executive-summary
- https://www.pewresearch.org/journalism/2026/02/19/email-newsletters-as-a-source-of-news
- https://doi.org/10.1080/21670811.2014.937149
- https://doi.org/10.1177/1464884916688290
- https://feeder.co/blog/484-state-of-rss-survey-the-results
- https://feeder.co/state-of-rss
- https://www.theverge.com/23778253/google-reader-death-2013-rss-social
- https://arxiv.org/abs/1512.09022
- https://doi.org/10.1145/2207676.2207754
- https://doi.org/10.1145/238386.238530
- https://doi.org/10.1145/1054972.1055068
- https://dl.acm.org/doi/10.1145/1180875.1180941
- https://dl.acm.org/doi/10.1145/2556288.2557013
- https://doi.org/10.1093/iwc/iwu048
- https://doi.org/10.1177/0961000620949652
- https://www.science.org/doi/10.1126/science.abp9364
- https://yougov.com/en-us/articles/55416-frequent-social-media-users-are-more-likely-to-prefer-the-algorithm-to-chronological-feeds
- https://pmc.ncbi.nlm.nih.gov/articles/PMC9246170/
- https://doi.org/10.1027/1618-3169/a000625
- https://doi.org/10.1016/j.chb.2014.11.005
- https://doi.org/10.1145/2858036.2858359
- https://doi.org/10.1037/xhp0000100
- https://doi.org/10.1145/2628363.2628364
- https://doi.org/10.1016/j.chb.2019.07.016
- https://doi.org/10.1080/15213269.2024.2334025
- https://doi.org/10.1007/s00779-011-0412-2
- https://doi.org/10.1145/1357054.1357072
- https://doi.org/10.1057/s41599-025-05000-w
- https://doi.org/10.1145/3544548.3580729
- https://doi.org/10.1145/3725215
- https://pubmed.ncbi.nlm.nih.gov/36701907/
- https://developer.apple.com/design/human-interface-guidelines/notifications
- https://m3.material.io/components/badges/guidelines
- https://www.nngroup.com/articles/indicators-validations-notifications/
- https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html
- https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html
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
- https://www.lukew.com/ff/1643/mobile-design-details-pull-to-refresh
- https://ui-patterns.com/patterns/pull-to-refresh
- https://doi.org/10.1037/0096-3445.123.4.394
- https://doi.org/10.1007/s00426-017-0880-8
- https://doi.org/10.3758/s13423-024-02615-z
- https://doi.org/10.1145/2470654.2481281
- https://doi.org/10.1145/2556288.2557052
- https://doi.org/10.1145/3132525.3132546
- https://doi.org/10.1080/00140139.2013.790485
- https://doi.org/10.1177/0018720813515509
- https://doi.org/10.1016/j.apergo.2016.11.001
- https://doi.org/10.1145/3544548.3581552
- https://doi.org/10.1016/j.visres.2005.06.013
- https://doi.org/10.1016/j.actpsy.2022.103623
- https://doi.org/10.1145/2971485.2996745
- https://doi.org/10.1038/s41598-018-28904-x
- https://doi.org/10.1073/pnas.1418490112
- https://www.nngroup.com/articles/dark-mode
- https://www.nngroup.com/articles/animation-duration/
- https://www.nngroup.com/articles/serif-vs-sans-serif-fonts-hd-screens/
- https://baymard.com/research-articles/line-length-readability
- https://developer.apple.com/design/human-interface-guidelines/dark-mode
- https://m2.material.io/design/color/dark-theme.html
- https://m3.material.io/styles/motion/easing-and-duration/applying-easing-duration
- https://spectrum.adobe.com/foundations/motion/motion-fundamentals
- https://doi.org/10.1016/j.ijhcs.2024.103257
- https://doi.org/10.1093/jcr/ucaf037
- https://librera.app/librera-reader
- https://librera.mobi/faq/reading-mode-vertical-book-musician
- https://librera.app/librera-reader/changelog
- http://koreader.rocks/user_guide
- https://www.amazon.com/gp/help/customer/display.html?nodeId=TjL0S8E711X6kzJtdk
- https://www.amazon.com/gp/help/customer/display.html?nodeId=TT200NNkr2BE4Jnsy9
- https://dl.acm.org/doi/10.1145/3613904.3642108
- https://link.springer.com/article/10.1007/s10209-015-0438-8
- https://connect.ebsco.com/s/article/EBSCO-eBook-Accessibility-Guide?language=en_US
- https://www.changedyslexia.org/publications/pdfs/2012-ASSETS-Ideal%20ebook%20reader%20dyslexia.pdf
- https://developer.apple.com/design/human-interface-guidelines/tab-bars
- https://www.nngroup.com/articles/transactional-notifications/
- https://www.w3.org/WAI/WCAG22/Techniques/general/G215
- https://www.freshrss.org/
- https://freshrss.github.io/FreshRSS/en/admins/09_AccessControl.html
- https://freshrss.github.io/FreshRSS/en/users/06_Mobile_access.html
- https://freshrss.github.io/FreshRSS/en/developers/06_GoogleReader_API.html
- https://freshrss.github.io/FreshRSS/en/developers/03_Backend/05_Extensions.html
- https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/misc.php
- https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/greader.php
- https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/.htaccess
- https://github.com/FreshRSS/FreshRSS/blob/edge/Docker/FreshRSS.Apache.conf
- https://crates.io/crates/greader_api
- https://gitlab.com/news-flash/greader_api/
- https://miniflux.app/docs/api.html
- https://github.com/miniflux/v2/blob/main/docs/configuration.md
- https://miniflux.app/docs/howto.html
- https://tt-rss.org/docs/API-Reference.html
- https://tt-rss.org/docs/Authentication-and-Authorization.html
- https://tt-rss.org/docs/Global-Config.html
- https://github.com/Athou/commafeed
- https://athou.github.io/commafeed/documentation/
- https://github.com/Athou/commafeed/blob/master/commafeed-server/src/main/java/com/commafeed/security/mechanism/ApiKeyAuthenticationMechanism.java
- https://github.com/Athou/commafeed/blob/master/commafeed-server/src/main/java/com/commafeed/security/mechanism/GoogleReaderAuthenticationMechanism.java
- https://nextcloud.github.io/news/development/api/api-v1-3/
- https://docs.nextcloud.com/server/stable/admin_manual/configuration_user/authentication.html
- https://nkanaev.github.io/yarr/en/
- https://spec.openapis.org/oas/latest.html
- https://capyreader.com/
- https://jocmp.com/2026/02/08/simple-unread-badges/
- https://feedflow.dev/faq
- https://docs.readwise.io/reader/docs/faqs/adding-new-content
- https://readwise.io/read
- https://miniflux.app/features.html
- https://miniflux.app/opinionated.html
- https://feedly.com/blog/new-features/posts/feedly-ai-and-mute-filters
- https://cool.culturalheritage.org/coolaic/sg/bpg/annual/v12/bp12-11.html
- https://cool.culturalheritage.org/coolaic/sg/bpg/annual/v26/bpga26-21.pdf
- https://grugbrain.dev/
- https://www.designtokens.org/tr/2025.10/format/
- https://www.designtokens.org/tr/2025.10/color/
- https://www.designtokens.org/tr/2025.10/resolver/
- https://www.w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/
- https://www.npmjs.com/package/@storybook/html
- https://storybook.js.org/docs/get-started/frameworks/web-components-vite
- https://patternlab.io/
- https://github.com/pattern-lab/patternlab-node
- https://github.com/frctl/fractal/
- https://help.penpot.app/user-guide/export-import/penpot-file-format
- https://github.com/penpot/penpot/issues/10943
- https://docs.tokens.studio/token-storage/remote/
- https://v2.tauri.app/
- https://v2.tauri.app/start/
- https://v2.tauri.app/develop/
- https://v2.tauri.app/distribute/sign/android/
- https://docs.rs/rustls-platform-verifier/latest/rustls_platform_verifier/
- https://svelte.dev/docs/svelte/bind
- https://svelte.dev/docs/svelte/transition
- https://svelte.dev/docs/svelte/svelte-motion
- https://svelte.dev/docs/kit/project-structure
- https://svelte.dev/docs/kit/routing
- https://svelte.dev/docs/kit/adapter-static
- https://svelte.dev/docs/kit/single-page-apps
- https://www.npmjs.com/package/typescript/v/7.1.2
- https://www.npmjs.com/package/svelte-check/v/4.8.2
- https://www.npmjs.com/package/@sveltejs/ts-content-mapper/v/0.2.2
- https://www.npmjs.com/package/@typescript-eslint/parser/v/8.78.0
- https://iconify.design/docs/usage/css/tailwind/tailwind4/
- https://icon-sets.iconify.design/ph/
- https://www.npmjs.com/package/@iconify/tailwind4/v/1.2.3
- https://www.npmjs.com/package/@iconify-json/ph/v/1.2.2
- https://oxc.rs/docs/guide/usage/linter.html
- https://oxc.rs/docs/guide/usage/linter/type-aware.html
- https://oxc.rs/docs/guide/usage/linter/config.html
- https://oxc.rs/compatibility.html
- https://www.i18next.com/overview/typescript
- https://www.i18next.com/overview/configuration-options
- https://www.i18next.com/overview/api
- https://www.i18next.com/overview/getting-started
- https://www.i18next.com/overview/supported-frameworks
- https://zod.dev/basics
- https://zod.dev/api
- https://www.npmjs.com/package/zod/v/4.6.7
- https://svelte.dev/docs/kit/shallow-routing
- https://svelte.dev/docs/kit/$app-navigation
- https://svelte.dev/docs/kit/$app-state
- https://svelte.dev/docs/kit/snapshots
- https://svelte.dev/docs/kit/state-management
- https://svelte.dev/docs/kit/migrating-to-sveltekit-3
- https://v2.tauri.app/reference/javascript/api/namespaceapp/
- https://www.i18next.com/translation-function/interpolation
- https://www.i18next.com/translation-function/formatting
- https://www.i18next.com/translation-function/plurals
- https://www.i18next.com/principles/best-practices
- https://www.i18next.com/misc/security-notes
- https://www.i18next.com/misc/migration-guide
- https://github.com/NishuGoel/svelte-i18next
- https://svelte.dev/docs/svelte/basic-markup
- https://github.com/Rezi/svelte-gestures
- https://www.npmjs.com/package/svelte-gestures/v/5.2.2
- https://use-gesture.netlify.app/docs/
- https://www.npmjs.com/package/lodash-es/v/4.18.1
- https://www.npmjs.com/package/es-toolkit/v/1.54.0
- https://www.nngroup.com/articles/skeleton-screens/
- https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html
- https://www.gsb.stanford.edu/faculty-research/publications/optimizing-animation-speed-convex-effects-perceived-waiting-time
- https://notes.brooklynzelenka.com/blog/surelock
- https://docs.rs/surelock/latest/surelock/
- https://crates.io/crates/surelock
- https://uobdv.github.io/Design-Verification/Supplementary/System_Deadlocks-Four_necessary_and_sufficient_conditions_for_deadlock.pdf
- https://en.wikipedia.org/wiki/Deadlock_(computer_science)#Prevention
- https://botahamec.dev/blog/how-happylock-works.html
- https://crates.io/crates/happylock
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
