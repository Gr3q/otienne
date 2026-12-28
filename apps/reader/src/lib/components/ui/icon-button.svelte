<script module lang="ts">
  import { cva } from 'class-variance-authority';

  const TOOLTIP_OFFSET_PX = 6,
    TOOLTIP_VIEWPORT_PADDING_PX = 8,
    iconButtonVariants = cva(
      'icon-button relative inline-grid size-[32px] shrink-0 place-items-center rounded-small border-0 bg-transparent p-0 transition-[background-color,border-color,color,opacity] duration-[var(--motion-duration-micro)] ease-out select-none focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-45 enabled:hover:bg-background-soft enabled:hover:text-text-primary enabled:active:bg-border-default enabled:active:text-text-primary motion-reduce:transition-none',
      {
        defaultVariants: {
          active: false,
          appearance: 'default',
          pending: false,
        },
        variants: {
          active: {
            false: '',
            true: 'text-text-primary',
          },
          appearance: {
            default: 'text-text-control',
            subtle: 'text-text-muted',
          },
          pending: {
            false: 'cursor-pointer',
            true: 'cursor-progress text-text-muted',
          },
        },
      },
    );
</script>

<script lang="ts">
  import { autoUpdate, computePosition, flip, offset, shift } from '@floating-ui/dom';
  import Icon from '../icon.svelte';
  import cn from '../../utils/cn';

  type IconName = keyof typeof import('../icon-paths').default;

  interface Props {
    label: string;
    icon: IconName;
    appearance?: 'default' | 'subtle';
    size?: 'standard' | 'small' | 'xsmall';
    selected?: boolean;
    pressed?: boolean;
    pending?: boolean;
    disabled?: boolean;
    class?: string;
    onclick?: (event: MouseEvent) => void;
  }

  const generatedId = $props.id();

  let button = $state<HTMLButtonElement>(),
    open = $state(false),
    tooltip = $state<HTMLSpanElement>(),
    tooltipX = $state(0),
    tooltipY = $state(0),
    {
      label,
      icon,
      appearance = 'default',
      size = 'standard',
      selected = false,
      pressed,
      pending = false,
      disabled = false,
      class: className,
      onclick,
    }: Props = $props();

  $effect(() => {
    if (!open || button === undefined || tooltip === undefined) {
      return;
    }
    const update = () => {
      if (button === undefined || tooltip === undefined) {
        return;
      }
      void computePosition(button, tooltip, {
        middleware: [
          offset(TOOLTIP_OFFSET_PX),
          flip(),
          shift({ padding: TOOLTIP_VIEWPORT_PADDING_PX }),
        ],
        placement: 'bottom',
        strategy: 'fixed',
      }).then(({ x: nextX, y: nextY }) => {
        tooltipX = nextX;
        tooltipY = nextY;
      });
    };
    return autoUpdate(button, tooltip, update);
  });

  $effect(() => {
    if (!open) {
      return;
    }
    const handleKeydown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        open = false;
      }
    };
    globalThis.addEventListener('keydown', handleKeydown);
    return () => {
      globalThis.removeEventListener('keydown', handleKeydown);
    };
  });
</script>

<span
  class="icon-button-wrap relative inline-flex"
  role="presentation"
  onpointerenter={(event) => {
    if (event.pointerType !== 'touch') {
      open = true;
    }
  }}
  onpointerleave={() => {
    open = false;
  }}
>
  <button
    bind:this={button}
    type="button"
    aria-label={label}
    aria-describedby={`${generatedId}-tooltip`}
    aria-pressed={pressed === undefined ? undefined : pressed ? 'true' : 'false'}
    class={cn(
      iconButtonVariants({ active: pressed === true || selected, appearance, pending }),
      className,
    )}
    {disabled}
    aria-busy={pending ? 'true' : undefined}
    onfocus={() => {
      open = true;
    }}
    onblur={() => {
      open = false;
    }}
    onclick={(event) => {
      if (pending) {
        event.preventDefault();
        return;
      }
      onclick?.(event);
    }}
  >
    {#if pending}
      <span class="icon-button-spinner" aria-hidden="true"></span>
    {:else}
      <Icon name={icon} {size} filled={pressed === true || selected} />
    {/if}
  </button>
  <span
    bind:this={tooltip}
    id={`${generatedId}-tooltip`}
    role="tooltip"
    data-open={open ? 'true' : 'false'}
    style:left={`${tooltipX}px`}
    style:top={`${tooltipY}px`}
    class="icon-button-tooltip pointer-events-none fixed top-0 left-0 z-50 w-max rounded-[6px] border border-border-default bg-background-surface px-1.5 py-1 font-ui text-meta whitespace-nowrap text-text-primary opacity-0 shadow-card transition-opacity duration-[var(--motion-duration-micro)] ease-out motion-reduce:transition-none"
  >
    {label}
  </span>
</span>

<style>
  .icon-button-tooltip[data-open='true'] {
    opacity: 1;
  }

  .icon-button:focus-visible {
    outline: none;
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }

  .icon-button::before {
    content: '';
    position: absolute;
    inset: -6px;
  }

  .icon-button-spinner {
    display: inline-block;
    flex: 0 0 auto;
    width: 14px;
    height: 14px;
    border: 2px solid currentColor;
    border-right-color: transparent;
    border-radius: 999px;
    opacity: 0.8;
  }
</style>
