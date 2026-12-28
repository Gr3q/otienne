# Themes

Light and dark theme token values in DTCG format, resolved through [`../tokens/tokens.resolver.json`](../tokens/tokens.resolver.json) with the `theme` modifier input: `light` (default) or `dark`. Theme files own theme-dependent colour roles and composite shadow tokens; theme-independent typography, layout, and motion live under [`../tokens/`](../tokens/README.md).

| File | Contains |
| --- | --- |
| [`light.tokens.json`](light.tokens.json) | Light theme colour and shadow roles |
| [`dark.tokens.json`](dark.tokens.json) | Dark theme colour and shadow roles |

Rules:

- Light and dark are separate themes with the same hierarchy and token names; dark is not an inversion of light. Components reference role tokens, never theme-specific names.
- Light direction is a calm aged-paper tint near white; dark is warm charcoal; depth comes from surface tone, hairlines, and restrained shadows ([design-system.md](../design-system.md), VIS-06–VIS-08).
- Attention and Caution accents are provisional and must pass AA contrast and calm validation before adoption.
- The **Appearance: System / Light / Dark** setting is product behavior ([design-system.md](../design-system.md), [requirements.md](../../../requirements.md)); these files define theme values only.
- Current values mirror the illustrative mock palette in `mocks/mock.css`; the app resolves these theme files through Terrazzo, while mock sync remains tracked in [OQ-43](../../../decisions.md).
