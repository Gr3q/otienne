<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import Icon from '../ui/icon.svelte';
  import IconButton from '../ui/icon-button.svelte';
  import { cn } from '../../utils/cn';
  import type { ActionMenuItem } from './types';

  interface Props extends Omit<HTMLAttributes<HTMLSpanElement>, 'children' | 'class'> {
    label: string;
    items: readonly ActionMenuItem[];
    triggerAppearance?: 'default' | 'subtle';
    class?: string;
  }

  let { label, items, triggerAppearance = 'subtle', class: className, ...rest }: Props = $props();

  const PREVIOUS_STEP = -1;

  let open = $state(false);
  let root = $state<HTMLSpanElement>();
  let panel = $state<HTMLDivElement>();

  const close = (restoreFocus: boolean) => {
    open = false;

    if (restoreFocus) {
      root?.querySelector<HTMLButtonElement>('button')?.focus();
    }
  };

  $effect(() => {
    if (!open) {
      return;
    }

    const handlePointerDown = (event: PointerEvent) => {
      if (!(event.target instanceof Node) || root?.contains(event.target) === true) {
        return;
      }

      open = false;
    };

    globalThis.addEventListener('pointerdown', handlePointerDown);

    return () => {
      globalThis.removeEventListener('pointerdown', handlePointerDown);
    };
  });

  $effect(() => {
    if (!open || panel === undefined) {
      return;
    }

    panel.querySelector<HTMLButtonElement>('button')?.focus();
  });

  const getCurrentIndex = (buttons: readonly HTMLButtonElement[]): number => {
    for (const [index, button] of buttons.entries()) {
      if (button === document.activeElement) {
        return index;
      }
    }

    return buttons.length - 1;
  };

  const moveFocus = (step: number) => {
    if (panel === undefined) {
      return;
    }

    const buttons = [...panel.querySelectorAll<HTMLButtonElement>('button')];

    if (buttons.length === 0) {
      return;
    }

    const nextIndex = (getCurrentIndex(buttons) + step + buttons.length) % buttons.length;
    buttons[nextIndex]?.focus();
  };

  const handleKeydown = (event: KeyboardEvent) => {
    if (panel === undefined) {
      return;
    }

    if (event.key === 'Escape') {
      event.preventDefault();
      close(true);
      return;
    }

    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') {
      return;
    }

    event.preventDefault();
    moveFocus(event.key === 'ArrowDown' ? 1 : PREVIOUS_STEP);
  };

  const handleFocusOut = (event: FocusEvent) => {
    if (!(event.relatedTarget instanceof Node) || root?.contains(event.relatedTarget) === true) {
      return;
    }

    open = false;
  };
</script>

<span
  {...rest}
  bind:this={root}
  class={cn('relative inline-flex', className)}
  onfocusout={handleFocusOut}
>
  <IconButton
    appearance={triggerAppearance}
    icon="more"
    {label}
    aria-expanded={open}
    aria-haspopup="menu"
    onclick={() => {
      open = !open;
    }}
  />
  {#if open}
    <div
      bind:this={panel}
      role="menu"
      aria-label={label}
      tabindex="-1"
      class={cn([
        'absolute top-full right-0 z-30 mt-1 min-w-44 rounded-control border border-border-strong',
        'bg-background-surface p-1 shadow-card',
      ])}
      onkeydown={handleKeydown}
    >
      {#each items as item (item.label)}
        <button
          type="button"
          role="menuitem"
          class={cn([
            'menu-item relative flex min-h-11 w-full cursor-pointer items-center gap-2 rounded-small border-0 bg-transparent px-2.5 text-left',
            'font-ui text-meta font-semibold text-text-primary select-none',
            'focus-visible:outline-none enabled:hover:bg-background-soft',
          ])}
          aria-label={item.ariaLabel ?? item.label}
          onclick={() => {
            close(false);
            item.onselect();
          }}
        >
          {#if item.icon}
            <span class="inline-flex shrink-0 text-text-muted" aria-hidden="true">
              <Icon name={item.icon} size="small" />
            </span>
          {/if}
          <span class="min-w-0 flex-1">{item.label}</span>
        </button>
      {/each}
    </div>
  {/if}
</span>

<style>
  .menu-item:focus-visible {
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-surface);
  }
</style>
