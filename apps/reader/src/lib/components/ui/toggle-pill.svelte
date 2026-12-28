<script lang="ts">
  import { cva } from 'class-variance-authority';
  import Icon from '../icon.svelte';
  import cn from '../../utils/cn';

  type IconName = keyof typeof import('../icons').default;

  interface Props {
    label: string;
    checked?: boolean;
    icon?: IconName;
    disabled?: boolean;
    class?: string;
    onchange?: (checked: boolean) => void;
  }

  const pillVariants = cva(
    'toggle-pill relative inline-flex min-h-[30px] min-w-[44px] items-center justify-center gap-1 rounded-pill border px-[9px] py-1 font-ui text-[10.5px] leading-none select-none transition-[background-color,border-color,color,opacity] duration-[var(--motion-duration-micro)] ease-out focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-45 enabled:hover:border-border-strong enabled:hover:text-text-control enabled:active:border-border-strong enabled:active:bg-background-soft enabled:active:text-text-control motion-reduce:transition-none',
    {
      defaultVariants: { checked: false },
      variants: {
        checked: {
          false: 'border-border-default bg-transparent font-[600] text-text-muted',
          true: 'border-border-strong bg-background-soft font-[700] text-text-primary enabled:hover:bg-border-default enabled:hover:text-text-primary enabled:active:bg-border-strong enabled:active:text-text-primary',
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
  }: Props = $props();
</script>

<button
  type="button"
  class={cn(pillVariants({ checked }), className)}
  aria-pressed={checked ? 'true' : 'false'}
  {disabled}
  onclick={() => {
    if (disabled) {
      return;
    }
    checked = !checked;
    onchange?.(checked);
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
