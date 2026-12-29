# Tokens

Structured visual design tokens in [DTCG 2025.10](https://www.designtokens.org/tr/2025.10/) format (Format, Color, and Resolver modules). These files are the token definitions of the design corpus; components and screens consume them, and approved designs are implemented from this corpus. The app generates its Tailwind v4 theme CSS from the resolver and theme files via Terrazzo during its build; `mocks/mock.css` still mirrors the same illustrative values by hand for the static mocks (sync tracked in [OQ-43](../../../decisions.md)).

## Files

| File | Contains |
| --- | --- |
| [`tokens.resolver.json`](tokens.resolver.json) | DTCG resolver document: base sets plus the `theme` modifier and resolution order |
| [`typography.tokens.json`](typography.tokens.json) | Font family stacks and illustrative composite type roles |
| [`layout.tokens.json`](layout.tokens.json) | Minimum target size, rounded-shape family, focus dimensions |
| [`motion.tokens.json`](motion.tokens.json) | Provisional motion durations |
| [`../themes/light.tokens.json`](../themes/light.tokens.json), [`../themes/dark.tokens.json`](../themes/dark.tokens.json) | Theme-dependent colour and shadow roles |

## Resolution

`tokens.resolver.json` declares a `theme` modifier with `light` (default) and `dark` contexts; both themes define every theme-dependent token, so either input resolves a complete set. Resolution order merges the typography, layout, and motion sets, then applies the chosen theme. Aliases (`{font.family.reading}`, etc.) resolve after merging. Theme values live only in the theme files; the base sets are theme-independent.

## Token rules

- **Roles, not palette ramps.** Token paths describe how a value is used (`color.background.surface`, `color.text.muted`, `typography.title.card`), so theme values can change without renaming tokens. No raw palette ramps exist because current values are illustrative and provisional.
- **Types in use:** `color` (DTCG HSL components `[h, s, l]`; alpha separate; the optional `hex` fallback is omitted so HSL is the single source value, matching the mock styles and keeping lightness/saturation directly adjustable), `shadow` (single or layered; embedded shadow colours also use HSL), `typography` (composite: family, size, weight, letter spacing, line height), `fontFamily`, `dimension` (px/rem), `duration` (ms). DTCG dimensions accept only px/rem, so letter spacing is stored in px at each role's font size.
- **Descriptions carry intent.** `$description` states the role; component docs reference token paths instead of copying values.
- **Provisional values:** the light/dark palette follows the measured aged-paper / warm-charcoal direction ([design-system.md](../design-system.md)); Attention and Caution hues are provisional pending AA contrast and calm validation; reading families and sizes are illustrative pending sustained-reading validation; motion durations use provisional upper values of the VIS-17 ranges plus a slow skeleton pulse cycle; corner radii are illustrative values from the mocks.
- **Easing stays a rule, not a token value:** decelerating entry, slightly faster exit, no bounce/overshoot/spring, interruptible ([VIS-17/VIS-18](../design-system.md)).
- **Not yet tokenised:** spacing scale and responsive breakpoints. VIS-12/VIS-13 define the direction; components document spacing relationships until a spacing scale is agreed.
- **Accessibility constraints are not tokens:** WCAG AA contrast in both themes, states never colour-only, targets ≥44×44px, visible focus, reduced motion, and 200% text scaling are requirements in [design-system.md](../design-system.md) and [requirements.md](../../../requirements.md).

## Mock mapping and exclusions

`mocks/mock.css` is the illustrative stylesheet for the static mocks. It mirrors these values by hand for the static mocks; the app consumes these files directly via Terrazzo ([OQ-43](../../../decisions.md)). Where the two disagree, these token files and the design corpus are canonical and the mock needs updating.

Mock presentation chrome and sample content are **not** design tokens: mock page/header/gallery/legend/directory styles, the theme preview switch, the phone bezel and status bar (`--page`, `--phone`, `--shadow-phone` and similar), the illustrative favicon palettes (`--fav-*`) that stand in for user content, and the unused `--scrim` preview value in `mock.css`. The mocks remain visual references; content colour is user content, never chrome.
