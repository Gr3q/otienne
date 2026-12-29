<script module lang="ts">
  const SNACKBAR_DURATION_MS = 6000;
  const SNACKBAR_ENTER_MS = 240;
  const SNACKBAR_EXIT_MS = 150;
  const SNACKBAR_SLIDE_PX = 8;
</script>

<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion';
  import type { HTMLAttributes } from 'svelte/elements';
  import { fade, fly } from 'svelte/transition';
  import Icon from './icon.svelte';
  import type { IconName } from './icons';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, 'children' | 'class'> {
    message: string;
    actionLabel?: string;
    icon?: IconName;
    onaction?: () => void;
    ondismiss?: () => void;
    class?: string;
  }

  let {
    message,
    actionLabel,
    icon,
    onaction,
    ondismiss,
    class: className,
    ...rest
  }: Props = $props();

  $effect(() => {
    if (message.length === 0) {
      return;
    }

    const timeout = setTimeout(() => {
      ondismiss?.();
    }, SNACKBAR_DURATION_MS);

    return () => {
      clearTimeout(timeout);
    };
  });
</script>

{#if message.length > 0}
  <div
    {...rest}
    in:fly={{
      duration: prefersReducedMotion.current ? 0 : SNACKBAR_ENTER_MS,
      y: prefersReducedMotion.current ? 0 : SNACKBAR_SLIDE_PX,
    }}
    out:fade={{ duration: prefersReducedMotion.current ? 0 : SNACKBAR_EXIT_MS }}
    class={cn(
      [
        'fixed bottom-18 left-1/2 z-50 flex w-[calc(100%-28px)] max-w-90 -translate-x-1/2 items-center justify-between gap-3',
        'rounded-medium bg-snackbar-background px-3.5 py-3 font-ui text-[12.5px] leading-[1.35] font-[550] text-snackbar-foreground',
        'shadow-[0_10px_30px_hsl(30_18%_7%/0.28)]',
      ],
      className,
    )}
  >
    <span class="flex min-w-0 items-center gap-2" role="status" aria-live="polite">
      {#if icon}
        <Icon name={icon} size="small" />
      {/if}
      <span class="min-w-0">{message}</span>
    </span>
    {#if actionLabel}
      <button
        type="button"
        class={cn([
          'snackbar-action relative shrink-0 rounded-[6px] px-2 py-1.5 text-[12.5px] font-bold tracking-[0.01em] text-snackbar-action',
          'underline underline-offset-2',
          'focus-visible:outline-none',
        ])}
        onclick={() => {
          onaction?.();
        }}
      >
        {actionLabel}
      </button>
    {/if}
  </div>
{/if}

<style>
  .snackbar-action::before {
    content: '';
    position: absolute;
    inset: -9px -4px;
  }

  .snackbar-action:focus-visible {
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-snackbar-action),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-snackbar-background);
  }
</style>
