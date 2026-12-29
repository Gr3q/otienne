<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';
  import Icon from './icon.svelte';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<
    HTMLInputAttributes,
    'children' | 'class' | 'oninput' | 'type' | 'value'
  > {
    label: string;
    value?: string;
    error?: string;
    oninput?: (value: string) => void;
    class?: string;
  }

  const generatedId = $props.id();

  let {
    id = generatedId,
    label,
    value = $bindable(''),
    placeholder,
    name,
    disabled = false,
    error,
    oninput,
    class: className,
    ...rest
  }: Props = $props();

  const resolvedPlaceholder = $derived(placeholder ?? $i18n.t('search.placeholder'));
</script>

<div class="flex flex-col gap-1.5">
  <label for={id} class="sr-only">{label}</label>
  <div
    class={cn([
      'flex min-h-11 items-center gap-2 rounded-control border bg-background-surface px-3 font-ui text-body-ui text-text-primary',
      'transition-[border-color,box-shadow] duration-(--motion-duration-micro) ease-out',
      'focus-within:border-focus-ring focus-within:shadow-[inset_0_0_0_var(--focus-halo-width)_var(--color-focus-halo)]',
      'motion-reduce:transition-none',
      disabled
        ? 'border-border-strong bg-background-soft text-text-muted opacity-55'
        : error
          ? 'border-accent-caution-text'
          : 'border-border-default hover:border-border-strong',
    ])}
  >
    <Icon name="search" size="small" />
    <input
      {...rest}
      {id}
      class={cn(
        [
          'min-w-0 flex-1 border-0 bg-transparent p-0 font-ui text-body-ui text-text-primary outline-none',
          'placeholder:text-text-faint',
          'disabled:cursor-not-allowed',
        ],
        className,
      )}
      type="search"
      {value}
      placeholder={resolvedPlaceholder}
      {name}
      {disabled}
      aria-invalid={error ? 'true' : undefined}
      aria-describedby={error ? `${id}-error` : undefined}
      oninput={(event) => {
        value = event.currentTarget.value;
        oninput?.(value);
      }}
    />
  </div>
  {#if error}
    <p
      id={`${id}-error`}
      class="flex items-start gap-1 font-ui text-meta text-accent-caution-text"
      role="alert"
    >
      <span class="mt-px inline-flex shrink-0" aria-hidden="true">
        <Icon name="close" size="xsmall" />
      </span>
      {error}
    </p>
  {/if}
</div>
