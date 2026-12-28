<script lang="ts">
  import Icon from '../icon.svelte';
  import cn from '../../utils/cn';

  interface Props {
    label?: string;
    onclick?: () => void;
    class?: string;
  }

  let { label = 'New articles', onclick, class: className }: Props = $props();
</script>

<button
  type="button"
  class={cn(
    'new-articles-pill relative inline-flex min-w-[44px] items-center gap-[5px] rounded-pill border border-border-strong bg-background-surface px-[11px] py-1.5 font-ui text-meta font-[700] text-text-primary shadow-card transition-[border-color,background-color] duration-[var(--motion-duration-micro)] ease-out select-none enabled:hover:border-text-control enabled:active:bg-background-soft focus-visible:outline-none motion-reduce:transition-none',
    className,
  )}
  onclick={() => {
    onclick?.();
  }}
>
  <Icon name="chevron-down" size="xsmall" />
  {label}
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
