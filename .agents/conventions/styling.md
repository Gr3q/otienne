# Styling conventions

- **Use Tailwind 4 utilities in markup.** Avoid custom CSS unless utilities genuinely cannot express what you need (for example focus rings inside clipped controls or expanded hit areas).
- **Use token-backed utilities.** Prefer theme utilities such as `bg-background-surface`, `text-text-primary`, `rounded-control`, `shadow-card`, and `duration-(--motion-duration-micro)` over arbitrary values or raw CSS values. Use `(--var)` only for tokens outside a Tailwind namespace or for fallbacks.
- **Use canonical Tailwind syntax.** Prefer dynamic scale utilities (`min-h-11`, `gap-1.25`, `font-bold`) over arbitrary literals, and use the `(--var)` shorthand instead of `[var(--token)]`. Classes are sorted by `prettier-plugin-tailwindcss`.
- **No hardcoded colours or duplicated design values.** Colours, typography, spacing, radii, shadows, and motion come from the DTCG tokens in `docs/foundations/visual/`; do not hand-edit generated CSS or the generated tailwind-merge lists.
- **Merge classes through `cn`.** Use `class-variance-authority` for variants and `cn` for caller overrides; do not call `tailwind-merge` directly.
- **Split long class lists with `cn`.** When a class list gets long, pass an array to `cn`, one item per modifier group (base utilities, then each state/modifier group such as `focus-visible:`, `enabled:hover:`, `enabled:active:`, `disabled:`, and `motion-reduce:`):

  ```svelte
  class={cn([
    'relative',
    'motion-reduce:transition-none',
    'enabled:active:bg-background-soft',
  ])}
  ```
- **Icons go through the registry.** Use the `Icon` component with a name from `apps/reader/src/lib/components/ui/icons.ts`; do not write raw `icon-[...]` classes in components. Active/filled states use the filled registry variant.
- **Respect reduced motion.** Use motion tokens and `motion-reduce:transition-none` for CSS transitions; Svelte `transition:` directives need explicit `prefersReducedMotion` handling.
- **Keep global styles in `apps/reader/src/app.css`.** Theme tokens flow from the DTCG resolver through Terrazzo; component-specific styles stay local to the component.
