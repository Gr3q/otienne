<script lang="ts">
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Icon from './icon.svelte';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLButtonAttributes, 'children' | 'class' | 'type'> {
    label?: string;
    class?: string;
  }

  let { label, onclick, class: className, ...rest }: Props = $props();

  const resolvedLabel = $derived(label ?? $i18n.t('newArticlesPill.label'));
</script>

<button
  {...rest}
  type="button"
  class={cn(
    [
      'new-articles-pill relative inline-flex min-w-11 items-center gap-1.25 rounded-pill border px-2.75 py-1.5',
      'border-border-strong bg-background-surface font-ui text-meta font-bold text-text-primary shadow-card select-none',
      'transition-[border-color,background-color] duration-(--motion-duration-micro) ease-out',
      'focus-visible:outline-none',
      'enabled:hover:border-text-control',
      'enabled:active:bg-background-soft',
      'motion-reduce:transition-none',
    ],
    className,
  )}
  onclick={(event) => {
    onclick?.(event);
  }}
>
  <Icon name="chevron-down" size="xsmall" />
  {resolvedLabel}
</button>

<style>
  .new-articles-pill::before {
    content: '';
    position: absolute;
    inset: -9px -4px;
  }

  .new-articles-pill:focus-visible {
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }
</style>
