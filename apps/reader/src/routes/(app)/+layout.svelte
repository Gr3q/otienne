<script lang="ts">
  // oxlint-disable eslint/max-lines -- The app shell layout coordinates auth overlays, focus/back handling, and redirect failure listeners together.

  import { onNavigate } from '$app/navigation';
  import { page } from '$app/state';
  import { onDestroy, onMount, tick } from 'svelte';
  import { AuthFlow } from '../../lib/auth/auth-flow.svelte';
  import { provideAuthFlow } from '../../lib/auth/auth-flow-context';
  import { sameAccount } from '../../lib/auth/display';
  import type { ConnectionDraft, CredentialValues } from '../../lib/auth/types';
  import AccountMenuSheet from '../../lib/components/auth/account-menu-sheet.svelte';
  import AuthMessageScreen from '../../lib/components/auth/auth-message-screen.svelte';
  import AuthScreen from '../../lib/components/auth/auth-screen.svelte';
  import ConnectForm from '../../lib/components/auth/connect-form.svelte';
  import CredentialsForm from '../../lib/components/auth/credentials-form.svelte';
  import RedirectScreen from '../../lib/components/auth/redirect-screen.svelte';
  import SessionExpiredDialog from '../../lib/components/auth/session-expired-dialog.svelte';
  import Dialog from '../../lib/components/blocks/dialog.svelte';
  import { focusTrap } from '../../lib/components/blocks/overlay';
  import type { DialogAction } from '../../lib/components/blocks/types';
  import { i18n } from '../../lib/i18n';
  import { resolveFocusTarget, restoreFocus } from '../../lib/navigation/focus-return';
  import { AUTH_PATHS, authLandingPath } from '../../lib/navigation/routes';
  import { listenForBackButton } from '../../lib/platform/app-back';
  import {
    applyAuthEvent,
    applyInitialAuthEvent,
    applyNavigationTransition,
    currentOverlay,
    dismissOverlay,
    notifyPageChanged,
    openOverlay,
    replaceOverlayWithRoute,
  } from '../../lib/platform/app-navigation';
  import { createTauriAuthPlatform } from '../../lib/platform/tauri-auth';
  import { createTauriLocalNetwork } from '../../lib/platform/tauri-local-network';
  import { createTauriLocalState } from '../../lib/platform/tauri-local-state';

  let { children } = $props();

  const authPlatform = createTauriAuthPlatform();
  const flow = new AuthFlow(authPlatform, createTauriLocalState(), createTauriLocalNetwork());

  provideAuthFlow(flow);

  let entered = $state(false);

  onNavigate((navigation) => {
    if (!entered) {
      return;
    }

    return applyNavigationTransition(navigation);
  });

  let reauthenticating = $state(false);
  let reauthOpening = $state(false);
  let reauthCancelling = $state(false);
  let handledReauthRedirect = '';
  let handledReauthReturnToken = flow.reauthCompletedToken;
  let sawExpiredSession = false;
  const focusReturn: { target?: HTMLElement | undefined } = {};
  let stopped = false;
  const stopRedirectFailureListeners: (() => void)[] = [];

  const reauthTitleId = $props.id();
  const overlay = $derived(currentOverlay());
  const activeSession = $derived(flow.snapshot.activeSession);

  const expiredDialogOpen = $derived(
    flow.expiredSession !== undefined && flow.reauthStep === undefined,
  );

  const modalOpen = $derived(flow.reauthStep !== undefined);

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
    if (reauthCancelling) {
      return;
    }

    reauthCancelling = true;

    try {
      await flow.cancelReauth();
    } finally {
      reauthCancelling = false;
    }
  };

  const openReauthBrowser = (): void => {
    if (reauthOpening || reauthCancelling) {
      return;
    }

    reauthOpening = true;

    void (async () => {
      try {
        await flow.openRedirect();
      } finally {
        reauthOpening = false;
      }
    })();
  };

  const reauthFocusTrap = focusTrap(
    () => {
      void cancelReauth();
    },
    { returnFocusOnDeactivate: false },
  );

  $effect.pre(() => {
    const expired = flow.expiredSession !== undefined;

    if (expired && !sawExpiredSession) {
      const active = document.activeElement;

      focusReturn.target =
        active instanceof HTMLElement && active !== document.body ? active : undefined;
    }

    sawExpiredSession = expired;
  });

  $effect(() => {
    const token = flow.reauthCompletedToken;

    if (token === handledReauthReturnToken) {
      return;
    }

    handledReauthReturnToken = token;
    const { target } = focusReturn;

    void tick().then(() => {
      restoreFocus(target);
    });
  });

  $effect(() => {
    const reauthActive = flow.reauthStep !== undefined;
    const expiredActive = flow.expiredSession !== undefined && !reauthActive;

    if (!reauthActive && !expiredActive) {
      return;
    }

    let disposed = false;
    const listener: { cleanup?: (() => void) | undefined } = {};

    void listenForBackButton(() => {
      if (reauthActive) {
        void cancelReauth();
        return;
      }

      closeSessionExpired();
    }).then((cleanup) => {
      if (disposed) {
        cleanup?.();
        return;
      }

      listener.cleanup = cleanup;
    });

    return () => {
      disposed = true;
      listener.cleanup?.();
    };
  });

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

  const redirectFailureEvent = async (): Promise<void> => {
    const event = await flow.handleRedirectFailureEvent();

    if (event !== undefined && flow.reauthStep === undefined) {
      await applyAuthEvent(event);
    }
  };

  const startRedirectFailureListener = async (): Promise<void> => {
    if (stopped) {
      return;
    }

    const stop = await authPlatform.listenForRedirectFailure?.(() => {
      void redirectFailureEvent();
    });

    if (stopped) {
      stop?.();
      return;
    }

    if (stop !== undefined) {
      stopRedirectFailureListeners.push(stop);
    }

    await redirectFailureEvent();
  };

  const start = async (): Promise<void> => {
    const event = await flow.initialize();

    await applyInitialAuthEvent(event, authLandingPath(flow.snapshot.accounts));
    entered = true;
    await startRedirectFailureListener();
  };

  onMount(() => {
    void start();
  });

  onDestroy(() => {
    stopped = true;

    for (const stop of stopRedirectFailureListeners) {
      stop();
    }

    stopRedirectFailureListeners.length = 0;
  });
