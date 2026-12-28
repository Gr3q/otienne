# 13 — Visual design system

This document defines the visual design requirements for Calmfeed. It is **platform- and framework-agnostic**: it describes tone, colour, themes, typography, spacing, motion, and visual states without specifying design tokens, typefaces, CSS, component libraries, or implementation choices.

Interaction behaviour is in [06-ux-interaction-spec.md](06-ux-interaction-spec.md); screen layouts are in [07-screen-specs.md](07-screen-specs.md); the research supporting typography and readability is in [11-research-and-references.md](11-research-and-references.md).

---

## 1. Character

The visual system should feel **quiet, warm, editorial, and steady**:

- Calm comes from restraint, whitespace, contrast, and continuity — not decoration or colour.
- The interface recedes so article titles and reading are the focus.
- Motion explains change gently without making the reader wait.
- Light and dark modes are equal citizens; neither feels like an afterthought.

---

## 2. Colour and tone

### 2.1 Monochrome chrome

| ID | Priority | Requirement |
| --- | --- | --- |
| VIS-01 | P0 | All app chrome — surfaces, backgrounds, navigation, controls, icons, text, borders, focus indicators, and state indicators — uses only black, white, and shades of gray. No hue is used for chrome, navigation selection, primary buttons, starred/read/dismissed states, or feature areas. |
| VIS-02 | P0 | The grayscale is **warm and low-chroma** (paper-like in light mode; warm charcoal in dark mode), never blue-tinted or clinical. Large fields use warm near-black and near-white rather than stark pure black/white. Tone roles distinguish page background, elevated surface, secondary/soft surface, hairline border, primary/secondary/tertiary text, and inverse text. |
| VIS-03 | P0 | The only regular colour in the app comes from **user content**: article images in the Reader and source favicons on cards/controls. Content colour is not tinted or forced monochrome, and images are not inverted in dark mode. No decorative colour, gradients, or colour blocks are added by the app. |

### 2.2 Sparse functional accents

| ID | Priority | Requirement |
| --- | --- | --- |
| VIS-04 | P0 | Up to two low-chroma functional accent roles are reserved for rare moments, never decoration or routine chrome:<br>**Caution** — destructive operations and error/warning emphasis (for example Reset presentation settings, sign-out confirmation, destructive confirmations in later releases, refresh-failure banner).<br>**Attention** — a rare nudge in a flow or a transient emphasis (for example the onboarding primary action, a one-time hint, the "New articles" indicator).<br>Accents apply only to small elements (icon, label, hairline border, soft tint, compact marker), never large surfaces or body text. At most one accented element appears on a screen. Every accent use is paired with text, icon, or shape so meaning never depends on hue. Primary buttons outside rare nudges stay monochrome. Exact hues and whether both accents are adopted are pending review (OQ-35); no accent is introduced without research/validation for calmness and contrast. |

### 2.3 Non-colour state cues

| ID | Priority | Requirement |
| --- | --- | --- |
| VIS-05 | P0 | Read/unread, starred/unstarred, selected/unselected, play/paused, on/off, pending, and disabled states remain distinguishable without colour: through fill vs outline, icon shape, weight, tone contrast, position, and visible labels/text equivalents. No state is signalled by colour alone in either theme. |

---

## 3. Light mode, dark mode, and override

| ID | Priority | Requirement |
| --- | --- | --- |
| VIS-06 | P0 | The reader can choose **System (default)**, **Light**, or **Dark** in Account/Settings under Appearance. While System is active, the app follows the OS/appearance setting live without restart. The choice is never asked during onboarding, is remembered per reader, and follows the same preference persistence and sync rules as other preferences ([12-backend-seam.md](12-backend-seam.md)). |
| VIS-07 | P0 | The selected theme is applied before first paint so there is no flash of the wrong theme on launch, reload, or navigation. System status bar styling, PWA theme colour, splash screen, home-screen appearance, and the offline shell all match the active theme. |
| VIS-08 | P0 | Dark mode preserves the same hierarchy, tone roles, and state clarity as light mode. Depth uses surface tone and hairline borders rather than heavy shadows. Text/background contrast meets WCAG AA in both themes; read-state text stays legible; images are not inverted or washed out; focus rings and pending indicators remain clearly visible. Theme changes switch calmly (short crossfade or instant with reduced motion), never with a flash. |

---

## 4. Typography

Typography supports two jobs: **controls and scanning** (UI) and **sustained reading** (article titles and body).

| ID | Priority | Requirement |
| --- | --- | --- |
| VIS-09 | P0 | Interface text — navigation, labels, buttons, metadata, forms, tags, and system messages — uses a clear, highly legible **sans-serif** with a restrained hierarchy of sizes and weights. Titles are sentence case; uppercase is limited to small labels/eyebrows. Text is never set in a decorative or low-legibility face. |
| VIS-10 | P0 | Article titles in lists and the Reader, and article body text, use a distinct **readable text face** separate from the UI sans (the mocks use a serif direction). The typeface is chosen for sustained reading and tested at real mobile sizes, weights, and in both themes; no serif-vs-sans category advantage is assumed ([11-research-and-references.md](11-research-and-references.md)). Final face selection is OQ-36. |
| VIS-11 | P0 | Reading text is comfortable and accessible: left-aligned (never justified), body line length controlled to roughly 50–75 characters on wide layouts and never above 80 (40 for CJK), generous line spacing (at least 1.5 for body blocks), clear paragraph spacing, and responsive reflow. System/browser text scaling up to 200% works without horizontal scrolling and without clipping controls. Muted and read-state text still meets AA contrast. |

---

## 5. Layout, spacing, shape, and depth

