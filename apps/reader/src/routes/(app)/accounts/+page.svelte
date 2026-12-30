<script lang="ts">
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import { defaultService } from '../../../lib/auth/services';
  import SavedAccountsScreen from '../../../lib/components/auth/saved-accounts-screen.svelte';
  import Dialog from '../../../lib/components/blocks/dialog.svelte';
  import type { DialogAction } from '../../../lib/components/blocks/types';
  import { i18n } from '../../../lib/i18n';
  import type { SavedAccount } from '../../../lib/auth/types';
  import { AUTH_PATHS } from '../../../lib/navigation/routes';
  import {
    applyAuthEvent,
    currentOverlay,
    dismissOverlay,
    openOverlay,
    pushRoute,
  } from '../../../lib/platform/app-navigation';

  const flow = useAuthFlow();
  const activeSession = $derived(flow.snapshot.activeSession);
  const overlay = $derived(currentOverlay());
  const removeDialogOpen = $derived(overlay === 'remove-account');

  let accountToRemove = $state<SavedAccount>();

  const currentAccount = $derived(
    activeSession === undefined
      ? undefined
      : {
          connectionId: activeSession.connectionId,
          userId: activeSession.identity.userId,
        },
  );

  const cancelRemove = (): void => {
    if (flow.removeBusy) {
      return;
    }

    accountToRemove = undefined;
    dismissOverlay();
  };

  const confirmRemove = (): void => {
    const target = accountToRemove;

    if (target === undefined) {
      return;
    }

    void (async () => {
      const event = await flow.removeAccount(target);

      if (event === undefined) {
        accountToRemove = undefined;
        dismissOverlay();
        return;
      }

      accountToRemove = undefined;
      await applyAuthEvent(event);
    })();
  };

  const removeDialogActions = $derived<readonly DialogAction[]>([
    {
      disabled: flow.removeBusy,
      label: $i18n.t('auth.removeAccount.cancel'),
      onclick: cancelRemove,
      variant: 'ghost',
    },
    {
      label: flow.removeBusy
        ? $i18n.t('auth.removeAccount.removing')
        : $i18n.t('auth.removeAccount.confirm'),
      onclick: confirmRemove,
      pending: flow.removeBusy,
      variant: 'primary',
    },
  ]);

  const selectAccount = (account: SavedAccount): void => {
    void (async () => {
      const event = await flow.selectAccount(account);
      await applyAuthEvent(event);
    })();
  };

  const requestRemove = (account: SavedAccount): void => {
    accountToRemove = account;
    void openOverlay('remove-account');
  };

  const addAccount = (): void => {
    flow.openConnect(defaultService.id, '', true);
    void pushRoute(AUTH_PATHS.connect);
  };

  $effect(() => {
    if (!removeDialogOpen) {
      accountToRemove = undefined;
    }
  });
</script>

<SavedAccountsScreen
  accounts={flow.snapshot.accounts}
  busyKey={flow.savedAccountsBusyKey}
  {currentAccount}
  error={flow.savedAccountsError}
  onadd={addAccount}
  onback={activeSession === undefined
    ? undefined
    : () => {
        globalThis.history.back();
      }}
  onremove={requestRemove}
  onselect={selectAccount}
/>

<Dialog
  actions={removeDialogActions}
  oncancel={cancelRemove}
  open={removeDialogOpen}
  title={$i18n.t('auth.removeAccount.title')}
>
  <p>{$i18n.t('auth.removeAccount.body')}</p>
</Dialog>