</script>

<svelte:head>
  <title>CalmColumn</title>
</svelte:head>

<div
  class="relative flex h-dvh w-full flex-col overflow-hidden bg-background-screen pt-[env(safe-area-inset-top)] pr-[env(safe-area-inset-right)] pl-[env(safe-area-inset-left)]"
>
  {#if !flow.ready || !entered}
    <div class="flex flex-1 items-center justify-center" aria-busy="true"></div>
  {:else}
    <div class="contents" inert={modalOpen}>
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
    </div>
    <SessionExpiredDialog
      busy={reauthenticating}
      onnotnow={closeSessionExpired}
      onsignin={() => {
        void signInAfterExpiry();
      }}
      open={expiredDialogOpen}
      returnFocus={() => resolveFocusTarget(focusReturn.target)}
    />
    {#if flow.reauthStep !== undefined}
      {#key flow.reauthStep}
        <div
          class="absolute inset-0 z-50 flex flex-col overflow-y-auto bg-background-screen"
          role="dialog"
          aria-modal="true"
          aria-labelledby={reauthTitleId}
          tabindex="-1"
          {@attach reauthFocusTrap}
        >
          {#if flow.reauthStep === 'connect'}
            <AuthScreen
              copy={$i18n.t('auth.connect.copy')}
              title={$i18n.t('auth.connect.title')}
              titleId={reauthTitleId}
            >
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
              titleId={reauthTitleId}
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
            <RedirectScreen
              cancelling={reauthCancelling}
              oncancel={() => {
                void cancelReauth();
              }}
              onopen={openReauthBrowser}
              opening={reauthOpening}
              titleId={reauthTitleId}
            />
          {:else if flow.reauthStep === 'message' && flow.message !== undefined}
            <AuthMessageScreen
              actions={reauthMessageActions}
              copy={flow.message.copy}
              title={flow.message.title}
              titleId={reauthTitleId}
            />
          {/if}
        </div>
      {/key}
    {/if}
  {/if}
</div>
