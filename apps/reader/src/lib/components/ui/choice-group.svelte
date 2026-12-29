<script module lang="ts">
  import { cva } from 'class-variance-authority';
  import { cn } from '../../utils/cn';

  const surfaceVariants = cva(
    cn([
      'choice-surface relative flex border border-border-default bg-background-surface text-left',
      'transition-[border-color,background-color,box-shadow] duration-(--motion-duration-micro) ease-out',
      'motion-reduce:transition-none',
    ]),
    {
      defaultVariants: { variant: 'card' },
      variants: {
        variant: {
          card: 'min-h-11 grow items-start gap-2 rounded-control px-[9px] py-[7px]',
          pill: cn([
            'h-[26px] items-center justify-center rounded-pill bg-background-soft px-[10px] py-0',
            'font-ui text-[10.5px] leading-none font-[650] text-text-muted',
          ]),
          radio: 'min-h-11 grow items-start gap-2 rounded-control px-[9px] py-[7px]',
        },
      },
    },
  );
</script>

<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';

  interface ChoiceOption {
    label: string;
    value: string;
    description?: string;
    disabled?: boolean;
  }

  interface Props extends Omit<
    HTMLAttributes<HTMLDivElement>,
    'aria-labelledby' | 'children' | 'class' | 'onchange' | 'role'
  > {
    label: string;
    options: readonly ChoiceOption[];
    value?: string;
    variant?: 'card' | 'radio' | 'pill';
    disabled?: boolean;
    class?: string;
    onchange?: (value: string) => void;
  }

  const generatedId = $props.id();

  let {
    label,
    options,
    value = $bindable(),
    variant = 'card',
    disabled = false,
    class: className,
    onchange,
    ...rest
  }: Props = $props();
</script>

<div
  {...rest}
  role="radiogroup"
  aria-labelledby={`${generatedId}-label`}
  data-variant={variant}
  class={cn('flex flex-col gap-1.5', className)}
>
  <span id={`${generatedId}-label`} class="font-reading text-title-card text-text-primary">
    {label}
  </span>
  <div class={variant === 'pill' ? 'flex flex-wrap gap-1.5' : 'flex flex-col gap-1.25'}>
    {#each options as option, index (option.value)}
      <label
        class={cn(
          'block select-none',
          disabled || option.disabled === true ? 'cursor-not-allowed' : 'cursor-pointer',
          variant === 'pill' ? 'relative rounded-pill' : '',
        )}
      >
        <input
          type="radio"
          class="choice-input peer sr-only"
          name={generatedId}
          value={option.value}
          checked={value === option.value}
          disabled={disabled || option.disabled === true}
          aria-labelledby={`${generatedId}-option-${index}-label`}
          aria-describedby={option.description
            ? `${generatedId}-option-${index}-description`
            : undefined}
          onchange={(event) => {
            if (disabled || option.disabled === true) {
              return;
            }

            if (!event.currentTarget.checked) {
              return;
            }

            value = option.value;
            onchange?.(option.value);
          }}
        />
        <span
          class={cn(
            surfaceVariants({ variant }),
            variant !== 'pill' && option.description ? 'items-start' : 'items-center',
          )}
        >
          {#if variant === 'pill'}
            <span id={`${generatedId}-option-${index}-label`}>{option.label}</span>
          {:else}
            <span class="choice-indicator" aria-hidden="true"></span>
            <span class="flex min-w-0 flex-1 flex-col gap-px">
              <span
                id={`${generatedId}-option-${index}-label`}
                class="choice-title font-ui text-label leading-3.75 text-text-primary"
              >
                {option.label}
              </span>
              {#if option.description}
                <span
                  id={`${generatedId}-option-${index}-description`}
                  class="font-ui text-meta leading-[1.35] font-normal text-text-muted"
                >
                  {option.description}
                </span>
              {/if}
            </span>
          {/if}
        </span>
      </label>
    {/each}
  </div>
</div>

<style>
  .choice-input:checked + .choice-surface {
    border-color: var(--color-text-primary);
    background-color: var(--color-background-soft);
  }

  .choice-input:checked + .choice-surface .choice-title {
    font-weight: 750;
  }

  .choice-input:checked + .choice-surface .choice-indicator {
    border-color: var(--color-text-primary);
  }

  .choice-input:checked + .choice-surface .choice-indicator::after {
    content: '';
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background-color: var(--color-text-primary);
  }

  .choice-input:focus-visible + .choice-surface {
    outline: none;
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }

  .choice-input:disabled + .choice-surface {
    cursor: not-allowed;
    opacity: 0.5;
  }

  .choice-input:not(:disabled):not(:checked) + .choice-surface:hover {
    border-color: var(--color-border-strong);
  }

  .choice-input:not(:disabled):not(:checked) + .choice-surface:active {
    background-color: var(--color-background-soft);
  }

  [data-variant='pill'] .choice-input:not(:disabled):not(:checked) + .choice-surface:hover {
    color: var(--color-text-primary);
  }

  [data-variant='pill'] .choice-input:checked + .choice-surface {
    border-color: var(--color-text-primary);
    background-color: var(--color-text-primary);
    color: var(--color-background-screen);
    font-weight: 700;
  }

  [data-variant='pill'] .choice-input:not(:disabled):checked + .choice-surface:hover {
    border-color: var(--color-text-control);
    background-color: var(--color-text-control);
    color: var(--color-background-screen);
  }

  [data-variant='pill'] .choice-input:not(:disabled):checked + .choice-surface:active {
    border-color: var(--color-text-muted);
    background-color: var(--color-text-muted);
    color: var(--color-background-screen);
  }

  .choice-indicator {
    display: grid;
    width: 15px;
    height: 15px;
    flex: 0 0 auto;
    place-items: center;
    border: 1.5px solid var(--color-border-strong);
    border-radius: 50%;
    background-color: var(--color-background-surface);
  }

  [data-variant='pill'] {
    position: relative;
  }

  [data-variant='pill'] .choice-surface::before {
    content: '';
    position: absolute;
    inset: -9px 0;
  }
</style>
