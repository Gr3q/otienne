<script lang="ts">
  import { cn } from '../../utils/cn';

  interface Props {
    name: string;
    initial?: string | undefined;
    faviconUrl?: string | undefined;
    class?: string | undefined;
  }

  let { name, initial, faviconUrl, class: className }: Props = $props();

  const fallbackInitial = $derived(name.trim().charAt(0).toUpperCase());

  const displayInitial = $derived(
    (initial ?? (fallbackInitial === '' ? '?' : fallbackInitial)).toUpperCase(),
  );
</script>

{#if faviconUrl !== undefined && faviconUrl.length > 0}
  <img
    src={faviconUrl}
    alt=""
    aria-hidden="true"
    class={cn('size-4 shrink-0 rounded-[5px] object-cover', className)}
  />
{:else}
  <span
    aria-hidden="true"
    class={cn([
      'inline-grid size-4 shrink-0 place-items-center rounded-[5px] bg-background-soft font-ui text-[8px] leading-none font-extrabold tracking-[-0.02em] text-text-control',
      className,
    ])}
  >
    {displayInitial}
  </span>
{/if}
