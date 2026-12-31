# Visual research

Sources, implications, and separation of observed evidence from proposals for visual direction, typography, reading surfaces, tokens, and tooling. Canonical visual requirements live in the [design system](design-system.md) and [visual ethos](ethos.md); proposals and unvalidated items are flagged. Product and UX research lives in [product and UX research](../../ethos/research.md), experience and reading research in [experience research](../../experience/research/README.md), and technical research in [technical research](../technical/research/README.md). All URLs used across sections are consolidated at [Source links](#source-links).

## Visual system: colour, themes, typography, and motion

**Sources:** Valdez & Mehrabian 1994 (lab; saturation/brightness strong, hue weak); Wilms & Oberfeld 2018; Jonauskaite & Mohr 2025 review (132 articles/42,266 participants; emotion associations); Reinecke 2013 (548 participants/450 sites; complexity/colorfulness first impressions); Reinecke & Gajos 2014 (2.4M ratings cross-cultural); Rello & Bigham 2017 (341 participants backgrounds); Piepenbrock 2013/2014, Dobres 2017, Palmen 2023 (459 participants; polarity/evidence); Arditi & Cho 2005 (no serif rate difference); Minakata & Beier 2022 (serif × stroke contrast); NordiCHI 2016 light-weight eye tracking; Aleman 2018 (n=7; emerging); Chang 2015 (strong evening eReader light/sleep, not dark/warm UI test); NN/g Budiu 2020 dark mode/Laubheimer animation duration/Nielsen serif/NN/g Skeleton Screens 101; Baymard line length; Apple HIG dark mode; Material dark theme/motion; Spectrum motion; Ge 2024 animation fluency; Ding & Kyung 2025 wait animations; Schaeffer & Blyth-Hill 1993 (AIC BPG Annual 12; CIELAB D65 10° of aged/stained paper samples); Stephens et al. 2007 (AIC BPG Annual 26; 40 naturally aged European papers 1477–1793, yellowness index).

**Observed:** low chroma/low complexity support calm: saturation strongest arousal driver/negative pleasantness (Arousal=−.31B+.60S; Pleasure=.69B+.22S); saturated colours high-arousal; low visual complexity/colorfulness predicted better first impressions → monochrome chrome, sparse accents, max one accented element/screen, restrained cards. Warm backgrounds help reading (peach/orange/yellow better than cool), but warm=calm not established: yellow/orange associated positive high-arousal, blue/green positive low-arousal, grey negative low-arousal, black negative high-arousal; low chroma/light tone does calm work; warmth is brand/comfort choice keep subtle. Aged paper is a light warm ivory, not brown: measured samples give L*≈94–96, b*≈8–12 (Whatman 1956 aged L*95.15 a*−0.20 b*9.88 ≈ #F9F0DE; stained L*94.41 a*−0.05 b*11.88 ≈ #F9EED8; Whatman #1 stained L*94.90 a*0.60 b*7.81 ≈ #F8EFE1; Kenaf aged L*89.72 a*1.87 b*10.35 ≈ #EEE0CE); 40 naturally aged 15th–18th-century European papers split into light specimens YI 9.2–18.1 and dark specimens YI 16.7–38.6. Higher yellowness/darker samples drift toward tan/brown and should not carry light surfaces. Monochrome preference not universal (varies gender/education/culture) — defensible default not objectively best. Dark mode not performance-equal: positive polarity (dark text/light) outperforms for acuity/proofreading across ages, especially small text; some low-vision cloudy-media users do better dark; subjective dark comfort; longer-term benefits weak; don't claim sleep/myopia benefits. Pure black/white avoidance is convention not universal (Material dark grey; iOS black base/lighter surfaces); avoiding pure black/white reduces halation/glare not mandatory. Serif-vs-sans inconclusive: no rate difference; Nielsen no clear speed advantage; Minakata stroke-contrast-dependent; light/ultralight weights reduce legibility/cognitive load esp. dark (NordiCHI); measure/leading/contrast/alignment carry readability. Motion: ~100–150ms micro, ~180–240ms standard, ~300–400ms large, exits shorter; decelerate in/accelerate out; interruptible; <~500ms; large sheet ~400ms; moderate-speed wait animations perceived shorter than none/slow/fast (wait context); banning bounce/overshoot brand choice; ambient loops/scroll-jack attention-capture (WCAG 2.3.3/reduced motion). Contrast/spacing floors: AA 4.5:1 normal/3:1 large-UI; muted/read states meet computed contrast not low opacity; WCAG 1.4.12 spacing overrides (line-height 1.5/paragraph 2em/letter .12em/word .16em) without clipping; accents need chroma caps/contrast checks. Dark mode separately: off-white on warm charcoal, no thin weights, desaturated accents, tone elevation; test low-vision/astigmatism speed/comprehension not preference. Don't animate restored content; animate changes not cached content on resume.

**Implications:** warm low-chroma direction with measured chroma/lightness + AA contrast both themes; warmth brand not calm claim; light theme anchored to measured aged-paper samples as a light tint near white (field L*≈98, between near-white Whatman #1 aged and aged Whatman 1956 samples), with near-white raised surfaces, soft surfaces/lines from the same samples, AA contrast checked (not beige/brown); dark mode separate test speed/comprehension/Increase Contrast/no thin reading weights; choose typeface by mobile reading test not category; motion tiers above + reduced-motion parity; test accent hues contrast/calm or rely on non-colour cues. New feed cards use a short decelerating opacity/settle entry while existing cards transition position in the standard tier only when new arrivals are fewer than a screenful of cards (estimated from list height / 148px card height; about 142px spacing over 240ms puts one card at ~1.0k px/s, two at ~2.0k px/s, three at ~3.1k px/s); once arrivals fill a screen or more, the list crossfades instead of moving faster. Restored content stays still, and reduced motion removes movement.

**Skeleton motion decision (unvalidated):** VIS-19 initially forbade pulsing skeletons outright; direct skeleton-specific evidence is limited. Moderate-speed wait animations have been found to reduce perceived waiting time compared with static/blank feedback (Ding & Kyung 2025), while NN/g notes animated skeletons can signal activity but also distract or cause accessibility problems, and WCAG 2.2.2 requires pause/stop/hide for automatically moving content lasting more than five seconds alongside other content. The current corpus therefore allows one slow, low-contrast skeleton opacity pulse (no shimmer), stops it under reduced motion, and keeps the rule provisional until tested for calm and perceived loading.

## Reading surfaces and ebook-reader patterns

**Sources:** Librera features/modes/changelog; KOReader user guide; Amazon Kindle notes/highlights export + customization; COR Reading Themes CHI 2024 (hundreds of readers; strong for few presets Compact/Open/Relaxed, not endless sliders alone); dyslexia readable text 2015 (larger text/char spacing improved speed with/without dyslexia); EBSCO eBook accessibility guide (text size/spacing/OpenDyslexic/TTS highlighting); IDEAL dyslexia ebook reader ASSETS 2012 (moderate/old; customization).

**Observed:** ebook readers treat reading as long-form surface with durable personal state: position sync (Librera/KOReader/Kindle), optional progress display omitting pressure (Kindle None), typography/spacing/width, reading modes, notes/highlights/bookmarks, dictionary/translation, TTS highlighting, TOC/footnote nav. Typography/accessibility: Librera font/background/theme/CSS/day-night/tap zones/many modes; KOReader deep typography (margins/line spacing/fonts/hyphenation); research supports few well-designed presets + accessible spacing/larger text, not only infinite sliders; Kindle OpenDyslexic/font/colour/margin/layout. Annotations/export mature knowledge features; social/popular highlights/rainbow categories add pressure/noise. Reading modes: Librera scroll/book/musician auto-scroll; KOReader progress stats/speed estimates; auto-scroll/RSVP conflict calm non-automated stance; stats can create guilt/goals. Kindle Time to Read/time-left optional; many value length before starting; same info can cause avoidance ("83 min — close"); word count/read time quiet metadata user-requested not proven calm default. TTS/read-aloud with speed/highlighting supported; dyslexia/accessibility research supports TTS alternative; background playback/media controls need non-notification care. Link-only feeds: many RSS items title+link+commentary not full article; omit word count/read time when no content.

**Implications:** Reading settings Account live preview/presets/type/spacing/width/accessible option/progress visibility/configurable immersive tap; word count/read time quiet metadata only, never countdown/time-left/goals/streaks/stats, omit for link-only/truncated; add outline/Contents + footnote handling; keep highlights/notes export + search later (user deferred); no stats/streaks/goals/auto-scroll/RSVP/popular highlights; link-only future.

## Design tokens and design-system tooling

**Sources:** Design Tokens Community Group *Design Tokens Format Module 2025.10*, *Color Module 2025.10*, and *Resolver Module 2025.10* (Final Community Group Reports, 28 October 2025); W3C Design Tokens Community Group announcement; `@storybook/html` npm package and Storybook docs (Web components/HTML frameworks); Pattern Lab repository and site; Fractal repository; Penpot `.penpot` file format docs and Git integration feature request #10943; Tokens Studio remote storage docs; tailwindlabs *prettier-plugin-tailwindcss* README and `prettier-plugin-tailwindcss@0.8.1` (MIT).

**Observed:** DTCG 2025.10 is the first stable version of the vendor-neutral design-token format: JSON token files with `$type`/`$value`/`$description`, aliases; supported color spaces include sRGB, HSL, OKLCH and others, with an optional 6-digit `hex` fallback; the Resolver module models contextual values (such as light/dark themes) with sets, modifiers, and resolution order. Token compilers and tooling exist around the format (for example Style Dictionary). Plain HTML has no native component/include mechanism; component workbenches for HTML/CSS (Storybook for HTML and similar) require Node and a build/dev server. Pattern Lab is archived and no longer actively maintained (May 2026); Fractal's repository is archived. Design tools are not git-native for UI designs: Penpot exports a ZIP + JSON `.penpot` file, but its community notes git cannot produce meaningful diffs/merges for it, and a Git integration feature request is open. Tokens Studio can sync token JSON with Git providers, with Git sync on paid plans. `prettier-plugin-tailwindcss` 0.8.1 requires Prettier 3, resolves Tailwind v4 classes from `tailwindStylesheet` relative to its config, supports function-call class sorting through `tailwindFunctions`, must load last, and explicitly supports `prettier-plugin-svelte`.

**Implications:** document Otium tokens in DTCG 2025.10 format using HSL colour components (matching the mock styles, no hex fallback) and the Resolver module for light/dark themes; keep the design corpus canonical and drive implementation from approved designs, never the reverse. Adopt no design-system workbench or token build pipeline yet: the corpus stays static, mocks stay openable from disk, and token-pipeline/viewer options for the current Vite/Svelte app are tracked in OQ-43. Use `prettier-plugin-tailwindcss` after `prettier-plugin-svelte` with `src/app.css` and `cn`/`cva` configured so class order matches the app theme.

## Iconography

**Sources:** Iconify *Iconify for Tailwind CSS 4* docs and `@iconify/tailwind4@1.2.3` (MIT); Iconify *Phosphor* icon set and `@iconify-json/ph@1.2.2` (MIT); git history of `docs/foundations/visual/components/mocks.html`.

**Observed:** The original mock sprite icons first appeared in commit `7c18f4b` with no source or license note. Exact path comparison of that sprite against Feather, Heroicons, Lucide, Phosphor, Remix Icon, and Tabler icon sets found no matches. Iconify's Tailwind CSS 4 plugin generates CSS mask utilities for the icons referenced in source, so icons inherit `currentColor` and need no runtime network request. The app and static mock sprites now use Phosphor artwork, including filled variants for active/selected states.

**Implications:** Use `@iconify/tailwind4` with Phosphor (`ph`) for app icons, keeping logical app icon names in one local map. Phosphor supplies outline and fill variants for active/selected states and is MIT licensed. Static mocks embed the same Phosphor glyphs as inline SVG symbols so the design references and app share one icon family.

## Open research questions

1. Which accent hues calm + contrast, or shape/text only?
2. Best reading typeface sustained light/dark mobile?
3. Dark-mode typography/surfaces balancing measured performance/preference?
4. Motion tiers/durations calm for large sheets/list changes without slowing?
5. Best presets/accessible faces/spacing light/dark mobile; preset defaults vs adjustments?
6. Does a slow, low-contrast skeleton pulse reduce perceived wait without feeling distracting compared with static skeletons?

## Source links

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
- https://cool.culturalheritage.org/coolaic/sg/bpg/annual/v12/bp12-11.html
- https://cool.culturalheritage.org/coolaic/sg/bpg/annual/v26/bpga26-21.pdf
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
- https://iconify.design/docs/usage/css/tailwind/tailwind4/
- https://icon-sets.iconify.design/ph/
- https://www.npmjs.com/package/@iconify/tailwind4/v/1.2.3
- https://www.npmjs.com/package/@iconify-json/ph/v/1.2.2
- https://www.nngroup.com/articles/skeleton-screens/
- https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html
- https://www.gsb.stanford.edu/faculty-research/publications/optimizing-animation-speed-convex-effects-perceived-waiting-time
