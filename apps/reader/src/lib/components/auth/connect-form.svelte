<script lang="ts">
  import Button from '../ui/button.svelte';
  import Icon from '../ui/icon.svelte';
  import TextField from '../ui/text-field.svelte';
  import { i18n } from '../../i18n';
  import { dataLocationHelpKey, defaultService, serviceLabelKey } from '../../auth/services';

  interface Props {
    initialServerAddress?: string | undefined;
    busy?: boolean;
    onback?: (() => void) | undefined;
    onsubmit: (serverAddress: string) => void;
  }

  let { initialServerAddress = '', busy = false, onback, onsubmit }: Props = $props();

  let serverAddress = $state('');
  const trimmedAddress = $derived(serverAddress.trim());
  const submitDisabled = $derived(busy || trimmedAddress.length === 0);

  $effect(() => {
    serverAddress = initialServerAddress;
  });

  const submit = () => {
    if (submitDisabled) {
      return;
    }

    onsubmit(trimmedAddress);
  };
</script>

<form
  class="flex flex-col gap-3.5"
  novalidate
  onsubmit={(event) => {
    event.preventDefault();
    submit();
  }}
>
  <div class="flex flex-col gap-1.5">
    <span class="font-ui text-label text-text-control">{$i18n.t('auth.connect.serviceLabel')}</span>
    <div
      class="flex min-h-11.5 items-center gap-2 rounded-control border border-border-default bg-background-soft px-3.25 font-ui text-body-ui text-text-primary"
    >
      <span class="min-w-0 flex-1">{$i18n.t(serviceLabelKey(defaultService.id))}</span>
      <Icon name="chevron-down" size="small" class="text-text-muted" />
    </div>
    <p class="font-ui text-meta leading-[1.35] text-text-muted">
      {$i18n.t(dataLocationHelpKey(defaultService.dataLocation))}
    </p>
  </div>

  <TextField
    autocapitalize="none"
    autocomplete="url"
    disabled={busy}
    helper={$i18n.t('auth.connect.serverHelp')}
    inputmode="url"
    label={$i18n.t('auth.connect.serverLabel')}
    oninput={(value) => {
      serverAddress = value;
    }}
    placeholder={$i18n.t('auth.connect.placeholder')}
    spellcheck={false}
    type="url"
    value={serverAddress}
  />

  <Button disabled={submitDisabled} fullWidth pending={busy} type="submit">
    {busy ? $i18n.t('auth.connect.connecting') : $i18n.t('auth.connect.connect')}
  </Button>

  {#if onback}
    <Button fullWidth variant="ghost" onclick={onback}>{$i18n.t('common.back')}</Button>
  {/if}
</form>
