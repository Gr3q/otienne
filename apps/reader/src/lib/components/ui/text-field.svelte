<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLInputAttributes } from 'svelte/elements';
  import Icon from './icon.svelte';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';

  type FieldType = 'text' | 'password' | 'email' | 'url' | 'number' | 'search' | 'tel';

  interface Props extends Omit<
    HTMLInputAttributes,
    'children' | 'class' | 'oninput' | 'type' | 'value'
  > {
    label: string;
    value?: string;
    helper?: string;
    error?: string;
    type?: FieldType;
    leading?: Snippet;
    trailing?: Snippet;
    oninput?: (value: string) => void;
    class?: string;
  }

  const generatedId = $props.id();

  let revealed = $state(false);

  let {
    id = generatedId,
    label,
    value = $bindable(''),
    placeholder,
    helper,
    error,
    disabled = false,
    readonly = false,
    required = false,
    type = 'text',
    inputmode,
    autocomplete,
    name,
    leading,
    trailing,
    oninput,
    class: className,
    ...rest
  }: Props = $props();
</script>

<div class="flex flex-col gap-1.5">
  <label for={id} class="font-ui text-label text-text-control">{label}</label>
  <div
    class={cn([
      'flex min-h-11.5 items-center gap-2 rounded-control border bg-background-surface px-3.25 text-body-ui text-text-primary',
      'transition-[border-color,box-shadow] duration-(--motion-duration-micro) ease-out',
      'focus-within:border-focus-ring focus-within:shadow-[inset_0_0_0_var(--focus-halo-width)_var(--color-focus-halo)]',
      'motion-reduce:transition-none',
      disabled
        ? 'border-border-strong bg-background-soft text-text-muted opacity-55'
        : error
          ? 'border-accent-caution-text'
          : 'border-border-strong hover:border-text-control',
      readonly && !disabled ? 'bg-background-soft' : '',
    ])}
  >
    {#if leading}
      <span class="inline-flex shrink-0 items-center text-text-muted" aria-hidden="true">
        {@render leading()}
      </span>
    {/if}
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
      type={type === 'password' && revealed ? 'text' : type}
      {value}
      {placeholder}
      {disabled}
      {readonly}
      {required}
      {inputmode}
      {autocomplete}
      {name}
      aria-invalid={error ? 'true' : undefined}
      aria-describedby={error ? `${id}-error` : helper ? `${id}-helper` : undefined}
      oninput={(event) => {
        value = event.currentTarget.value;
        oninput?.(value);
      }}
    />
    {#if type === 'password'}
      <button
        type="button"
        class={cn([
          'password-toggle relative inline-grid size-7 shrink-0 place-items-center rounded-small',
          'text-text-muted',
          'focus-visible:outline-none',
          'enabled:hover:bg-background-soft enabled:hover:text-text-primary',
          'disabled:cursor-not-allowed disabled:opacity-45',
        ])}
        aria-label={revealed
          ? $i18n.t('textField.hidePassword')
          : $i18n.t('textField.showPassword')}
        {disabled}
        onclick={() => {
          revealed = !revealed;
        }}
      >
        <Icon name="eye" size="small" />
      </button>
    {/if}
    {#if trailing}
      {@render trailing()}
    {/if}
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
  {:else if helper}
    <p id={`${id}-helper`} class="font-ui text-meta text-text-muted">{helper}</p>
  {/if}
</div>

<style>
  .password-toggle::before {
    content: '';
    position: absolute;
    inset: -8px;
  }

  .password-toggle:focus-visible {
    box-shadow:
      inset 0 0 0 var(--focus-ring-width) var(--color-focus-ring),
      inset 0 0 0 calc(var(--focus-ring-width) * 2) var(--color-background-screen);
  }
</style>
