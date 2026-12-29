<script module lang="ts">
  const SCRIM_FADE_MS = 150;
  const SHEET_ENTER_MS = 240;
  const SHEET_EXIT_MS = 180;
  const SHEET_SLIDE_PX = 24;
</script>

<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion';
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';
  import { fade, fly } from 'svelte/transition';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';
  import IconButton from '../ui/icon-button.svelte';
  import { focusTrap } from './overlay';

  interface Props extends Omit<
    HTMLAttributes<HTMLDivElement>,
    'children' | 'class' | 'role' | 'title'
  > {
    open: boolean;
    title: string;
    onclose: () => void;
    children: Snippet;
    footer?: Snippet;
    closeLabel?: string;
    dismissible?: boolean;
    class?: string;
  }

  let {
    open,
    title,
    onclose,
    children,
    footer,
    closeLabel,
    dismissible = true,
    class: className,
    ...rest
  }: Props = $props();

  const titleId = $props.id();
  const resolvedCloseLabel = $derived(closeLabel ?? $i18n.t('common.close'));

  const handleEscape = () => {
    if (dismissible) {
      onclose();
    }
  };

  const handleScrimClick = (event: MouseEvent) => {
    if (!dismissible || event.target !== event.currentTarget) {
      return;
    }

    onclose();
  };
</script>

{#if open}
  <div class="absolute inset-0 z-40 flex items-end justify-center sm:items-center sm:p-6">
    <div
      class="absolute inset-0 bg-scrim-dialog"
      role="presentation"
      in:fade={{ duration: prefersReducedMotion.current ? 0 : SCRIM_FADE_MS }}
      out:fade={{ duration: prefersReducedMotion.current ? 0 : SCRIM_FADE_MS }}
      onclick={handleScrimClick}
    ></div>
    <div
      {...rest}
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
      tabindex="-1"
      class={cn(
        [
          'relative flex max-h-[90%] w-full flex-col overflow-hidden rounded-t-sheet bg-background-screen px-4.5 pt-2',
          'shadow-sheet sm:max-w-120 sm:rounded-dialog',
          'pb-[max(18px,env(safe-area-inset-bottom))]',
        ],
        className,
      )}
      in:fly={{
        duration: prefersReducedMotion.current ? 0 : SHEET_ENTER_MS,
        y: prefersReducedMotion.current ? 0 : SHEET_SLIDE_PX,
      }}
      out:fly={{
        duration: prefersReducedMotion.current ? 0 : SHEET_EXIT_MS,
        y: prefersReducedMotion.current ? 0 : SHEET_SLIDE_PX,
      }}
      {@attach focusTrap(handleEscape)}
    >
      <div
        class="mx-auto mb-3 h-1 w-9 shrink-0 rounded-pill bg-border-strong"
        aria-hidden="true"
      ></div>
      <div class="mb-1 flex shrink-0 items-center justify-between gap-3">
        <h2 id={titleId} class="min-w-0 font-reading text-title-sheet text-text-primary">
          {title}
        </h2>
        <IconButton appearance="subtle" icon="close" label={resolvedCloseLabel} onclick={onclose} />
      </div>
      <div class="min-h-0 flex-1 overflow-y-auto">
        {@render children()}
      </div>
      {#if footer}
        <div class="mt-3 shrink-0 border-t border-border-default pt-3">
          {@render footer()}
        </div>
      {/if}
    </div>
  </div>
{/if}
