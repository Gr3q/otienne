<script lang="ts">
  import { page } from '$app/state';
  import { onMount } from 'svelte';
  import { AuthFlow } from '../../lib/auth/auth-flow.svelte';
  import { provideAuthFlow } from '../../lib/auth/auth-flow-context';
  import { sameAccount } from '../../lib/auth/display';
  import type { ConnectionDraft, CredentialValues } from '../../lib/auth/types';
  import AccountMenuSheet from '../../lib/components/auth/account-menu-sheet.svelte';
  import AuthMessageScreen from '../../lib/components/auth/auth-message-screen.svelte';
  import AuthScreen from '../../lib/components/auth/auth-screen.svelte';
  import ConnectForm from '../../lib/components/auth/connect-form.svelte';
  import CredentialsForm from '../../lib/components/auth/credentials-form.svelte';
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
  let handledReauthRedirect = '';

  const overlay = $derived(currentOverlay());
  const activeSession = $derived(flow.snapshot.activeSession);

  const reauthMessageActions = $derived(
    flow.message === undefined
      ? []
      : flow.message.actions.map((action) => ({
          label: action.label,
          onclick: () => {
            void action.run();
          },
          ...(action.variant === undefined ? {} : { variant: action.variant }),
        })),
  );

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
      await flow.reauthenticateExpired();
    } finally {
      reauthenticating = false;
    }
  };

  const submitReauthCredentials = async (values: Readonly<CredentialValues>): Promise<void> => {
    await flow.submitCredentials(values);
  };

  const submitReauthConnect = async (draft: Readonly<ConnectionDraft>): Promise<void> => {
    await flow.submitConnect(draft);
  };

  const cancelReauth = async (): Promise<void> => {
    await flow.cancelReauth();
  };

  $effect(() => {
    void page.state;
    void page.url.pathname;
    notifyPageChanged();
  });

  $effect(() => {
    if (flow.reauthStep !== 'redirect') {
      return;
    }

    const attemptId = flow.redirect?.attemptId;

    if (attemptId === undefined || attemptId === handledReauthRedirect) {
      return;
    }

    handledReauthRedirect = attemptId;

    void flow.performRedirect();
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
      open={flow.expiredSession !== undefined && flow.reauthStep === undefined}
    />
    {#if flow.reauthStep !== undefined}
      <div class="absolute inset-0 z-50 flex flex-col overflow-y-auto bg-background-screen">
        {#if flow.reauthStep === 'connect'}
          <AuthScreen copy={$i18n.t('auth.connect.copy')} title={$i18n.t('auth.connect.title')}>
            {#key flow.connectFormKey}
              <ConnectForm
                busy={flow.connecting}
                initialServerAddress={flow.connectContext.serverAddress}
                initialServiceId={flow.connectContext.serviceId}
                onback={() => {
                  void cancelReauth();
                }}
                onsubmit={(draft) => {
                  void submitReauthConnect(draft);
                }}
              />
            {/key}
          </AuthScreen>
        {:else if flow.reauthStep === 'credentials' && flow.credentials !== undefined}
          <AuthScreen
            copy={flow.credentials.help ?? $i18n.t('auth.credentials.copy')}
            title={$i18n.t('auth.credentials.title')}
          >
            {#key flow.credentials.attemptId}
              <CredentialsForm
                backLabel={flow.authContext?.serviceId === 'local'
                  ? $i18n.t('common.back')
                  : undefined}
                busy={flow.credentials.busy}
                error={flow.credentials.error}
                fields={flow.credentials.fields}
                initialValues={flow.credentials.initialValues}
                onback={() => {
                  flow.changeServer();
                }}
                onsubmit={(values) => {
                  void submitReauthCredentials(values);
                }}
              />
            {/key}
          </AuthScreen>
        {:else if flow.reauthStep === 'redirect'}
          <AuthScreen
            centered
            copy={$i18n.t('auth.redirect.copy')}
            title={$i18n.t('auth.redirect.title')}
          >
            <div class="flex gap-1" aria-hidden="true">
              <span class="skeleton-pulse size-1.5 rounded-pill bg-border-strong"></span>
              <span class="skeleton-pulse size-1.5 rounded-pill bg-border-strong"></span>
              <span class="skeleton-pulse size-1.5 rounded-pill bg-border-strong"></span>
            </div>
          </AuthScreen>
        {:else if flow.reauthStep === 'message' && flow.message !== undefined}
          <AuthMessageScreen
            actions={reauthMessageActions}
            copy={flow.message.copy}
            title={flow.message.title}
          />
        {/if}
      </div>
    {/if}
  {/if}
</div>
