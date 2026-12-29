<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, 'children' | 'class' | 'onchange'> {
    checked?: boolean;
    label: string;
    helper?: string;
    disabled?: boolean;
    pending?: boolean;
    class?: string;
    onchange?: (checked: boolean) => void;
  }

  const generatedId = $props.id();

  let {
    checked = $bindable(false),
    label,
    helper,
    disabled = false,
    pending = false,
    class: className,
    onchange,
    ...rest
  }: Props = $props();
</script>

<div
  {...rest}
  class={cn(
    'flex min-h-11 items-start justify-between gap-3 py-2 select-none',
    disabled ? 'cursor-not-allowed opacity-60' : pending ? 'cursor-progress' : 'cursor-pointer',
    className,
  )}
>
  <span class="flex min-w-0 flex-1 flex-col gap-1">
    <label
      for={generatedId}
      class={cn(
        'font-ui text-body-ui leading-tight font-[650] text-text-primary',
        disabled ? 'cursor-not-allowed' : pending ? 'cursor-progress' : 'cursor-pointer',
      )}
    >
      {label}
    </label>
    {#if helper}
      <span id={`${generatedId}-helper`} class="font-ui text-meta text-text-muted">{helper}</span>
    {/if}
  </span>
  <span class="relative mt-0.5 inline-flex shrink-0">
    <input
      id={generatedId}
      type="checkbox"
      role="switch"
      class="switch-input peer sr-only"
      aria-busy={pending ? 'true' : undefined}
      aria-describedby={helper ? `${generatedId}-helper` : undefined}
      {checked}
      {disabled}
      onchange={(event) => {
        const next = event.currentTarget.checked;

        if (pending) {
          event.currentTarget.checked = checked;
          return;
        }

        checked = next;
        onchange?.(next);
      }}
      onkeydown={(event) => {
        if (event.key !== 'Enter') {
          return;
        }

        event.preventDefault();

        if (pending) {
          return;
        }

        const next = !checked;
        checked = next;
        event.currentTarget.checked = next;
        onchange?.(next);
      }}
    />
    <label
      for={generatedId}
      aria-hidden="true"
      class={cn(
        [
          'switch-track relative inline-flex h-5.25 w-8.5 shrink-0 items-center rounded-pill bg-border-strong',
          'transition-[background-color,opacity,filter] duration-(--motion-duration-micro) ease-out',
          'motion-reduce:transition-none',
        ],
        disabled ? 'cursor-not-allowed' : pending ? 'cursor-progress' : 'cursor-pointer',
      )}
    >
      <span
        class={cn([
          'switch-knob absolute top-0.5 left-0.5 size-4.25 rounded-full bg-background-screen shadow-[0_1px_2px_hsl(0_0%_0%/0.18)]',
          'transition-transform duration-(--motion-duration-micro) ease-out',
          'motion-reduce:transition-none',
        ])}
      ></span>
    </label>
  </span>
</div>

<style>
  .switch-track::before {
    content: '';
    position: absolute;
    inset: -12px -5px;
  }

  .switch-input:not(:disabled) + .switch-track:hover {
    filter: brightness(0.95);
  }

  .switch-input:not(:disabled) + .switch-track:active {
    filter: brightness(0.88);
  }

  .switch-input:checked + .switch-track {
    background-color: var(--color-text-primary);
  }

  .switch-input:checked + .switch-track .switch-knob {
    transform: translateX(13px);
  }

  .switch-input:focus-visible + .switch-track {
    outline: none;
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }

  .switch-input:disabled + .switch-track {
    opacity: 0.45;
  }
</style>
