<script lang="ts">
  import Icon from './icon.svelte';
  import cn from '../../utils/cn';

  interface Props {
    label: string;
    value?: string;
    placeholder?: string;
    name?: string;
    disabled?: boolean;
    error?: string;
    oninput?: (value: string) => void;
  }

  const generatedId = $props.id();

  let {
    label,
    value = $bindable(''),
    placeholder = 'Find a source',
    name,
    disabled = false,
    error,
    oninput,
  }: Props = $props();
</script>

<div class="flex flex-col gap-1.5">
  <label for={generatedId} class="sr-only">{label}</label>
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
      id={generatedId}
      class={cn([
        'min-w-0 flex-1 border-0 bg-transparent p-0 font-ui text-body-ui text-text-primary outline-none',
        'placeholder:text-text-faint',
        'disabled:cursor-not-allowed',
      ])}
      type="search"
      {value}
      {placeholder}
      {name}
      {disabled}
      aria-invalid={error ? 'true' : undefined}
      aria-describedby={error ? `${generatedId}-error` : undefined}
      oninput={(event) => {
        value = event.currentTarget.value;
        oninput?.(value);
      }}
    />
  </div>
  {#if error}
    <p
      id={`${generatedId}-error`}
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
