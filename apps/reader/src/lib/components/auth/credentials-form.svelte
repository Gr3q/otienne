<script lang="ts">
  import type { CredentialField, CredentialValues } from '../../auth/types';
  import Button from '../ui/button.svelte';
  import Icon from '../ui/icon.svelte';
  import TextField from '../ui/text-field.svelte';
  import { i18n } from '../../i18n';

  interface Props {
    fields: readonly CredentialField[];
    initialValues?: Readonly<Record<string, string>> | undefined;
    error?: string | undefined;
    busy?: boolean;
    onback?: (() => void) | undefined;
    onsubmit: (values: CredentialValues) => void;
  }

  let { fields, initialValues, error, busy = false, onback, onsubmit }: Props = $props();

  let values = $state<Record<string, string>>({});
  let lastError = '';

  $effect(() => {
    const next: Record<string, string> = {};

    for (const field of fields) {
      const initial = field.secret ? undefined : initialValues?.[field.id];
      next[field.id] = initial ?? '';
    }

    values = next;
  });

  $effect(() => {
    const currentError = error ?? '';

    if (currentError.length > 0 && currentError !== lastError) {
      for (const field of fields) {
        if (field.secret) {
          values[field.id] = '';
        }
      }
    }

    lastError = currentError;
  });

  const submit = () => {
    if (busy) {
      return;
    }

    onsubmit({ ...values });
  };
</script>

<form
  class="flex flex-col gap-3.5"
  onsubmit={(event) => {
    event.preventDefault();
    submit();
  }}
>
  {#each fields as field (field.id)}
    <TextField
      {...field.help === undefined ? {} : { helper: field.help }}
      autocapitalize="none"
      autocomplete={field.secret ? 'current-password' : 'username'}
      disabled={busy}
      label={field.label}
      name={field.id}
      oninput={(value) => {
        values[field.id] = value;
      }}
      required
      spellcheck={false}
      type={field.secret ? 'password' : 'text'}
      value={values[field.id] ?? ''}
    />
  {/each}

  {#if error !== undefined && error.length > 0}
    <p
      class="flex items-start gap-1 font-ui text-meta leading-[1.35] font-semibold text-accent-caution-text"
      role="alert"
    >
      <span class="mt-px inline-flex shrink-0" aria-hidden="true">
        <Icon name="close" size="xsmall" />
      </span>
      <span>{error}</span>
    </p>
  {/if}

  <Button fullWidth pending={busy} type="submit">
    {busy ? $i18n.t('auth.credentials.submitting') : $i18n.t('auth.credentials.submit')}
  </Button>

  {#if onback}
    <Button fullWidth variant="ghost" onclick={onback}>
      {$i18n.t('auth.credentials.backToServer')}
    </Button>
  {/if}
</form>
