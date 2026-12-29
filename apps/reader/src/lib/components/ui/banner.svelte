<script module lang="ts">
  const BANNER_FADE_MS = 150;
</script>

<script lang="ts">
  import { cva } from 'class-variance-authority';
  import { prefersReducedMotion } from 'svelte/motion';
  import type { HTMLAttributes } from 'svelte/elements';
  import { fade } from 'svelte/transition';
  import Icon from './icon.svelte';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, 'children' | 'class' | 'role'> {
    variant?: 'offline' | 'error' | 'info';
    message: string;
    actionLabel?: string;
    onaction?: () => void;
    class?: string;
  }

  const bannerVariants = cva('font-ui text-meta leading-[1.35]', {
    defaultVariants: { variant: 'offline' },
    variants: {
      variant: {
        error: cn([
          'flex flex-wrap items-center justify-center gap-1.5 rounded-small border px-2.5 py-[7px] text-center font-semibold',
          'border-accent-caution-border bg-accent-caution-soft text-accent-caution-text',
        ]),
        info: cn([
          'flex items-center gap-2 rounded-control border px-2.5 py-2 text-left',
          'border-border-default bg-background-surface text-text-control',
        ]),
        offline: cn([
          'flex flex-wrap items-center justify-center gap-1.5 rounded-small border px-2.5 py-[7px] text-center font-semibold',
          'border-border-default bg-background-soft text-text-muted',
        ]),
      },
    },
  });

  let {
    variant = 'offline',
    message,
    actionLabel,
    onaction,
    class: className,
    ...rest
  }: Props = $props();
</script>

<div
  {...rest}
  role={variant === 'info' ? undefined : 'status'}
  transition:fade|global={{ duration: prefersReducedMotion.current ? 0 : BANNER_FADE_MS }}
  class={cn(bannerVariants({ variant }), className)}
>
  {#if variant === 'offline'}
    <Icon name="offline" size="small" />
  {/if}
  <span class={variant === 'info' ? 'min-w-0 flex-1' : ''}>{message}</span>
  {#if actionLabel}
    <button
      type="button"
      class={cn(
        [
          'banner-action relative inline-flex shrink-0 items-center rounded-[5px] px-1.5 py-1',
          'font-bold underline underline-offset-2',
          'focus-visible:outline-none',
        ],
        variant === 'info' ? 'ml-auto' : '',
      )}
      onclick={() => {
        onaction?.();
      }}
    >
      {actionLabel}
    </button>
  {/if}
</div>

<style>
  .banner-action::before {
    content: '';
    position: absolute;
    inset: -12px -4px;
  }

  .banner-action:focus-visible {
    box-shadow: inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring);
  }
</style>
