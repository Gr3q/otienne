<script lang="ts">
  import { cva } from 'class-variance-authority';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Icon from './icon.svelte';
  import type { IconName } from './icons';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLButtonAttributes, 'children' | 'class' | 'onchange' | 'type'> {
    label: string;
    checked?: boolean;
    icon?: IconName;
    class?: string;
    onchange?: (checked: boolean) => void;
  }

  const pillVariants = cva(
    cn([
      'toggle-pill relative inline-flex min-h-[30px] min-w-11 items-center justify-center gap-1 rounded-pill border px-[9px] py-1',
      'font-ui text-[10.5px] leading-none select-none',
      'transition-[background-color,border-color,color,opacity] duration-(--motion-duration-micro) ease-out',
      'focus-visible:outline-none',
      'enabled:hover:border-border-strong enabled:hover:text-text-control',
      'enabled:active:border-border-strong enabled:active:bg-background-soft',
      'enabled:active:text-text-control',
      'disabled:cursor-not-allowed disabled:opacity-45',
      'motion-reduce:transition-none',
    ]),
    {
      defaultVariants: { checked: false },
      variants: {
        checked: {
          false: 'border-border-default bg-transparent font-semibold text-text-muted',
          true: cn([
            'border-border-strong bg-background-soft font-bold text-text-primary',
            'enabled:hover:bg-border-default enabled:hover:text-text-primary',
            'enabled:active:bg-border-strong enabled:active:text-text-primary',
          ]),
        },
      },
    },
  );

  let {
    label,
    checked = $bindable(false),
    icon = 'eye',
    disabled = false,
    class: className,
    onchange,
    onclick,
    ...rest
  }: Props = $props();
</script>

<button
  {...rest}
  type="button"
  class={cn(pillVariants({ checked }), className)}
  aria-pressed={checked ? 'true' : 'false'}
  {disabled}
  onclick={(event) => {
    if (disabled) {
      return;
    }

    checked = !checked;
    onchange?.(checked);
    onclick?.(event);
  }}
>
  <span class="toggle-pill-icon inline-flex" aria-hidden="true">
    <Icon name={icon} size="xsmall" filled={checked} />
  </span>
  {label}
</button>

<style>
  .toggle-pill::before {
    content: '';
    position: absolute;
    inset: -7px 0;
  }

  .toggle-pill:focus-visible {
    outline: none;
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }
</style>