| ID | Priority | Requirement |
| --- | --- | --- |
| VIS-12 | P0 | Layout is single-column on phones with generous whitespace, comfortable side margins, consistent vertical rhythm, and clear grouping through spacing before borders. Cards and controls never feel dense or cramped; touch targets are at least 44×44 px. Desktop/tablet uses a centred reading-width column with whitespace, not extra panels. |
| VIS-13 | P0 | Surfaces use a small, consistent family of rounded shapes: rounded cards and inputs, pill-shaped tags and segmented controls, top-rounded sheets, and larger radii for dialogs. Depth is conveyed first by surface tone and hairline borders; shadows are soft and minimal. Nested radii stay concentric. No glassmorphism, heavy blur, bevels, or decorative texture. |
| VIS-14 | P0 | Icons come from one monochrome line family with consistent stroke weight and optical size. Active/selected/starred states use a filled or heavier variant; inactive states use outline. Icons are paired with labels or accessible names where meaning is not universal. No emoji as UI icons. |
| VIS-15 | P0 | Onboarding and empty-state illustrations use the same monochrome line language as icons (simple geometric/line diagrams). No stock photography, coloured spot illustrations, or decorative gradient blobs. Article images and favicons are the only content imagery. |

---

## 6. Motion and transitions

Motion exists to show **continuity and cause-and-effect**, not to decorate or delay.

| ID | Priority | Requirement |
| --- | --- | --- |
| VIS-16 | P0 | Nothing pops in or vanishes abruptly. Every appearance, removal, movement, or state change is transitioned — including cold start to first composed screen, skeleton to content, cached content appearing, new cards arriving, cards leaving/returning after Dismiss/Restore/Undo, Show read toggling, sheets/dialogs/snackbars, Reader open/close, pushed screen navigation, tab changes, star fill, read-state dimming, and theme switches. |
| VIS-17 | P0 | Transitions stay **calm but not slow**. Input feedback is immediate and never waits for an animation; animation never blocks taps, typing, scrolling, or navigation and is always interruptible. As provisional guidance (not tokens): micro-feedback around 100–150 ms, standard transitions around 180–240 ms, and large surfaces up to about 300 ms. Easing is smooth and decelerating on entry, slightly faster on exit; no bounce, overshoot, spring wobble, or elastic loops. |
| VIS-18 | P0 | Choreography is consistent: sheets slide from their edge with the scrim fading; dialogs fade with minimal lift/scale; pushed screens slide horizontally and reverse on Back; tab/list changes crossfade or settle without large travel; removals collapse/fade and undo reinserts calmly; the scrim fades concurrently. Nothing moves the reader's scroll position unless they explicitly request it ("New articles"). |
| VIS-19 | P0 | Forbidden motion: ambient/looping animation, autoplay, parallax, confetti, flashing, shimmering or pulsing skeletons, smooth-scrolling that hijacks the reader, and animated backgrounds. Loading skeletons are static or very subtle and crossfade to content. |
| VIS-20 | P0 | **Reduced motion:** when the system requests reduced motion, movement is replaced by instant state changes or short fades. Direct manipulation still tracks the finger during a swipe, but commit/removal does not slide or collapse; theme changes and dialogs switch instantly/fade. No information or task completion depends on seeing an animation. |

---

## 7. Interactive states and overlays

| ID | Priority | Requirement |
| --- | --- | --- |
| VIS-21 | P0 | Every interactive element defines rest, hover (pointer-capable devices only), pressed, focus, selected, disabled, pending, and error states. Pressed feedback is immediate and subtle (tone shift or slight scale). Focus is always visible with a high-contrast focus ring (at least 2 px, offset or halo) in both themes, including inputs, cards, chips, switches, and sheet controls. Disabled controls remain legible and are not suggested to be interactive. |
| VIS-22 | P0 | Overlays use a plain translucent neutral scrim with no heavy blur. Sheets are anchored to their edge with a visible drag/close affordance; dialogs are centred with clear title and action labels; snackbars are inset above the bottom navigation and never cover the primary action. Overlays trap focus, close on Escape/back or scrim tap where safe, and return focus to their opener. No blocking modal spinner exists. |
| VIS-23 | P0 | System surfaces match the design system: status bar, safe areas, keyboard-avoiding sheets, PWA title/theme colour, offline banner, and empty/error states all use the active theme's tones. Article images scale responsively, respect max width, keep layout stable while loading, and show a calm fallback if unavailable. Favicons fall back to a monochrome initial when missing. |

---

## 8. Accessibility summary

- WCAG AA contrast for text and UI in both themes; states never rely on colour alone (VIS-02, VIS-05, VIS-08, VIS-21).
- Focus ring visible on every interactive element; logical order; overlays trap and return focus (VIS-21, VIS-22).
- Text scaling to 200% without horizontal scroll or clipped controls; readable measure and spacing (VIS-11).
- Reduced motion respected for all transitions; direct manipulation preserved (VIS-20).
- Minimum 44×44 px targets; icons have labels or accessible names (VIS-12, VIS-14).
- Content images retain alt text/fallbacks; missing favicons do not break layout (VIS-03, VIS-23).

---

## 9. Review notes and mock coverage

- Accent roles and candidate hues are proposals awaiting confirmation (OQ-35). The mocks show a muted ochre Attention accent (onboarding primary actions only) and a muted clay Caution accent (Reset presentation settings and refresh-error banner only); everything else is warm monochrome.
- Content typeface direction is pending confirmation (OQ-36); mocks illustrate the serif reading direction.
- Visual mocks are in [mocks/index.html](../mocks/index.html). A **Preview dark theme** switch at the top of the gallery switches every mock between light and dark. Representative dark frames are M-24 (Feed), M-25 (Reader), and M-26 (Feed controls).
- Theme toggle placement and the exact wording in Account/Settings are proposed as **Appearance: System / Light / Dark**.
