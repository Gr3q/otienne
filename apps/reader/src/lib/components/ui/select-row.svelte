<script lang="ts">
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Icon from './icon.svelte';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLButtonAttributes, 'children' | 'class' | 'type' | 'value'> {
    value: string;
    summary?: string;
    class?: string;
  }

  let { value, summary, disabled = false, onclick, class: className, ...rest }: Props = $props();
</script>

<button
  {...rest}
  type="button"
  class={cn(
    [
      'select-row flex min-h-11 w-full items-center gap-2 rounded-control border border-border-strong bg-background-surface px-3 text-left font-ui text-body-ui text-text-primary select-none',
      'transition-[border-color,box-shadow] duration-(--motion-duration-micro) ease-out',
      'enabled:hover:border-text-control',
      'disabled:cursor-not-allowed disabled:bg-background-soft',
      'disabled:text-text-muted disabled:opacity-55',
      'motion-reduce:transition-none',
    ],
    className,
  )}
  {disabled}
  onclick={(event) => {
    if (disabled) {
      return;
    }

    onclick?.(event);
  }}
>
  <span class="min-w-0 flex-1">{value}</span>
  {#if summary}
    <span class="shrink-0 font-ui text-meta text-text-faint">{summary}</span>
  {/if}
  <span class="inline-flex shrink-0 items-center text-text-muted" aria-hidden="true">
    <Icon name="chevron" size="small" />
  </span>
</button>

<style>
  .select-row:focus-visible {
    outline: none;
    border-color: var(--color-focus-ring);
    box-shadow: inset 0 0 0 var(--focus-halo-width) var(--color-focus-halo);
  }
</style>
