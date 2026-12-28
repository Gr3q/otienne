# Research and references

All design choices — UX, visual design, and technical architecture — must be grounded in real research or verified evidence. This document records sources and implications, separates observed evidence from proposals, and keeps decisions traceable. Nothing here dictates implementation technology; it informs the app experience and the direction of the codebase. If research contradicts a proposal or its assumptions, raise it and discuss it — a contradiction may point to a better approach.

---

## Evidence quality and limits

Direct research on RSS/feed readers is thin, old, or collected from self-selected RSS users and vendors. Most of the stronger evidence comes from adjacent domains: email overload, news avoidance, phone notifications, and social-media attention. That evidence is useful, but it is not proof that the same effects occur in Calmfeed.

This document uses these evidence levels:

- **Normative or platform guidance:** W3C WCAG 2.2, W3C COGA, Apple Human Interface Guidelines, Material Design. Authoritative for accessibility and platform conventions, but not evidence of user outcomes.
- **Peer-reviewed empirical:** controlled experiments, field studies, surveys, meta-analyses. Quality varies; several studies are small, lab-based, or use static tasks. Some papers were read only as abstracts or summaries.
- **HCI/UX guidance and expert review:** Nielsen Norman Group, Baymard, practitioner research. Useful for recurring usability findings; usually not controlled evidence.
- **Vendor and self-selected RSS surveys:** Feeder surveys. Descriptive and directly relevant to RSS vocabulary, but skewed toward existing, technical RSS users.
- **Essays and community discussion:** Dynomight, Lobsters, The Verge. Valuable problem framing and design arguments, not empirical proof.
- **Our proposals:** Calmfeed's interaction model, visual direction, and values. These are design choices, not findings.

No user testing of Calmfeed itself has been run yet. Several core choices — no unread counts, no notifications, explicit read later + three-state reading, manual-only refresh, Dismiss as a distinct state, deferring tags — remain unvalidated with real readers.

---

## Calm feed-reader principles

**Sources:**
- Dynomight, *Why people don't use RSS readers* — https://dynomight.net/feed-readers/
- Lobsters discussion, *Feed readers have design issues* — https://lobste.rs/s/0tev1o/feed_readers_have_design_issues

**Observed ideas:**

- **No unread counts ("1st law"):** unread counts create phantom obligation and dread; replace numbers with calm state (last publication time, subtle visited styling). Comments cite NetNewsWire's removal of counts in favour of dots, and "what was published today" views.
- **No flat firehose ("2nd law"):** without curation, the most prolific source dominates attention. The article proposes a hybrid view showing each subscribed blog with its last N posts, sorted by last publication, plus a calm feed-centric menu.
- **Curate without homework ("3rd law"):** easy, optional curation; choices should not feel like obligations. Subscription levels can make it emotionally easier to keep a noisy source without letting it dominate (show everything, show latest N, trivially triage, quiet/secondary, bookmark-only).
- **Multiple views with different tradeoffs ("5th/6th laws"):** calm reader is not one magic design; offer tradeoffs and let the reader choose.
- **Transparent, lightweight rules:** rules/filters should be easy to create, visible, previewable, editable; suggestions from behaviour (e.g., repeated dislike of "Open Thread" posts) are better than mandatory rule authoring.
- **Podcast analogy:** podcast apps dropped unread counts and use triage, queues, per-show rules, and multiple views; blogs are skimmable text and should be at least as pleasant.
- **Details matter:** search, remembered reading position, working footnotes, share-to-subscribe, speed, tables/equations, typography. Our scope defers some of these but preserves the quality bar.

**How we apply it:**

- No unread counts anywhere (FEED-01); subtle read styling and Read marker only.
- Feed is newest-first and calm, with **First X per feed** and **Include in Feed** as explicit user controls for mix (CUR-01–CUR-06) and future subscription levels mapped in [Content controls](experience/content-controls.md).
- Dismiss is a first-class, durable state separate from reading; read later is an explicit Later queue; reading has three states (unread, in progress, read) with quiet progress/resume.
- Tags and auto-tagging are deferred from the initial design (OQ-08 resolved; OQ-44); research remains for a future research-backed presentation/editing direction.
- Onboarding is minimal, visual, skippable, and gives one quiet gesture hint on the first populated list; no coercion.
- Source view + Dismissed page make hidden/removed content transparently recoverable.

---

## Feed-reader adoption and user behaviour

**Sources and evidence quality:**
- Reuters Institute, *Digital News Report 2025* — https://reutersinstitute.politics.ox.ac.uk/digital-news-report/2025/dnr-executive-summary — large representative survey (~100k, 48 markets); **strong for news avoidance, not RSS**.
- Pew Research Center, *Email Newsletters as a Source of News* (2026) — https://www.pewresearch.org/journalism/2026/02/19/email-newsletters-as-a-source-of-news — large US survey; **good for newsletter attention, adjacent to feeds**.
- Costera Meijer & Groot Kormelink (2015), *Checking, Sharing, Clicking and Linking* — https://doi.org/10.1080/21670811.2014.937149 — qualitative; **moderate for news checking/skimming habits**.
- Groot Kormelink & Costera Meijer (2018) — https://doi.org/10.1177/1464884916688290 — 56 users; **moderate**.
- Feeder, *State of RSS survey 2020* — https://feeder.co/blog/484-state-of-rss-survey-the-results — >800 self-selected RSS users, 82% male, tech-skewed; **low–moderate**.
- Feeder, *State of RSS* telemetry (Q4 2026) — https://feeder.co/state-of-rss — vendor telemetry; **descriptive only**.
- The Verge, *Google Reader death* oral history (2023) — https://www.theverge.com/23778253/google-reader-death-2013-rss-social — ex-team interviews; **historical/journalistic**.
- Tarhini & Scott (2015), RSS adoption among students — https://arxiv.org/abs/1512.09022 — small survey; **low**.
- Yahoo/Ipsos RSS survey (2005) — old industry survey; **very dated**.
- Mark, Voida & Cardello (2012), *A Pace Not Dictated by Electrons* — https://doi.org/10.1145/2207676.2207754 — small field study; **moderate, email-specific**.
- Whittaker & Sidner (1996), *Email Overload* — https://doi.org/10.1145/238386.238530 — foundational qualitative; **old**.
- Dabbish et al. (2005), *Understanding email use* — https://doi.org/10.1145/1054972.1055068 — survey; **moderate**.
- Dabbish & Kraut (2006) — https://dl.acm.org/doi/10.1145/1180875.1180941 — survey; **moderate**.
- Grevet et al. (2014) — https://dl.acm.org/doi/10.1145/2556288.2557013 — 19 Gmail users; **moderate**.
- Hanrahan et al. (2016) — https://doi.org/10.1093/iwc/iwu048 — two-week log/diary; **moderate**.
- Bergman et al. (2021), bookmarks retrieval — https://doi.org/10.1177/0961000620949652 — 50 participants; **moderate**.
- Guess et al. (2023), chronological vs algorithmic feeds — https://www.science.org/doi/10.1126/science.abp9364 — field experiment on Facebook/Instagram; **strong for that platform, not subscribed feeds**.
- YouGov (2026), algorithmic vs chronological preference — https://yougov.com/en-us/articles/55416-frequent-social-media-users-are-more-likely-to-prefer-the-algorithm-to-chronological-feeds — poll; **descriptive**.

