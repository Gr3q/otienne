<script lang="ts">
  import type { ConnectionDraft } from '../../auth/types';
  import Button from '../ui/button.svelte';
  import Icon from '../ui/icon.svelte';
  import TextField from '../ui/text-field.svelte';
  import { i18n } from '../../i18n';
  import { dataLocationHelpKey, defaultService, serviceById, services } from '../../auth/services';
  import { cn } from '../../utils/cn';

  interface Props {
    initialServerAddress?: string | undefined;
    initialServiceId?: string | undefined;
    busy?: boolean;
    onback?: (() => void) | undefined;
    onsubmit: (draft: ConnectionDraft) => void;
  }

  let {
    initialServerAddress = '',
    initialServiceId = defaultService.id,
    busy = false,
    onback,
    onsubmit,
  }: Props = $props();

  const serviceSelectId = $props.id();

  let serviceId = $state(defaultService.id);
  let serverAddress = $state('');

  const selectedService = $derived(serviceById(serviceId) ?? defaultService);
  const needsServerAddress = $derived(selectedService.dataLocation !== 'local');
  const trimmedAddress = $derived(serverAddress.trim());
  const submitDisabled = $derived(busy || (needsServerAddress && trimmedAddress.length === 0));

  $effect(() => {
    serviceId = serviceById(initialServiceId)?.id ?? defaultService.id;
    serverAddress = initialServerAddress;
  });

  const submit = () => {
    if (submitDisabled) {
      return;
    }

    onsubmit(needsServerAddress ? { serverAddress: trimmedAddress, serviceId } : { serviceId });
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
    <label for={serviceSelectId} class="font-ui text-label text-text-control">
      {$i18n.t('auth.connect.serviceLabel')}
    </label>
    <div class="relative">
      <select
        id={serviceSelectId}
        bind:value={serviceId}
        disabled={busy}
        class={cn([
          'min-h-11.5 w-full appearance-none rounded-control border border-border-strong bg-background-surface pr-9 pl-3.25',
          'font-ui text-body-ui text-text-primary',
          'focus-visible:border-focus-ring focus-visible:shadow-[inset_0_0_0_var(--focus-halo-width)_var(--color-focus-halo)] focus-visible:outline-none',
          'disabled:cursor-not-allowed disabled:border-border-strong disabled:bg-background-soft disabled:text-text-muted disabled:opacity-55',
        ])}
      >
        {#each services as service (service.id)}
          <option value={service.id}>{$i18n.t(service.labelKey)}</option>
        {/each}
      </select>
      <span
        class="pointer-events-none absolute inset-y-0 right-3.25 inline-flex items-center text-text-muted"
        aria-hidden="true"
      >
        <Icon name="chevron-down" size="small" />
      </span>
    </div>
    <p class="font-ui text-meta leading-[1.35] text-text-muted">
      {$i18n.t(dataLocationHelpKey(selectedService.dataLocation))}
    </p>
  </div>

  {#if needsServerAddress}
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
  {/if}

  <Button disabled={submitDisabled} fullWidth pending={busy} type="submit">
    {busy ? $i18n.t('auth.connect.connecting') : $i18n.t('auth.connect.connect')}
  </Button>

  {#if onback}
    <Button fullWidth variant="ghost" onclick={onback}>{$i18n.t('common.back')}</Button>
  {/if}
</form>
