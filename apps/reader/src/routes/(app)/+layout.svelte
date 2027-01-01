<script lang="ts">
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import { AuthFlow } from '../../lib/auth/auth-flow.svelte';
  import { provideAuthFlow } from '../../lib/auth/auth-flow-context';
  import { sameAccount } from '../../lib/auth/display';
  import AccountMenuSheet from '../../lib/components/auth/account-menu-sheet.svelte';
  import SessionExpiredDialog from '../../lib/components/auth/session-expired-dialog.svelte';
  import Dialog from '../../lib/components/blocks/dialog.svelte';
  import type { DialogAction } from '../../lib/components/blocks/types';
  import { i18n } from '../../lib/i18n';
  import { AUTH_PATHS } from '../../lib/navigation/routes';
  import {
    applyAuthEvent,
    applyInitialAuthEvent,
    currentOverlay,
    dismissOverlay,
    notifyPageChanged,
    openOverlay,
    replaceOverlayWithRoute,
  } from '../../lib/platform/app-navigation';
  import { createTauriAuthPlatform } from '../../lib/platform/tauri-auth';
  import { createTauriLocalState } from '../../lib/platform/tauri-local-state';

  let { children } = $props();

  const flow = new AuthFlow(createTauriAuthPlatform(), createTauriLocalState());
  provideAuthFlow(flow);

  let entered = $state(false);
  let reauthenticating = $state(false);

  const overlay = $derived(currentOverlay());
  const activeSession = $derived(flow.snapshot.activeSession);

  const accountMenuOpen = $derived(
    activeSession !== undefined && (overlay === 'account-menu' || overlay === 'sign-out'),
  );

  const signOutConfirmOpen = $derived(activeSession !== undefined && overlay === 'sign-out');

  const currentAccount = $derived(
    activeSession === undefined
      ? undefined
      : {
          connectionId: activeSession.connectionId,
          userId: activeSession.identity.userId,
        },
  );

  const activeAccount = $derived(
    currentAccount === undefined
      ? undefined
      : flow.snapshot.accounts.find((account) => sameAccount(account.account, currentAccount)),
  );

  const signOutDialogActions = $derived<readonly DialogAction[]>([
    {
      disabled: flow.signingOut,
      label: $i18n.t('accountMenu.signOutDialog.cancel'),
      onclick: () => {
        if (!flow.signingOut) {
          dismissOverlay();
        }
      },
      variant: 'ghost',
    },
    {
      label: flow.signingOut
        ? $i18n.t('accountMenu.signOutDialog.pending')
        : $i18n.t('accountMenu.signOutDialog.confirm'),
      onclick: () => {
        void confirmSignOut();
      },
      pending: flow.signingOut,
      variant: 'primary',
    },
  ]);

  const confirmSignOut = async (): Promise<void> => {
    const event = await flow.signOut();
    await applyAuthEvent(event);
  };

  const switchAccount = (): void => {
    flow.openSavedAccounts();
    void replaceOverlayWithRoute(AUTH_PATHS.accounts);
  };

  const requestSignOut = (): void => {
    void openOverlay('sign-out');
  };

  const closeSessionExpired = (): void => {
    if (!reauthenticating) {
      flow.dismissSessionExpired();
    }
  };

  const signInAfterExpiry = async (): Promise<void> => {
    if (reauthenticating) {
      return;
    }

    reauthenticating = true;

    try {
      const event = await flow.reauthenticateExpired();
      await applyAuthEvent(event);
    } finally {
      reauthenticating = false;
    }
  };

  $effect(() => {
    void page.state;
    void page.url.pathname;
    notifyPageChanged();
  });

  onMount(() => {
    void (async () => {
      const event = await flow.initialize();
      await applyInitialAuthEvent(event);
      entered = true;
    })();
  });
</script>

<svelte:head>
  <title>Otium</title>
</svelte:head>

<div
  class="relative flex h-dvh w-full flex-col overflow-hidden bg-background-screen pt-[env(safe-area-inset-top)] pr-[env(safe-area-inset-right)] pl-[env(safe-area-inset-left)]"
>
  {#if !flow.ready || !entered}
    <div class="flex flex-1 items-center justify-center" aria-busy="true"></div>
  {:else}
    {@render children()}

    {#if activeSession !== undefined}
      <AccountMenuSheet
        displayAddress={activeAccount?.displayAddress}
        identity={activeSession.identity}
        serviceId={activeAccount?.serviceId}
        onclose={dismissOverlay}
        onsignout={requestSignOut}
        onswitchaccount={switchAccount}
        open={accountMenuOpen}
      />
      <Dialog
        actions={signOutDialogActions}
        oncancel={() => {
          if (!flow.signingOut) {
            dismissOverlay();
          }
        }}
        open={signOutConfirmOpen}
        title={$i18n.t('accountMenu.signOutDialog.title')}
      >
        <p>{$i18n.t('accountMenu.signOutDialog.body')}</p>
      </Dialog>
    {/if}
    <SessionExpiredDialog
      busy={reauthenticating}
      onnotnow={closeSessionExpired}
      onsignin={() => {
        void signInAfterExpiry();
      }}
      open={flow.expiredSession !== undefined}
    />
  {/if}
</div>