**Observed findings:**

- **Overload is mainstream.** Reuters 2025: 40% sometimes/often avoid news, up from 29% in 2017; among avoiders, 39% cite negative mood and 31% feel worn out by volume; 79% never get news alerts or have disabled them. Pew 2026: 62% of US newsletter readers do not read most issues; 71% read fewer than five. This supports low-volume, alert-free reading.
- **Skimming is normal.** Costera Meijer & Groot Kormelink describe checking, snacking, scanning, and monitoring; not clicking does not mean disinterest. Groot Kormelink & Costera Meijer list 30 considerations behind whether people click. Cards, excerpts, and Dismiss without opening fit this behaviour.
- **Email triage shows more than binary read/unread.** Whittaker & Sidner and Dabbish et al. show inboxes acting as reminders and task lists, with different meanings for keep, archive, and delete. Grevet et al. found high unread counts (not inbox size) accompanied feeling overwhelmed; Dabbish & Kraut linked volume to overload; Hanrahan et al. found notifications, more than unread counts, drove attention.
- **RSS is niche and adoption data is scarce.** Yahoo/Ipsos 2005 found about 12% aware and 4% knowingly using RSS. Tarhini & Scott found 21% (Lebanon) and 36% (UK) of students had ever used it. Google Reader peaked above 30M users and was still shut down. The modern "RSS renaissance" is evidenced mostly by vendor data, blog commentary, and GitHub repository counts, not representative surveys.
- **Many existing RSS users value what Calmfeed removes.** Feeder 2020: 67.5% rated keeping count of unread posts positively, 28.5% called it their most important feature; notifications 44% positive, 19% most important; real-time updates 54% positive. The sample is self-selected and old, but it is the best direct RSS-user evidence available. Calmfeed may attract lapsed or casual readers while losing some incumbents.
- **Privacy and no-tracking are leading RSS motivations.** Feeder 2020: 69% positive on privacy; it was the top "most important" feature at 36%, ahead of unlimited sources (35%) and folders (29%). This should be visible in positioning, not only in the backend.
- **Source discovery and feed health are real barriers.** The Verge's history says casual users were put off by finding sites to subscribe to. Feeder 2020: 61% value following sites without RSS. Feeder Q4 2026: 9.5% of followed feeds were broken; new follows included YouTube (5.1%) and newsletters (4.6%); Reddit ended public RSS access in November 2026. Add feed alone offloads much of the hardest step; OPML import is deferred to Epoch 1 if implemented.
- **Feed volume varies enormously.** Feeder Q4 2026 telemetry: median news feed about 129 posts/week and 89.7% daily; food about 2.2/week; comics about 1.0. Per-feed caps and Source view fit this variance, though "First X" itself is untested.
- **Two user types appear in feed-reader history.** The Verge describes Google Reader "completionists" and readers who scroll until something catches their eye. Calmfeed targets the latter.
- **Sharing was a proven discovery loop.** Google Reader sharing "took off immediately"; TechCrunch called Twitter "a big RSS reader". Calmfeed has no sharing; that is a defensible scope choice but removes a known loop.
- **Power-user reading quality matters for retention.** Search, full article text, offline reading, remembered in-article position, footnotes/tables, and speed are valued by existing RSS users (Dynomight; Feeder 2020). Some are deferred in Calmfeed.
- **Hidden bookmark queues are rarely retrieved.** Bergman et al. (2021): only 16% of bookmarked targets were retrieved through the bookmark facility, 4% via the menu. This partially supports keeping read later visible in the feed rather than in a hidden queue.
- **Algorithmic vs chronological is not universally settled.** Guess et al. (2023) found chronological Facebook/Instagram feeds reduced time on platform and increased exposure to political and "untrustworthy" content. YouGov 2026 found under-30s (43% vs 31%) and heavy users (44% vs 38%) more likely to prefer algorithmic feeds. This is mostly about social feeds, not subscribed feeds, but it shows "no ranking" is a value choice rather than a universal preference.

**Implications for Calmfeed:**

- The calm, alert-free, skimmable reading experience is well motivated; the specific RSS audience and business tradeoff are not proven.
- Keep counts and notifications as value choices, but acknowledge they cost some existing RSS users.
- Make privacy/no-tracking explicit in positioning and surface a quiet note in Account/Help.
- Keep first-release discovery focused on URL entry; OPML import is deferred to Epoch 1 if implemented (OQ-23 resolved). Treat curated starter feeds (OQ-40), feed health, and reading-quality features (OQ-41) as later research directions.
- Keep social feeds/comments/shared discovery as explicit non-goals; external Share article is later scope.

---

## Counts, notifications, refresh, and attention

**Sources and evidence quality:**
- Bartoli & Benedetto (2022), *Driven by notifications – badge notifications on user experience* — https://pmc.ncbi.nlm.nih.gov/articles/PMC9246170/ — between-subjects experiment, N=1,009, static click choice; **moderate–high for badge salience, not wellbeing**.
- Wiradhany, Pócs & Baumgartner (2024) — https://doi.org/10.1027/1618-3169/a000625 — three lab experiments; badge interference appeared in one, not all; **moderate/mixed**.
- Kushlev & Dunn (2015) — https://doi.org/10.1016/j.chb.2014.11.005 — field experiment; **moderate**.
- Kushlev, Proulx & Dunn (2016), *"Silence Your Phones"* — https://doi.org/10.1145/2858036.2858359 — one-week randomised field experiment, N=221 undergraduates; **moderate–high, self-report**.
- Stothart, Mitchum & Yehnert (2015), *The attentional cost of receiving a cell phone notification* — https://doi.org/10.1037/xhp0000100 — lab study; **moderate**.
- Pielot, Church & de Oliveira (2014), *An in-situ study of mobile phone notifications* — https://doi.org/10.1145/2628363.2628364 — 15 users; **low–moderate, correlational**.
- Fitz et al. (2019), *Batching smartphone notifications can improve well-being* — https://doi.org/10.1016/j.chb.2019.07.016 — randomised field experiment, n=237; **high**.
- Dekker et al. (2024/2025), *Beyond the Buzz: a notification-disabling intervention* — https://doi.org/10.1080/15213269.2024.2334025 — preregistered RCT, N=205 Android users; **high**.
- Oulasvirta et al. (2012), *Habits make smartphone use more pervasive* — https://doi.org/10.1007/s00779-011-0412-2 — field study; **moderate**.
- Mark et al. (2008), interruptions and stress — https://doi.org/10.1145/1357054.1357072 — field study; **moderate**.
- Ghibellini & Meier (2025), meta-analysis of Zeigarnik and Ovsiankina effects — https://doi.org/10.1057/s41599-025-05000-w — 59 publications; **high for task resumption; no memory advantage for unfinished tasks**.
- Monge Roffarello, Lukoff & De Russis (2023), *Attention Capture Deceptive Designs* — https://doi.org/10.1145/3544548.3580729 — review of 43 papers; **moderate**.
- Monge Roffarello, De Russis & Lukoff (2025), *Digital Attention Heuristics* — https://doi.org/10.1145/3725215 — literature review + self-determination theory; **moderate**.
- Clark & Zack (2023), reward variability and frequency — https://pubmed.ncbi.nlm.nih.gov/36701907/ — conceptual review; **moderate, not new data**.
- Feeder 2020 survey (above) — **low–moderate, self-selected**.
- Apple HIG Notifications/Tab bars — https://developer.apple.com/design/human-interface-guidelines/notifications ; Material 3 Badges — https://m3.material.io/components/badges/guidelines — platform guidance.
- NN/g, *Indicators, Validations, and Notifications* — https://www.nngroup.com/articles/indicators-validations-notifications/ — expert guidance.
- WCAG 2.2 SC 2.2.2 Pause, Stop, Hide — https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html ; SC 4.1.3 Status Messages — https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html — normative.

