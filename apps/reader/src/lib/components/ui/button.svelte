<script lang="ts">
  import { cva } from 'class-variance-authority';
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLButtonAttributes, 'children' | 'class'> {
    variant?: 'primary' | 'secondary' | 'ghost' | 'soft' | 'attention';
    size?: 'default' | 'small';
    fullWidth?: boolean;
    pending?: boolean;
    leading?: Snippet;
    children: Snippet;
    class?: string;
  }

  const buttonVariants = cva(
    cn([
      'btn relative inline-flex min-w-11 items-center justify-center gap-[7px] border text-center select-none',
      'transition-[background-color,border-color,color,opacity] duration-(--motion-duration-micro) ease-out',
      'focus-visible:outline-none',
      'disabled:cursor-not-allowed disabled:opacity-45',
      'motion-reduce:transition-none',
    ]),
    {
      defaultVariants: {
        fullWidth: false,
        pending: false,
        size: 'default',
        variant: 'primary',
      },
      variants: {
        fullWidth: {
          false: '',
          true: 'w-full',
        },
        pending: {
          false: 'cursor-pointer',
          true: 'cursor-progress',
        },
        size: {
          default: 'min-h-11.5 rounded-medium px-4 font-ui text-button',
          small:
            'btn-small min-h-[36px] rounded-small px-3 font-ui text-[12.5px] leading-[1.2] font-[650] tracking-[0.07px]',
        },
        variant: {
          attention: cn([
            'border-transparent bg-accent-attention-background text-accent-attention-foreground',
            'enabled:hover:opacity-90 enabled:active:opacity-80',
          ]),
          ghost: cn([
            'border-transparent bg-transparent text-text-primary',
            'enabled:hover:bg-background-soft enabled:active:bg-border-default',
          ]),
          primary: cn([
            'border-transparent bg-text-primary text-background-screen',
            'enabled:hover:bg-text-control enabled:active:bg-text-muted',
          ]),
          secondary: cn([
            'border-border-strong bg-background-surface text-text-control',
            'enabled:hover:bg-background-soft enabled:active:bg-border-default',
          ]),
          soft: cn([
            'border-border-default bg-background-soft text-text-primary',
            'enabled:hover:border-border-strong enabled:hover:bg-border-default',
            'enabled:active:bg-border-strong',
          ]),
        },
      },
    },
  );

  let {
    variant = 'primary',
    size = 'default',
    fullWidth = false,
    disabled = false,
    pending = false,
    type = 'button',
    leading,
    children,
    class: className,
    onclick,
    ...rest
  }: Props = $props();
</script>

<button
  {...rest}
  {type}
  class={cn(buttonVariants({ fullWidth, pending, size, variant }), className)}
  {disabled}
  aria-busy={pending ? 'true' : undefined}
  onclick={(event) => {
    if (pending) {
      event.preventDefault();
      return;
    }

    onclick?.(event);
  }}
>
  {#if pending}
    <span class="btn-spinner animate-spin motion-reduce:animate-none" aria-hidden="true"></span>
  {:else if leading}
    <span class="inline-flex shrink-0 items-center" aria-hidden="true">{@render leading()}</span>
  {/if}
  <span class="min-w-0 text-center">{@render children()}</span>
</button>

<style>
  .btn:focus-visible {
    outline: none;
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }

  .btn-small::before {
    content: '';
    position: absolute;
    inset: -4px 0;
  }

  .btn-spinner {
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
