<script lang="ts">
  import Icon from '../icon.svelte';

  interface Props {
    value: string;
    summary?: string;
    disabled?: boolean;
    onclick?: (event: MouseEvent) => void;
  }

  let { value, summary, disabled = false, onclick }: Props = $props();
</script>

<button
  type="button"
  class="select-row flex min-h-[44px] w-full items-center gap-2 rounded-control border border-border-strong bg-background-surface px-3 text-left font-ui text-body-ui text-text-primary transition-[border-color,box-shadow] duration-[var(--motion-duration-micro)] ease-out select-none enabled:hover:border-text-control disabled:cursor-not-allowed disabled:bg-background-soft disabled:text-text-muted disabled:opacity-55 motion-reduce:transition-none"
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