**Observed findings:**

- **Badges attract attention.** Bartoli & Benedetto found one badge on one of 15 icons sharply increased first-click share. Platform guidelines reserve badges for critical/unread information, which treats them as attention claims rather than neutral metadata.
- **Badge harm is mixed.** Wiradhany et al. found badge interference in only one of three experiments. There is no direct study of numeric unread counts in feed readers, and no evidence that numeric counts are worse than dots.
- **Notifications impair attention.** Stothart et al. found notifications impaired sustained attention even without checking. Kushlev et al. linked alerts to inattention/hyperactivity; Pielot found notification volume correlated with stress; Fitz et al. found batching three times a day improved attention, mood, and stress compared with unpredictable alerts.
- **Removing notifications is not automatically calming.** Dekker et al.'s preregistered RCT found one week of notifications-off changed neither checking frequency nor screen time; it reduced perceived habit strength but increased FOMO. Fitz et al. found the no-alert group was more anxious and unlocked phones no less. These are communication-heavy phones, not a reader that never had alerts, but they caution against claiming calm outcomes without testing.
- **Quick-access feeds reinforce checking.** Oulasvirta et al. describe checking habits reinforced by fast informational rewards. Interruptions raise stress and time pressure (Mark et al.).
- **Resumption is the supported unfinished-task mechanism.** The 2025 meta-analysis found no memory advantage for unfinished tasks (the strong Zeigarnik story did not survive), but a reliable tendency to resume interrupted tasks. Stable restore supports resumption without adding urgency.
- **Attention-capture patterns include refresh and infinite scroll.** The 2023 taxonomy names "Casino pull-to-refresh" and infinite scroll among deceptive/attention-capture patterns; the 2025 heuristics support agency, informed usage, and customisation. Manual refresh is not automatically calm if feedback is variable or slot-like.
- **No freshness cue creates a trust question.** With no auto-refresh and no ambient freshness, readers may not know whether content is stale or whether refresh worked. "Informed usage" argues for some honest feedback; transient action-result messages address this without adding a persistent freshness cue.
- **Platform conventions lean the other way on badges and auto-refresh.** Apple and Material treat badges as normal for unread/critical state, and Apple HIG Progress Indicators say people expect periodic automatic refresh. Calmfeed departs deliberately from those conventions.

**Implications for Calmfeed:**

