<script lang="ts">
  import { accountKey, identityDisplayName, identityInitial } from '../../auth/display';
  import { serviceLabelKey } from '../../auth/services';
  import type { AccountRef, SavedAccount } from '../../auth/types';
  import { i18n } from '../../i18n';
  import AuthScreen from './auth-screen.svelte';
  import Banner from '../ui/banner.svelte';
  import Button from '../ui/button.svelte';
  import Icon from '../ui/icon.svelte';

  interface Props {
    accounts: readonly SavedAccount[];
    currentAccount?: AccountRef | undefined;
    busyKey?: string | undefined;
    error?: string | undefined;
    onselect: (account: SavedAccount) => void;
    onadd: () => void;
    onremove: (account: SavedAccount) => void;
    onback?: (() => void) | undefined;
  }

  let { accounts, currentAccount, busyKey, error, onselect, onadd, onremove, onback }: Props =
    $props();

  const isCurrent = (account: SavedAccount): boolean =>
    currentAccount !== undefined &&
    currentAccount.connectionId === account.account.connectionId &&
    currentAccount.userId === account.account.userId;
</script>

<AuthScreen copy={$i18n.t('auth.savedAccounts.copy')} title={$i18n.t('auth.savedAccounts.title')}>
  {#if error !== undefined && error.length > 0}
    <Banner message={error} variant="error" />
  {/if}

  <div class="flex flex-col gap-2.5">
    {#each accounts as account (accountKey(account.account))}
      <div
        class="flex flex-col gap-1.5 rounded-medium border border-border-default bg-background-surface px-2.75 pt-2.75 pb-1.75"
      >
        <button
          type="button"
          class="flex min-h-11 w-full items-center gap-2.5 rounded-small p-1 text-left select-none focus-visible:shadow-[inset_0_0_0_var(--focus-ring-width)_var(--color-focus-ring)] focus-visible:outline-none disabled:cursor-progress disabled:opacity-60"
          aria-busy={busyKey === accountKey(account.account) ? 'true' : undefined}
          disabled={busyKey !== undefined}
          onclick={() => {
            onselect(account);
          }}
        >
          <span
            class="inline-grid size-8 shrink-0 place-items-center rounded-full bg-background-soft font-ui text-[11.5px] font-bold text-text-primary"
            aria-hidden="true"
          >
            {identityInitial(account.identity, $i18n.t('topBar.accountInitialFallback'))}
          </span>
          <span class="flex min-w-0 flex-1 flex-col gap-0.5">
            <span class="truncate font-ui text-body-ui font-bold text-text-primary">
              {identityDisplayName(account.identity)}
            </span>
            <span class="truncate font-ui text-[10.5px] text-text-muted">
              {$i18n.t(
                serviceLabelKey(account.serviceId),
              )}{#if account.displayAddress.length > 0}{' · '}{account.displayAddress}{/if}
            </span>
            {#if !account.hasStoredAccess}
              <span class="font-ui text-[10.5px] text-text-muted">
                {$i18n.t('auth.savedAccounts.signInNeeded')}
              </span>
            {/if}
          </span>
          <span class="inline-flex shrink-0 items-center text-text-muted" aria-hidden="true">
            <Icon name="chevron" size="small" />
          </span>
        </button>
        <div class="flex items-center gap-2">
          {#if busyKey === accountKey(account.account)}
            <span class="font-ui text-meta font-semibold text-text-muted" role="status">
              {$i18n.t('auth.savedAccounts.selecting')}
            </span>
          {:else if isCurrent(account)}
            <span class="font-ui text-meta font-semibold text-text-muted">
              {$i18n.t('auth.savedAccounts.current')}
            </span>
          {/if}
          <Button
            aria-label={$i18n.t('auth.savedAccounts.removeWithAccount', {
              name: identityDisplayName(account.identity),
            })}
            class="ml-auto"
            disabled={busyKey !== undefined}
            onclick={() => {
              onremove(account);
            }}
            size="small"
            variant="ghost"
          >
            {$i18n.t('auth.savedAccounts.remove')}
          </Button>
        </div>
      </div>
    {/each}
  </div>

  <Button fullWidth onclick={onadd}>{$i18n.t('auth.savedAccounts.addAnother')}</Button>

  <p class="text-center font-ui text-meta leading-[1.35] text-text-muted">
    {$i18n.t('auth.savedAccounts.note')}
  </p>

  {#if onback}
    <Button fullWidth variant="ghost" onclick={onback}>{$i18n.t('auth.savedAccounts.back')}</Button>
  {/if}
</AuthScreen>
