<script module lang="ts">
  const SCRIM_FADE_MS = 150;
  const DIALOG_ENTER_MS = 200;
  const DIALOG_EXIT_MS = 150;
  const DIALOG_LIFT_PX = 8;
</script>

<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion';
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';
  import { fade, fly } from 'svelte/transition';
  import { cn } from '../../utils/cn';
  import Button from '../ui/button.svelte';
  import { focusTrap } from './overlay';
  import type { DialogAction } from './types';

  interface Props extends Omit<
    HTMLAttributes<HTMLDivElement>,
    'children' | 'class' | 'role' | 'title'
  > {
    open: boolean;
    title: string;
    actions: readonly DialogAction[];
    children: Snippet;
    oncancel?: () => void;
    role?: 'dialog' | 'alertdialog';
    error?: string;
    class?: string;
    returnFocus?: (() => HTMLElement | undefined) | undefined;
  }

  let {
    open,
    title,
    actions,
    children,
    oncancel,
    role = 'alertdialog',
    error,
    class: className,
    returnFocus,
    ...rest
  }: Props = $props();

  const titleId = $props.id();
  const bodyId = `${titleId}-body`;

  const handleCancel = () => {
    oncancel?.();
  };

  const handleScrimClick = (event: MouseEvent) => {
    if (event.target !== event.currentTarget) {
      return;
    }

    oncancel?.();
  };
</script>

{#if open}
  <div class="absolute inset-0 z-50 grid place-items-center p-6">
    <div
      class="absolute inset-0 bg-scrim-dialog"
      role="presentation"
      in:fade={{ duration: prefersReducedMotion.current ? 0 : SCRIM_FADE_MS }}
      out:fade={{ duration: prefersReducedMotion.current ? 0 : SCRIM_FADE_MS }}
      onclick={handleScrimClick}
    ></div>
    <div
      {...rest}
      {role}
      aria-modal="true"
      aria-labelledby={titleId}
      aria-describedby={bodyId}
      tabindex="-1"
      class={cn(
        [
          'relative w-full max-w-90 rounded-dialog bg-background-screen p-5 pb-4 font-ui text-text-primary',
          'shadow-dialog',
        ],
        className,
      )}
      in:fly={{
        duration: prefersReducedMotion.current ? 0 : DIALOG_ENTER_MS,
        y: prefersReducedMotion.current ? 0 : DIALOG_LIFT_PX,
      }}
      out:fly={{
        duration: prefersReducedMotion.current ? 0 : DIALOG_EXIT_MS,
        y: prefersReducedMotion.current ? 0 : DIALOG_LIFT_PX,
      }}
      {@attach focusTrap(handleCancel, { returnFocus })}
    >
      <h3 id={titleId} class="mb-1.5 font-reading text-title-dialog text-text-primary">
        {title}
      </h3>
      <div
        id={bodyId}
        class={cn([
          'mb-4 flex flex-col gap-4 font-ui text-[12.5px] leading-[1.55] text-text-muted',
          '[&_li]:mb-0.75 [&_p]:m-0 [&_ul]:my-0 [&_ul]:list-disc [&_ul]:pl-4.5',
        ])}
      >
        {@render children()}
      </div>
      {#if error !== undefined && error.length > 0}
        <p class="mb-3 font-ui text-meta text-accent-caution-text" role="alert">{error}</p>
      {/if}
      <div class="flex flex-wrap justify-end gap-2">
        {#each actions as action, index (action.label)}
          <Button
            data-autofocus={index === 0 ? 'true' : undefined}
            disabled={action.disabled === true}
            pending={action.pending === true}
            size="small"
            variant={action.variant ?? 'ghost'}
            onclick={() => {
              action.onclick?.();
            }}
          >
            {action.label}
          </Button>
        {/each}
      </div>
    </div>
  </div>
{/if}