- Keep no-counts and no-notifications as deliberate value choices (see [Settled value choices](#settled-value-choices) below), while acknowledging that many RSS users value counts and notifications and that research does not prove harm.
- Keep manual-only refresh and resolve its accessibility gap with a visible Refresh control, keyboard shortcut, and status feedback (OQ-38 resolved).
- Make refresh feedback calm, predictable, and announced; avoid playful or slot-like refresh animations.
- Test whether transient *"Up to date"* feedback is enough for trust without becoming an ambient freshness cue.
- Avoid overclaiming that removing notifications or counts will improve wellbeing; measure felt pressure, awareness, trust, and return behaviour.

---

## Triage, content controls, tags, and gestures

**Sources and evidence quality:**
- Pong & Malacria (2019), *Awareness, Usage and Discovery of Swipe-revealed Hidden Widgets in iOS* — https://doi.org/10.1145/3343055.3359713 — lab study + survey; **moderate–strong for discoverability**.
- Li (2017), *Using Swipe to Trigger Contextual Actions* — https://www.nngroup.com/articles/contextual-swipe/ — expert guidance, not primary research.
- W3C WCAG 2.2 SC 2.5.1 Pointer Gestures — https://www.w3.org/WAI/WCAG22/Understanding/pointer-gestures — normative.
- Hsu et al. (2020), *Awareness, Navigation, and Use of Feed Control Settings Online* — https://doi.org/10.1145/3313831.3376583 — survey + 36 interviews; **strong for control discoverability/comprehension, Facebook-specific**.
- Storms, Alvarado & Monteiro-Krebs (2022), *"Transparency is Meant for Control" and Vice Versa* — https://doi.org/10.1145/3555130 — co-design/qualitative; **moderate**.
- Vaccaro et al. (2018), *The Illusion of Control: Placebo Effects of Control Settings* — https://doi.org/10.1145/3173574.3173590 — experiments; **strong caution**.
- Jo, Kim & Lee (2023), *Read It Now, Not Later!* — https://doi.org/10.1145/3544549.3585858 ; Jo, Kim & Lee (2024) — https://doi.org/10.1080/10447318.2024.2402119 — interview studies; **moderate qualitative**.
- Kim & Rieh (2011), *User perceptions of the role and value of tags* — https://doi.org/10.1145/1978942.1979039 — 45 interviews; **moderate**.
- Strohmaier et al. (2012), *Understanding why users tag* — https://pmc.ncbi.nlm.nih.gov/articles/PMC3587461/ — **moderate**.
- Kyriakou et al. (2020), *OpenTag* — https://www.humancomputation.com/2020/assets/2020/wip_demos/HCOMP_2020_paper_76.pdf — demo; **low for user outcomes, useful for bias/subjectivity**.
- Bergman et al. (2021) — above — **moderate**.
- Feeder 2020 survey — filters 37.6% positive, 12.3% most important; **low–moderate**.
- Choi & Chandrasekharan (2025), *Designing Usable Controls for Customizable Social Media Feeds* — https://arxiv.org/abs/2509.19615 — small preprint, seven STEM-skewed participants; **low–moderate**.

**Observed findings:**

- **Swipe actions are unevenly discovered.** Pong & Malacria found swipe-revealed actions only moderately known; discovery came mostly from exploring (42.6%) and accidental activation (15.9%).
- **Swipe conventions lean destructive.** Li finds contextual swipe associated with destructive actions and warns against state-dependent or nonstandard meanings, unexpected positive actions, and accidental loss. Calmfeed's right-swipe Read later and left-swipe Dismiss/Restore on different pages need testing, especially now that Star is a visible control.
- **Visible alternatives are required and useful.** WCAG 2.5.1 requires a non-path-based alternative for path-based gestures. Apple HIG says gestures must not be the only way to perform an important action.
- **Controls are often not found or understood.** Hsu et al. found about half of participants performed no better than chance at recognising feed settings; 94% changed at least one when shown. Storms et al. found transparency without control frustrates, while control without transparency leaves impact unclear.
- **Controls can create placebo satisfaction or self-blame.** Vaccaro et al. found control settings increased satisfaction even when randomly functioning, and users blamed themselves when expectations were violated. A cap that only applies on refresh, or a restore that returns to Source view but not Feed, risks feeling ineffective.
- **Read-it-later is a deliberate save mental model.** Jo et al. describe retrieval difficulty and a need for multiple navigation strategies; accidental opening removing an item from Feed conflates "never seen" with "deliberately deferred". Bergman's bookmark finding supports visible saving over a hidden queue, but does not prove that "unread" is the right save state.
- **First X per feed is untested.** Feeder reports high value for filters generally low (37.6% positive, 12.3% most important); default Everything may recreate the firehose given median news volume; per-feed defaults may work better than global. Caps now interact with explicit/non-deferred states: deferred items are excluded from Feed and not capped; capped unread/in-progress items still appear in Source view and Later → In progress if started.
- **Tags are confusing without provenance.** Kim & Rieh found users unclear about what tags are for and some assumed tags were automatic; Strohmaier et al. found disagreement in categorising; algorithmic tagging can be subjective or biased (Kyriakou et al.). The same tag name meaning the same concept everywhere is not empirically supported.
- **Dismiss is not the same as archive to all users.** Email archives remain searchable in context; hiding dismissed items from Source, Later, and Favourites views may surprise readers or feel delete-like. Recovery currently means scrolling the Dismissed page.
- **Skimming and triage differ from reading.** Cards, excerpts, and Dismiss without opening match observed news checking behaviour, but the "menu not inbox" metaphor itself has no direct empirical test.

**Implications for Calmfeed:**

- Read later is now an explicit Later queue, and reading has three states (unread → in progress → read) with quiet resume; test whether this solves the "opened to check length, marked read"/"forgot a half-read piece" failures without adding obligation (OQ-39 resolved, OQ-42 validation).
- Keep visible buttons/menus for every swipe; test the new mapping (right-swipe Read later, visible Star, Restore on Dismissed) and accidental triggers.
- Surface active controls in context (e.g., a quiet note when First X is limiting Feed) and test control discoverability.
- Tags are deferred from the initial design (OQ-08 resolved; OQ-44); future work needs a research-backed presentation/editing direction covering provenance, correction, bias, and cross-feed semantics.
- Test Dismiss expectations and recovery; consider whether Dismissed needs searchable/context discoverability later.
- Treat First X and Default Everything as open design questions (OQ-26, OQ-27, OQ-29).

---

## Onboarding, help, and refresh accessibility

**Sources and evidence quality:**
- W3C WCAG 2.2: [1.4.3 Contrast](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html), [1.4.8 Visual Presentation](https://www.w3.org/WAI/WCAG22/Understanding/visual-presentation.html), [1.4.11 Non-text Contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html), [1.4.12 Text Spacing](https://www.w3.org/WAI/WCAG22/Understanding/text-spacing.html), [2.1.1 Keyboard](https://www.w3.org/WAI/WCAG22/Understanding/keyboard.html), [2.5.1 Pointer Gestures](https://www.w3.org/WAI/WCAG22/Understanding/pointer-gestures), [2.5.7 Dragging Movements](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements), [4.1.3 Status Messages](https://www.w3.org/WAI/WCAG22/Understanding/status-messages), [2.2.2 Pause/Stop/Hide](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html), [2.3.3 Animation from Interactions](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html) — normative standard.
- W3C COGA, *Making Content Usable for People with Cognitive and Learning Disabilities* (2021) — https://www.w3.org/TR/coga-usable/design_guide.html — working-group guidance (patterns 4.9.1, 4.8.4, 4.8.5).
- Apple HIG: [Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility), [Gestures](https://developer.apple.com/design/human-interface-guidelines/gestures), [Progress Indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators).
- Android Developers, *Swipe to refresh* — https://developer.android.com/develop/ui/views/touch-and-input/swipe/add-swipe-interface — platform guidance (requires an overflow Refresh action for users who cannot swipe).
- Kendrick (2020), *Mobile-App Onboarding* — https://www.nngroup.com/articles/mobile-app-onboarding/ — includes measured study (70 users, 4 apps, iOS, unmoderated).
- Laubheimer (2023), *Onboarding Tutorials vs. Contextual Help* — https://www.nngroup.com/articles/onboarding-tutorials/ — expert guidance.
- Harley (2014), *Instructional Overlays and Coach Marks* — https://www.nngroup.com/articles/mobile-instructional-overlay/ — expert guidance.
- Nielsen (1998), *Paradox of the Active User* — https://www.nngroup.com/articles/active-user/ ; Nielsen (2006), *Progressive Disclosure* — https://www.nngroup.com/articles/progressive-disclosure/ ; Nielsen (2011), mobile usability — https://www.nngroup.com/articles/mobile-usability-2nd-study/ — expert guidance.
- Wroblewski (2012), *Mobile Design Details: Pull to Refresh* — https://www.lukew.com/ff/1643/mobile-design-details-pull-to-refresh — practitioner observation.
- UI-Patterns, *Pull to refresh* — https://ui-patterns.com/patterns/pull-to-refresh — practitioner guidance.

**Observed findings:**

- **Skip onboarding where possible.** Kendrick recommends skipping onboarding where possible, avoiding feature-promotion decks, and using contextual "pull" help. Her measured study found similar task success with tutorials vs skipped (91% vs 94%, not significant), slower perceived ease for tutorial users (SEQ 4.92 vs 5.49, p=.047), and no time benefit. The active-user paradox explains why people skip instructions.
- **Contextual help works when dismissible and recallable.** Laubheimer, Harley, and Nielsen support brief help at the point of need, with a clear route to recall it later. Content customisation can fit onboarding if brief, explained, optional, and not visual customisation.
- **Onboarding currently carried too much.** S-18 previously combined confirmation, a three-row gesture hint, a content-limit question, and two actions. The Welcome screen duplicated the gesture hint as a principle strip. The research supports removing the duplicates and moving help to the moment cards appear.
- **Refresh is core, not secondary.** Pull-to-refresh has no visual affordance (Wroblewski); swiping is less discoverable (Nielsen). Progressive disclosure does not justify hiding a frequently needed action. Android's documentation requires an overflow Refresh action where pull-to-refresh is offered.
- **Pull-to-refresh alone is an accessibility failure risk.** App-implemented pull-to-refresh with no single-pointer, non-drag alternative likely fails WCAG 2.5.7 (AA) and 2.1.1 Keyboard (A). A keyboard shortcut alone is not enough for 2.5.7.
- **Platform conventions expect auto-refresh.** Apple HIG Progress Indicators says people expect periodic automatic refresh and "Don't make people responsible for initiating every update." Calmfeed deliberately rejects this as a product value; that raises the stakes on refresh discoverability and feedback.
- **Silent refresh completion is undefined without status.** WCAG 4.1.3 requires status messages such as "Refreshing…", zero-result completion, and errors to be programmatically determinable.
- **Pull-to-refresh is not automatically calm.** The attention-capture literature names "casino pull-to-refresh" as a pattern; manual refresh is calm only if feedback is finite, predictable, and unranked.
- **Refresh scope is ambiguous on non-arrival lists.** Pull-to-refresh fits chronological lists where new items arrive (Feed, Source view), not Favourites/Later/Dismissed where refresh may appear to do nothing.

**Implications for Calmfeed:**

- Simplified onboarding is now specified: Welcome has no principle strip; S-18 has confirmation, Start reading, and Add another feed; the gesture hint appears once on the first populated list and is re-findable in Help (S-22).
- Refresh appears as a visible control in Feed and Source view; pull-to-refresh remains optional; `r` shortcut and status announcements complete the non-gesture path (OQ-38 resolved).
- Keep "Skip for now" / skip wording under test (OQ-24); test whether the one-time hint is noticed and understood.
- Test refresh placement, status wording, and trust; keep transient action feedback distinct from freshness cues.

---

## Visual system: colour, themes, typography, and motion

**Sources and evidence quality:**
- Valdez & Mehrabian (1994), *Effects of color on emotions* — https://doi.org/10.1037/0096-3445.123.4.394 — lab ratings; **moderate–strong for saturation/brightness effects, weak hue effects**.
- Wilms & Oberfeld (2018), *Color and emotion: effects of hue, saturation, and brightness* — https://doi.org/10.1007/s00426-017-0880-8 — **moderate**.
- Jonauskaite & Mohr (2025), *Do we feel colours?* — https://doi.org/10.3758/s13423-024-02615-z — systematic review, 132 articles, 42,266 participants; **moderate–strong for emotion associations, not necessarily felt states**.
- Reinecke et al. (2013), *Predicting users' first impressions of website aesthetics* — https://doi.org/10.1145/2470654.2481281 — 548 participants, 450 sites; **strong for visual complexity/colorfulness**.
- Reinecke & Gajos (2014), *Quantifying visual preferences around the world* — https://doi.org/10.1145/2556288.2557052 — 2.4M ratings; **strong for cross-cultural variation**.
- Rello & Bigham (2017), *Good Background Colors for Readers* — https://doi.org/10.1145/3132525.3132546 — 341 participants; **moderate**.
- Piepenbrock et al. (2013) — https://doi.org/10.1080/00140139.2013.790485 ; Piepenbrock et al. (2014) — https://doi.org/10.1177/0018720813515509 — **moderate for polarity and acuity**.
- Dobres et al. (2017) — https://doi.org/10.1016/j.apergo.2016.11.001 — **moderate**.
- Palmen, Gilbert & Crossland (2023) — https://doi.org/10.1145/3544548.3581552 — 459 participants; **moderate; light mode read faster, preference≠performance**.
- Arditi & Cho (2005), *Serifs and font legibility* — https://doi.org/10.1016/j.visres.2005.06.013 — **moderate; no reading-rate difference**.
- Minakata & Beier (2022) — https://doi.org/10.1016/j.actpsy.2022.103623 — **moderate; serif × stroke-contrast interaction**.
- NordiCHI 2016 light/ultra-light font eye-tracking — https://doi.org/10.1145/2971485.2996745 — **moderate**.
- Aleman et al. (2018), *Reading and Myopia: Contrast Polarity Matters* — https://doi.org/10.1038/s41598-018-28904-x — n=7; **weak/emerging**.
- Chang et al. (2015) — https://doi.org/10.1073/pnas.1418490112 — strong for evening eReader light/sleep; **not a test of dark or warm-tinted UI**.
- NN/g Budiu (2020), *Dark Mode* — https://www.nngroup.com/articles/dark-mode ; NN/g Laubheimer (2020), *Animation Duration* — https://www.nngroup.com/articles/animation-duration/ ; Nielsen (2012), *Serif vs. Sans-Serif Fonts* — https://www.nngroup.com/articles/serif-vs-sans-serif-fonts-hd-screens/ — expert guidance.
- Baymard, *Readability: The Optimal Line Length* — https://baymard.com/research-articles/line-length-readability — guidance.
- Apple HIG Dark Mode — https://developer.apple.com/design/human-interface-guidelines/dark-mode ; Material Dark Theme — https://m2.material.io/design/color/dark-theme.html ; Material 3 motion — https://m3.material.io/styles/motion/easing-and-duration/applying-easing-duration ; Adobe Spectrum motion — https://spectrum.adobe.com/foundations/motion/motion-fundamentals — platform guidance.
- Ge et al. (2024), animation fluency — https://doi.org/10.1016/j.ijhcs.2024.103257 — **moderate**.
- Ding & Kyung (2025) — https://doi.org/10.1093/jcr/ucaf037 — **moderate for wait animations**.

**Observed findings:**

- **Low chroma and low visual complexity support calm.** Valdez & Mehrabian found saturation the strongest driver of arousal and a negative contributor to pleasantness (Arousal = −.31B + .60S; Pleasure = .69B + .22S). Wilms & Oberfeld and Jonauskaite & Mohr agree that saturated colours are high-arousal. Reinecke et al. found low visual complexity and colorfulness predicted better first impressions. This supports monochrome chrome, sparse accents, one accented element per screen, and restrained cards.
- **Warm backgrounds help reading, but "warm = calm" is not established.** Rello & Bigham found warm backgrounds (peach/orange/yellow) improved reading performance over cool backgrounds. Jonauskaite & Mohr associate yellow/orange with positive *high*-arousal emotions, blue/green with positive low-arousal, grey with negative low-arousal, and black with negative high-arousal. Low chroma and light tone are doing the calm work; warmth is a brand/comfort choice. Keep warmth subtle.
- **Monochrome preference is not universal.** Reinecke & Gajos found preferred colorfulness/complexity varies by gender, education, and culture. A calm monochrome default is defensible, not objectively best for everyone.
- **Dark mode is not performance-equal.** Positive polarity (dark text on light) consistently outperforms negative polarity for visual acuity and proofreading across ages (Piepenbrock 2013/2014; Dobres 2017; Palmen 2023), especially for small text. Some low-vision users with cloudy ocular media do better in dark mode (NN/g 2020), and subjective studies favour dark comfort. Longer-term dark-mode benefits are weakly evidenced (Aleman n=7). Do not claim sleep or myopia benefits.
- **Pure black/white avoidance is a convention, not a universal standard.** Material recommends dark grey; Apple iOS dark mode uses a pure-black base with lighter elevated surfaces. Avoiding pure black/white reduces halation/glare but is not mandatory.
- **Serif vs sans is inconclusive.** Arditi & Cho found no reading-rate difference; Nielsen notes no clear speed advantage; Minakata & Beier found serif effects depend on stroke contrast. Light/ultralight weights reduce legibility and raise cognitive load, especially in dark polarities (NordiCHI 2016). Measure, leading, contrast, and alignment carry readability.
- **Motion timing has converging guidance.** NN/g/Material/Spectrum suggest ~100–150 ms micro feedback, ~180–240 ms standard, ~300–400 ms large transitions, with exits shorter; decelerate in, accelerate out; interruptible; under ~500 ms. Large sheet entries may need ~400 ms. Ding & Kyung found moderate-speed wait animations minimise perceived waiting compared with none, slow, or fast — relevant to loading waits only. Banning bounce/overshoot is a brand choice; natural easing is what evidence supports. Ambient loops and scroll-jacking are attention-capture patterns (WCAG 2.3.3, reduced motion).
- **Contrast and text spacing are floors.** WCAG AA requires 4.5:1 normal text and 3:1 large/UI text; muted/read states must meet contrast on computed colours, not via low opacity. WCAG 1.4.12 requires text-spacing overrides (line height 1.5, paragraph 2em, letter 0.12em, word 0.16em) to work without clipping. Accents on warm surfaces need explicit chroma caps and contrast checks.
- **Dark mode reading compensation.** Dark mode should be designed separately: off-white text on warm charcoal, no thin weights, desaturated accents, elevated surfaces by tone. Test with low-vision and astigmatism users, measuring reading speed/comprehension rather than preference.
- **Don't animate restored content.** Animate changes, not cached content on resume; a fade on every resume risks feeling like loading.

**Implications for Calmfeed:**

- Keep low-chroma warm direction, but specify neutral surfaces by measured chroma/lightness and verify 4.5:1/3:1 contrast in both themes.
- Treat warmth as a brand choice; do not claim warm is inherently calmer.
- Design dark mode separately (OQ-37); test reading speed/comprehension, support Increase Contrast, avoid thin reading weights.
- Choose typeface by mobile reading test, not category belief (OQ-36).
- Refine motion tiers (~100–150/200–300/300–400 ms; exits shorter; ~400 ms for large sheets; no animation on restore), and keep reduced-motion parity.
- Test accent hues (OQ-35) for contrast and calm, or use non-colour cues alone.

---

## Reading surfaces and ebook-reader patterns

**Sources and evidence quality:**
- Librera Reader features — https://librera.app/librera-reader ; reading modes — https://librera.mobi/faq/reading-mode-vertical-book-musician ; changelog/sync — https://librera.app/librera-reader/changelog — product documentation; **product observation, not user outcome evidence**.
- KOReader user guide — http://koreader.rocks/user_guide — product documentation (highlights/notes, dictionary, typography, progress sync, reading statistics).
- Amazon Kindle: notes/highlights export and reading settings — https://www.amazon.com/gp/help/customer/display.html?nodeId=TjL0S8E711X6kzJtdk ; Kindle customization — https://www.amazon.com/gp/help/customer/display.html?nodeId=TT200NNkr2BE4Jnsy9 — product documentation.
- COR Reading Themes (CHI 2024) — https://dl.acm.org/doi/10.1145/3613904.3642108 — data-driven iteration with hundreds of readers; **strong support for a small set of preset spacing/measure combinations** (Compact, Open, Relaxed), not for endless fine controls as the only option.
- *How to present more readable text for people with dyslexia* (2015) — https://link.springer.com/article/10.1007/s10209-015-0438-8 — larger text and character spacing improved reading speed for participants with and without dyslexia; **moderate**.
- EBSCO eBook accessibility guidance — https://connect.ebsco.com/s/article/EBSCO-eBook-Accessibility-Guide?language=en_US — vendor guidance on text size, spacing, OpenDyslexic/accessible fonts, TTS with on-screen highlighting.
- IDEAL dyslexia-friendly ebook reader (ASSETS 2012) — https://www.changedyslexia.org/publications/pdfs/2012-ASSETS-Ideal%20ebook%20reader%20dyslexia.pdf — research prototype; **moderate/old but relevant for customization**.

**Observed features:**
- Ebook readers treat reading as a **long-form surface with durable personal state**: reading position sync (Librera, KOReader, Kindle), progress display options omitting pressure (Kindle can set progress to None), typography/spacing/width, reading modes, notes/highlights/bookmarks, dictionary/translation, TTS with highlighting, and table-of-contents/footnote navigation.
- **Typography and accessibility:** Librera offers font/background/theme controls, custom CSS, day/night, tap zones, and many reading modes; KOReader is known for deep typography (margins, line spacing, fonts, hyphenation). Research supports a few well-designed **presets** (COR themes) plus accessible spacing/larger text rather than only infinite sliders. Kindle offers OpenDyslexic and font-size/page-colour/margin/layout options.
- **Annotations and export:** Librera supports bookmarks, annotations, EPUB3 TOC; KOReader supports highlights with styles, notes, search within highlights/notes, and export plugins; Kindle has a Notebook with export/share. These are mature knowledge features, but social/popular highlights and rainbow categories add pressure or noise.
- **Reading modes and automation:** Librera has scroll, book, and musician/auto-scroll modes; KOReader has progress statistics and reading-speed estimates. Auto-scroll and speed/RSVP modes conflict with Calmfeed's calm, non-automated attention stance; reading statistics can create guilt or goals.
- **Time/progress estimates:** Kindle offers Time to Read (time left in chapter/book) and can disable progress; many readers value knowing length before starting. The same information can also cause avoidance ("83 min — close it"), so presentation matters. Word count/read time as quiet metadata is a user-requested design choice, not a proven calm default.
- **TTS and accessibility:** EBSCO/Librera/KOReader support read-aloud with adjustable speed and highlighted text; research on dyslexia and accessibility supports TTS as an alternative reading mode. Background playback and media controls need careful non-notification treatment.
- **Link-only feeds:** Many RSS items are title + link + commentary rather than full articles; ebook readers do not face this content-source shape. Word count/read time must be omitted when no content is available (OQ-43).

**Implications for Calmfeed:**
- Add **Reading settings** in Account with a live preview, presets, type/spacing/width, accessible option, progress visibility, and configurable immersive tap-to-toggle.
- Use **word count and estimated reading time** as quiet card/Reader metadata when content is available, never as countdowns, time-left, goals, streaks, or statistics; omit for link-only/truncated content.
- Add **outline (Contents)** and **footnote handling** for long articles.
- Keep **highlights/notes with export** and **search within/across saved articles** as later directions (user deferred them); search is a future reading-quality feature.
- Do not copy reading stats, streaks, goals, auto-scroll, RSVP speed-reading, or rainbow/popular highlights. Link-only feeds remain a recorded future design item (OQ-43).

---

## Product landscape patterns

These observations are about user-facing features and patterns, not technology choices.

### FreshRSS (current backend context)

- Labels/tags for articles, filter actions (auto mark read / favourite / label), user queries (saved searches), categories, feed visibility/priority, OPML import/export, extensive per-feed settings, and a "Phantom Obligation" option to hide unread badges (added 1.30).
- **Implication:** readers who choose FreshRSS expect power and control. Our app must make the common path calm and beautiful while keeping advanced feed options reachable through progressive disclosure (Add feed → More options); FreshRSS tags/labels remain unexposed in the initial design (OQ-44).

### Capy Reader

- Offers selectable **Unread Badges**: exact count, simple dot, or hide; per-feed badge visibility in simple mode. Supports labels and label editing.
- **Implication:** count-free display is a proven user desire; our default goes further — no unread counts anywhere — while keeping reading state and quiet progress visible per card.

### FeedFlow

- Cross-platform simple timeline; Settings → Appearance offers **hiding unread counts**; swipe actions for mark read/unread, bookmark, open in browser; read-later via bookmarks; blocked words; minimal chronological feed.
- **Implication:** hiding counts and swipe gestures are understood patterns; gestures need visible alternatives and onboarding. Our separate Dismiss, Read later, Favourites, and reading-progress states must be clearly distinguishable from one generic bookmark pile.

### Readwise Reader

- Separates **Feed** from **Library** with triage locations (Inbox, Later, Archive, Shortlist). New items are triaged to later/archive.
- **Implication:** triage is valuable, but a counted inbox and mandatory queue add obligation and maintenance. Calmfeed uses explicit states instead: Dismiss (only on Dismissed), Read later (explicit Later queue with Read later + In progress), Favourites (starred shelf), and three reading states (unread, in progress, read) with quiet resume. No counted inbox.

### Miniflux

- Minimalist, opinionated, mobile PWA reader. Supports OPML import, categories and bookmarks, rule-based filtering to block/keep articles by title, URL, content, author, tags, or date — globally or per feed; full-text extraction; keyboard shortcuts; optional touch gestures.
- **Implication:** power users value content control rules and concise reading UI. Our roadmap includes faceted per-feed rules with preview/transparency (Tier 2 in [Content controls](experience/content-controls.md)); first release keeps manual controls simple.

### Feedly

- Mute filters / keyword filtering to remove unwanted topics; popular for reducing noise.
- **Implication:** demand for reducing noise exists, but automatic filtering can be opaque. Our design insists rules be visible, previewable, editable, and opt-in; nothing is auto-dismissed without the reader's explicit setup.

### Feed reader extensions and community patterns (observed product behaviors)

- **In-context filtering** from an article (author/title/keyword/tag) into per-feed rules is a recurring desire; in existing tools "hide" typically means *mark as read*, not a separate hidden state.
- **Automatic tagging** of incoming articles (rules, LLM or embedding-based) is an emerging expectation; tags are often per-feed or tag-only, with limited cross-feed management.
- **Calm UI tweaks/compact themes/tag sidebars** are popular but mostly incremental; none reimagines the core reading and triage interaction.
- **Implication:** our distinct Dismiss/Later/read-state model addresses gaps; tags and auto-tagging are deferred from the initial design (OQ-44) pending research-backed presentation and editing.

---

## Settled value choices

These are deliberate choices, not empirical claims. See [Decisions](decisions.md) for the canonical list.

| Choice | What research says | What Calmfeed does |
| --- | --- | --- |
| **No unread counts** | Many RSS users value counts (Feeder 2020 self-selected); no direct evidence counts harm wellbeing; badge evidence mixed; dots vs numbers untested. No-count is a values choice with an audience cost. | Keep no counts anywhere. Test awareness of what's new and felt pressure. |
| **No notifications** | Interruptions and unpredictable alerts cost attention; batching helps. But notification-off trials showed no automatic drop in checking and sometimes more FOMO/anxiety. | Keep no notifications of any kind. Do not claim a proven wellbeing cure. |
| **Manual-only refresh** | User-initiated change fits autonomy guidance (COGA 4.9.1); platform norms and Apple HIG expect auto-refresh; pull-to-refresh alone risks WCAG 2.5.7/2.1.1 failure and hiddenness. | Keep no auto-refresh; add visible Refresh control, `r` shortcut, status feedback, optional pull-to-refresh (OQ-38 resolved). |
| **Read later & reading progress** | Read-it-later research describes deliberate deferral as a save model; progress/resume is a valued reading feature; hidden bookmark queues are rarely retrieved. No direct test of the exact three-state + Later model yet. | Explicit Later queue + three-state reading (unread / in progress / read) + quiet resume; one-viewport start threshold to validate (OQ-42). |
| **Warm low-chroma visuals** | Low chroma and low complexity support calm and first impressions; warm backgrounds help reading; warm hues themselves skew high-arousal and monochrome preference varies. | Keep warm low-chroma direction; treat warmth as comfort/brand choice; verify contrast and dark mode separately. |
| **Word count & read time** | Utility reading metadata; ebook readers commonly show length/time, but estimates can invite avoidance or pressure; no direct test of Calmfeed presentation yet. | Show quiet metadata on cards when it fits and in Reader; never countdowns/time-left/reading stats; user-requested. |
| **Reading settings** | Reading-theme research supports presets plus accessible spacing/font options; ebook readers show demand for typography control and progress visibility. | Account → Reading settings with live preview, presets, accessible font/spacing, progress visibility, immersive mode. |
| **Automatic tags** | Tags can confuse users; algorithmic tags can be subjective/biased; same-name cross-feed coherence is unsupported. | Removed from initial design (OQ-08 resolved); deferred under OQ-44 until a research-backed presentation/editing direction exists. |

---

## Synthesis: what we adopt, adapt, and reject

| Pattern | Decision |
| --- | --- |
| No unread counts | **Adopt fully as a value choice** — no counts anywhere, subtle per-card read state; acknowledge audience cost. |
| Flat river of all posts | **Adapt** — single newest-first Feed, with user-chosen First X per feed and source inclusion, plus Source view. |
| Last N per source / hybrid view | **Adapt** — First X per feed control, default off/All, per-source presets, Source view escape hatch. |
| Subscription levels / batching | **Later direction** — map into Tier 3 controls once first-release controls are validated. |
| Triage/archive | **Adapt** — Dismiss is a durable distinct state; Dismissed page recovers; read later is an explicit Later queue; reading has three states with quiet resume; no counted inbox. |
| Starred/Favourites | **Adopt** — explicit library; independent of reading state, progress, read later, and dismiss; visible on Favourites page. |
| Filter rules | **Adopt as transparent future tier** — faceted rule builder, preview, suggestions, opt-in. |
| Automatic tagging | **Defer** — removed from initial design (OQ-08 resolved); follow-up under OQ-44 after research-backed presentation/editing direction. |
| Onboarding tours / feature promos | **Reject** — minimal, skippable, value-first; no Welcome principle strip; gesture hint once on first populated list; Help recallable. |
| Unread badges/dots with counts | **Reject counts**; read style per card only. |
| Visual customisation during onboarding | **Reject** — later in settings if needed. |
| Counted inbox / mandatory read-later queue | **Reject** — no unread counts; Later is optional and explicit, not a mandatory queue. |

---

## Open research questions

1. Does Calmfeed's no-count/no-notification promise actually reduce felt pressure and support return after a break for current RSS users and lapsed/casual readers? Measure awareness of what's new, trust, sense of control, satisfaction, and return behaviour — not engagement.
2. Does the explicit Later queue + three-state reading model (OQ-39) work in practice? Test comprehension, accidental opening, cap interaction, retrieval, and whether In progress feels helpful rather than like a todo list. This is important to get right (OQ-42).
3. Can people tell when content is stale or refresh worked with no ambient freshness cue? Compare no cue vs transient action feedback, and test the mobile Refresh control with keyboard, screen-reader, and motor-impaired users.
4. What refresh status copy is clearest: "Up to date", "No new articles", or something else? Does any wording become a perceived freshness cue?
5. What First X default and control presentation works: Everything default, First 5 default, or per-feed defaults? Is active control status in Feed helpful or noisy? How do caps interact with read-later and Restore feedback?
6. Does Dismiss match users' mental model when it removes a card from Favourites, Later, and Source views? Is Dismissed recoverable enough, or does it need search/context later?
7. (Deferred — OQ-44) How do readers understand automatic tags? Does a provenance/correction affordance increase trust? Is cross-feed tag merging reliable enough to claim "same tag = same concept"? Tags are not part of the initial design.
8. Which swipe mapping causes fewest accidental actions, especially right-swipe Read later and contextual Restore on Dismissed, now that Star is a visible button?
9. Does the simplified onboarding (no principle strip, no S-18 choice/hint) feel complete and premium? Is the first-populated-list gesture hint noticed, understood, and dismissed appropriately? Is Help findable later?
10. Which accent hues (if any) are calm and meet contrast, or should Attention/Caution rely on shape/text only?
11. Which reading typeface performs best for sustained reading in light and dark at mobile sizes?
12. How should dark mode adapt reading typography and surfaces so measured performance and preference are both reasonable?
13. Which motion tiers and durations feel calm for large sheets and list changes without slowing interaction?
14. What curated source-discovery experience reduces the "where do I find feeds?" barrier without adding ranking or pressure? (OQ-40.)
15. Should privacy/no-tracking be prominent in onboarding and settings, and does sharing remain an explicit non-goal?
16. How should reading-start and finish detection be calibrated across article lengths, images, footnotes, and assistive scrolling (OQ-42)?
17. Does quiet word count/reading time on cards help readers decide without creating avoidance or pressure? Test card density, compact formatting, and whether Read time/word count should be hideable.
18. Which reading presets and accessible typefaces/spacing work best in light/dark at mobile sizes, and do preset defaults match readers' adjustments?
19. Do outline and footnote interactions work for long articles without adding clutter or losing position?

---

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
- https://doi.org/10.1177/0961000620949652
- https://www.science.org/doi/10.1126/science.abp9364
- https://yougov.com/en-us/articles/55416-frequent-social-media-users-are-more-likely-to-prefer-the-algorithm-to-chronological-feeds
- https://doi.org/10.1145/2207676.2207754
- https://doi.org/10.1145/238386.238530
- https://doi.org/10.1145/1054972.1055068
- https://dl.acm.org/doi/10.1145/1180875.1180941
- https://dl.acm.org/doi/10.1145/2556288.2557013
- https://doi.org/10.1093/iwc/iwu048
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
- https://developer.apple.com/design/human-interface-guidelines/tab-bars
- https://developer.apple.com/design/human-interface-guidelines/accessibility
- https://developer.apple.com/design/human-interface-guidelines/gestures
- https://developer.apple.com/design/human-interface-guidelines/progress-indicators
- https://developer.apple.com/design/human-interface-guidelines/dark-mode
- https://m3.material.io/components/badges/guidelines
- https://m2.material.io/design/color/dark-theme.html
- https://m3.material.io/styles/motion/easing-and-duration/applying-easing-duration
- https://spectrum.adobe.com/foundations/motion/motion-fundamentals
- https://www.nngroup.com/articles/indicators-validations-notifications/
- https://www.nngroup.com/articles/transactional-notifications/
- https://www.nngroup.com/articles/mobile-app-onboarding/
- https://www.nngroup.com/articles/onboarding-tutorials/
- https://www.nngroup.com/articles/mobile-instructional-overlay/
- https://www.nngroup.com/articles/active-user/
- https://www.nngroup.com/articles/progressive-disclosure/
- https://www.nngroup.com/articles/mobile-usability-2nd-study/
- https://www.nngroup.com/articles/contextual-swipe/
- https://www.nngroup.com/articles/dark-mode
- https://www.nngroup.com/articles/animation-duration/
- https://www.nngroup.com/articles/serif-vs-sans-serif-fonts-hd-screens/
- https://baymard.com/research-articles/line-length-readability
- https://www.w3.org/WAI/WCAG22/Understanding/keyboard.html
- https://www.w3.org/WAI/WCAG22/Understanding/pointer-gestures
- https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements
- https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html
- https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html
- https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html
- https://www.w3.org/WAI/WCAG22/Understanding/visual-presentation.html
- https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
- https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
- https://www.w3.org/WAI/WCAG22/Understanding/text-spacing.html
- https://www.w3.org/WAI/WCAG22/Techniques/general/G215
- https://www.w3.org/TR/coga-usable/design_guide.html
- https://developer.android.com/develop/ui/views/touch-and-input/swipe/add-swipe-interface
- https://www.lukew.com/ff/1643/mobile-design-details-pull-to-refresh
- https://ui-patterns.com/patterns/pull-to-refresh
- https://doi.org/10.1145/3343055.3359713
- https://doi.org/10.1145/3313831.3376583
- https://doi.org/10.1145/3555130
- https://doi.org/10.1145/3173574.3173590
- https://doi.org/10.1145/3544549.3585858
- https://doi.org/10.1080/10447318.2024.2402119
- https://doi.org/10.1145/1978942.1979039
- https://pmc.ncbi.nlm.nih.gov/articles/PMC3587461/
- https://www.humancomputation.com/2020/assets/2020/wip_demos/HCOMP_2020_paper_76.pdf
- https://arxiv.org/abs/2509.19615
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
- https://doi.org/10.1016/j.ijhcs.2024.103257
- https://doi.org/10.1093/jcr/ucaf037
- https://www.freshrss.org/
- https://capyreader.com/ and https://jocmp.com/2026/02/08/simple-unread-badges/
- https://feedflow.dev/faq
- https://docs.readwise.io/reader/docs/faqs/adding-new-content and https://readwise.io/read
- https://miniflux.app/features.html and https://miniflux.app/opinionated.html
- https://feedly.com/blog/new-features/posts/feedly-ai-and-mute-filters
- Public FreshRSS extension catalog and community extension descriptions (observed as product behaviors: in-context filters, automatic tagging, tag sidebars, reading themes).
