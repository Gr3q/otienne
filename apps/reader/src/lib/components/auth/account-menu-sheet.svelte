<script lang="ts">
  import { identityDisplayName, identityUsername } from '../../auth/display';
  import { serviceLabelKey } from '../../auth/services';
  import type { UserIdentity } from '../../auth/types';
  import { i18n } from '../../i18n';
  import Sheet from '../blocks/sheet.svelte';
  import Button from '../ui/button.svelte';
  import Icon from '../ui/icon.svelte';

  interface Props {
    open: boolean;
    identity: UserIdentity;
    displayAddress?: string | undefined;
    serviceId?: string | undefined;
    onclose: () => void;
    onswitchaccount: () => void;
    onsignout: () => void;
  }

  let { open, identity, displayAddress, serviceId, onclose, onswitchaccount, onsignout }: Props =
    $props();
</script>

<Sheet {open} {onclose} title={$i18n.t('accountMenu.title')}>
  <div class="flex flex-col gap-3 pb-2">
    <div class="flex flex-col gap-1">
      <span class="font-ui text-[10px] font-extrabold tracking-[0.07em] text-text-muted uppercase">
        {$i18n.t('accountMenu.signedIn')}
      </span>
      <div
        class="rounded-control border border-border-default bg-background-surface px-2.75 py-2.5"
      >
        <div class="font-ui text-body-ui font-bold text-text-primary">
          {identityDisplayName(identity)}
        </div>
        <div class="mt-0.5 font-ui text-meta text-text-muted">
          {#if serviceId !== undefined}
            {$i18n.t(
              serviceLabelKey(serviceId),
            )}{#if displayAddress !== undefined && displayAddress.length > 0}{' · '}{displayAddress}{/if}
          {:else if displayAddress !== undefined && displayAddress.length > 0}
            {$i18n.t('auth.connect.serviceValue')} · {displayAddress}
          {:else}
            {identityUsername(identity)}
          {/if}
        </div>
      </div>
    </div>

    <button
      type="button"
      class="flex min-h-11 w-full items-center justify-between gap-2 rounded-control border border-border-default bg-background-surface px-3 text-left font-ui text-body-ui text-text-primary select-none hover:bg-background-soft focus-visible:shadow-[inset_0_0_0_var(--focus-ring-width)_var(--color-focus-ring)] focus-visible:outline-none"
      onclick={onswitchaccount}
    >
      <span>{$i18n.t('accountMenu.switchAccount')}</span>
      <span class="inline-flex shrink-0 items-center text-text-muted" aria-hidden="true">
        <Icon name="chevron" size="small" />
      </span>
    </button>

    <p class="font-ui text-meta leading-[1.4] text-text-muted">
      {$i18n.t('accountMenu.preferencesNote')}
    </p>

    <Button class="text-accent-caution-text" fullWidth variant="ghost" onclick={onsignout}>
      {$i18n.t('accountMenu.signOut')}
    </Button>
  </div>
</Sheet>
