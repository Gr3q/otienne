<script lang="ts">
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import { AuthFlow } from '../lib/auth/auth-flow.svelte';
  import { identityInitial, sameAccount } from '../lib/auth/display';
  import AccountMenuSheet from '../lib/components/auth/account-menu-sheet.svelte';
  import AuthMessageScreen from '../lib/components/auth/auth-message-screen.svelte';
  import AuthScreen from '../lib/components/auth/auth-screen.svelte';
  import ConnectForm from '../lib/components/auth/connect-form.svelte';
  import CredentialsForm from '../lib/components/auth/credentials-form.svelte';
  import SavedAccountsScreen from '../lib/components/auth/saved-accounts-screen.svelte';
  import BottomNav from '../lib/components/blocks/bottom-nav.svelte';
  import Dialog from '../lib/components/blocks/dialog.svelte';
  import TopBar from '../lib/components/blocks/top-bar.svelte';
  import type { DialogAction } from '../lib/components/blocks/types';
  import { i18n } from '../lib/i18n';
  import { navigationViewForFlow } from '../lib/navigation/view';
  import { createAppHistory } from '../lib/platform/app-history';
  import { createTauriAuthPlatform } from '../lib/platform/tauri-auth';
  import { createTauriLocalState } from '../lib/platform/tauri-local-state';

  const TAB_TITLE_KEYS = {
    favourites: 'nav.favourites',
    feed: 'nav.feed',
    later: 'nav.later',
  } as const;

  const flow = new AuthFlow(createTauriAuthPlatform(), createTauriLocalState());
  const desiredNavigationView = $derived.by(() => navigationViewForFlow(flow));
  const appHistory = createAppHistory(flow, () => desiredNavigationView);

  $effect(() => {
    appHistory.handlePageState(page.state);
  });

  $effect(() => {
    appHistory.sync(desiredNavigationView, page.state);
  });

  const activeSession = $derived(flow.snapshot.activeSession);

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

  const removeDialogActions = $derived<readonly DialogAction[]>([
    {
      disabled: flow.removeBusy,
      label: $i18n.t('auth.removeAccount.cancel'),
      onclick: () => {
        flow.cancelRemove();
      },
      variant: 'ghost',
    },
    {
      label: flow.removeBusy
        ? $i18n.t('auth.removeAccount.removing')
        : $i18n.t('auth.removeAccount.confirm'),
      onclick: () => {
        void flow.confirmRemove();
      },
      pending: flow.removeBusy,
      variant: 'primary',
    },
  ]);

  const signOutDialogActions = $derived<readonly DialogAction[]>([
    {
      disabled: flow.signingOut,
      label: $i18n.t('accountMenu.signOutDialog.cancel'),
      onclick: () => {
        flow.cancelSignOut();
      },
      variant: 'ghost',
    },
    {
      label: flow.signingOut
        ? $i18n.t('accountMenu.signOutDialog.pending')
        : $i18n.t('accountMenu.signOutDialog.confirm'),
      onclick: () => {
        void flow.signOut();
      },
      pending: flow.signingOut,
      variant: 'primary',
    },
  ]);

  onMount(() => {
    void flow.initialize();
  });
</script>

<svelte:head>
  <title>Otium</title>
</svelte:head>

<div
  class="relative flex h-dvh w-full flex-col overflow-hidden bg-background-screen pt-[env(safe-area-inset-top)] pr-[env(safe-area-inset-right)] pl-[env(safe-area-inset-left)]"
>
  {#if flow.phase === 'loading'}
    <div class="flex flex-1 items-center justify-center" aria-busy="true"></div>
  {:else if flow.phase === 'connect'}
    <AuthScreen copy={$i18n.t('auth.connect.copy')} title={$i18n.t('auth.connect.title')}>
      {#key flow.connectFormKey}
        <ConnectForm
          busy={flow.connecting}
          initialServerAddress={flow.connectContext.serverAddress}
          onback={flow.connectContext.fromAccounts ? appHistory.back : undefined}
          onsubmit={(serverAddress) => {
            void flow.submitConnect(serverAddress);
          }}
        />
      {/key}
    </AuthScreen>
  {:else if flow.phase === 'credentials' && flow.credentials !== undefined}
    <AuthScreen
      copy={flow.credentials.help ?? $i18n.t('auth.credentials.copy')}
      title={$i18n.t('auth.credentials.title')}
    >
      {#key flow.credentials.attemptId}
        <CredentialsForm
          busy={flow.credentials.busy}
          error={flow.credentials.error}
          fields={flow.credentials.fields}
          initialValues={flow.credentials.initialValues}
          onback={() => {
            flow.changeServer();
          }}
          onsubmit={(values) => {
            void flow.submitCredentials(values);
          }}
        />
      {/key}
    </AuthScreen>
  {:else if flow.phase === 'message' && flow.message !== undefined}
    <AuthMessageScreen
      actions={flow.message.actions}
      copy={flow.message.copy}
      title={flow.message.title}
    />
  {:else if flow.phase === 'saved-accounts'}
    <SavedAccountsScreen
      accounts={flow.snapshot.accounts}
      busyKey={flow.savedAccountsBusyKey}
      {currentAccount}
      error={flow.savedAccountsError}
      onadd={() => {
        flow.openConnect('', true);
      }}
      onback={activeSession === undefined ? undefined : appHistory.back}
      onremove={(account) => {
        flow.requestRemove(account);
      }}
      onselect={(account) => {
        void flow.selectAccount(account);
      }}
    />
  {:else if flow.phase === 'shell' && activeSession !== undefined}
    <TopBar
      accountInitial={identityInitial(
        activeSession.identity,
        $i18n.t('topBar.accountInitialFallback'),
      )}
      onaccount={() => {
        flow.accountMenuOpen = true;
      }}
      onShowReadChange={(next) => {
        flow.setShowRead(next);
      }}
      showRead={flow.showReadByTab[flow.activeTab]}
      title={$i18n.t(TAB_TITLE_KEYS[flow.activeTab])}
    />
    <main class="flex-1"></main>
    <BottomNav
      active={flow.activeTab}
      onnavigate={(destination) => {
        flow.navigate(destination);
      }}
    />
    <AccountMenuSheet
      displayAddress={activeAccount?.displayAddress}
      identity={activeSession.identity}
      serviceId={activeAccount?.serviceId}
      onclose={() => {
        flow.accountMenuOpen = false;
      }}
      onsignout={() => {
        flow.requestSignOut();
      }}
      onswitchaccount={() => {
        flow.switchAccount();
      }}
      open={flow.accountMenuOpen}
    />
  {/if}

  <Dialog
    actions={signOutDialogActions}
    oncancel={() => {
      flow.cancelSignOut();
    }}
    open={flow.signOutConfirmOpen}
    title={$i18n.t('accountMenu.signOutDialog.title')}
  >
    <p>{$i18n.t('accountMenu.signOutDialog.body')}</p>
  </Dialog>

  <Dialog
    actions={removeDialogActions}
    oncancel={() => {
      flow.cancelRemove();
    }}
    open={flow.accountToRemove !== undefined}
    title={$i18n.t('auth.removeAccount.title')}
  >
    <p>{$i18n.t('auth.removeAccount.body')}</p>
  </Dialog>
</div>
