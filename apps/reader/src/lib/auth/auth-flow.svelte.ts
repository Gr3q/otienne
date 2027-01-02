// oxlint-disable eslint/max-lines -- AuthFlow keeps one auth state machine together; its transitions share one set of state.
// oxlint-disable eslint/max-statements -- AuthFlow transitions guard several state updates per auth step.

import { get } from 'svelte/store';
import { i18n } from '../i18n';
import type { AuthPlatform } from '../platform/auth-platform';
import type {
  LocalNetworkPermissionStatus,
  LocalNetworkPlatform,
} from '../platform/local-network-platform';
import type { LocalStatePlatform, ReaderPreferences } from '../platform/local-state-platform';
import type {
  AuthEvent,
  ConnectContext,
  CredentialsState,
  ErrorActions,
  FlowContext,
  MessageAction,
  MessageState,
  ReauthStep,
  RedirectState,
  StartAuthRequest,
  TabDestination,
} from './auth-flow-types';
import { accountKey, sameAccount } from './display';
import { errorCopy } from './error-copy';
import { AuthCallError, toAuthCallError } from './errors';
import { credentialHelpKey, isServerService } from './services';
import type {
  AccountRef,
  AuthErrorCategory,
  AuthSnapshot,
  AuthStep,
  ConnectionDraft,
  CredentialField,
  CredentialValues,
  PendingRedirect,
  RedirectFailure,
  RedirectResult,
  SavedAccount,
  Session,
} from './types';

const USERNAME_FIELD_ID = 'username';

const DEFAULT_SHOW_READ_BY_TAB: Readonly<Record<TabDestination, boolean>> = {
  favourites: true,
  feed: false,
  later: true,
};

const assertNever = (value: never): never => {
  throw new Error(`Unexpected auth step: ${String(value)}`);
};

const showReadPreferenceKey = (page: TabDestination): string => `show_read.${page}`;

const showReadPreference = (
  preferences: Readonly<ReaderPreferences>,
  page: TabDestination,
): boolean | undefined => {
  const value = preferences.values[showReadPreferenceKey(page)];

  return typeof value === 'boolean' ? value : undefined;
};

const showReadByTabFromPreferences = (
  preferences: Readonly<ReaderPreferences>,
): Record<TabDestination, boolean> => ({
  favourites: showReadPreference(preferences, 'favourites') ?? DEFAULT_SHOW_READ_BY_TAB.favourites,
  feed: showReadPreference(preferences, 'feed') ?? DEFAULT_SHOW_READ_BY_TAB.feed,
  later: showReadPreference(preferences, 'later') ?? DEFAULT_SHOW_READ_BY_TAB.later,
});

const activeAccountRef = (
  session: Readonly<AuthSnapshot>['activeSession'],
): AccountRef | undefined =>
  session === undefined
    ? undefined
    : { connectionId: session.connectionId, userId: session.identity.userId };

interface RedirectRun {
  readonly attemptId: string;
  cancelled: boolean;
}

interface LocalNetworkRecovery {
  readonly action: MessageAction;
  readonly copyKey: 'auth.localNetwork.requestCopy' | 'auth.localNetwork.settingsCopy';
}

interface StartConnectionAuthOptions {
  readonly localNetworkChecked?: boolean;
}

class AuthFlow {
  readonly #auth: AuthPlatform;
  readonly #local: LocalStatePlatform;
  readonly #localNetwork: LocalNetworkPlatform;
  #redirectRun: RedirectRun | undefined;

  ready = $state(false);
  snapshot = $state<AuthSnapshot>({ accounts: [] });
  connectContext = $state<ConnectContext>({ fromAccounts: false });
  connectFormKey = $state(0);
  connecting = $state(false);
  authContext = $state<FlowContext>();
  credentials = $state<CredentialsState>();
  redirect = $state<RedirectState>();
  message = $state<MessageState>();
  savedAccountsBusyKey = $state<string>();
  savedAccountsError = $state<string>();
  signingOut = $state(false);
  removeBusy = $state(false);
  showReadByTab = $state<Record<TabDestination, boolean>>({
    ...DEFAULT_SHOW_READ_BY_TAB,
  });
  expiredSession = $state<SavedAccount>();
  reauthStep = $state<ReauthStep>();
  reauthCompletedToken = $state(0);

  #reauthing = false;

  constructor(
    auth: Readonly<AuthPlatform>,
    local: Readonly<LocalStatePlatform>,
    localNetwork: Readonly<LocalNetworkPlatform>,
  ) {
    this.#auth = auth;
    this.#local = local;
    this.#localNetwork = localNetwork;
  }

  async initialize(): Promise<AuthEvent> {
    try {
      return await this.loadInitialState();
    } catch (error) {
      return await this.reportError(error, {
        retry: () => this.initialize(),
      });
    } finally {
      this.ready = true;
    }
  }

  private async loadInitialState(): Promise<AuthEvent> {
    const next = await this.refreshSnapshot();
    const redirectEvent = await this.redirectLandingEvent(next.accounts);

    if (redirectEvent !== undefined) {
      return redirectEvent;
    }

    if (next.activeSession !== undefined) {
      await this.loadPreferencesForActiveAccount();
      return { kind: 'signed-in' };
    }

    return next.accounts.length > 0
      ? { kind: 'accounts', navigation: 'reset' }
      : { kind: 'connect', navigation: 'reset' };
  }

  private async redirectLandingEvent(
    accounts: Readonly<AuthSnapshot>['accounts'],
  ): Promise<AuthEvent | undefined> {
    const pending = await this.#auth.getPendingRedirect?.();

    if (pending !== undefined) {
      return this.resumePendingRedirect(pending, accounts);
    }

    const failure = await this.#auth.takeRedirectFailure?.();

    if (failure !== undefined && !this.hasSignedInSession()) {
      return this.reportExternalRedirectFailure(failure);
    }

    return undefined;
  }

  private hasSignedInSession(): boolean {
    return (
      this.snapshot.activeSession !== undefined &&
      this.expiredSession === undefined &&
      !this.#reauthing
    );
  }

  private resumePendingRedirect(
    pending: Readonly<PendingRedirect>,
    accounts: Readonly<AuthSnapshot>['accounts'],
  ): AuthEvent {
    this.authContext = {
      connection: pending.connection,
      optionId: pending.optionId,
      serviceId: pending.connection.serviceId,
      ...(pending.connection.displayAddress === ''
        ? {}
        : { serverAddress: pending.connection.displayAddress }),
      resumedAfterRestart: true,
    };

    this.connectContext = {
      fromAccounts: accounts.length > 0,
      serverAddress: pending.connection.displayAddress,
      serviceId: pending.connection.serviceId,
    };

    this.redirect = {
      attemptId: pending.attemptId,
      ...(pending.callbackUrl === undefined ? {} : { callbackUrl: pending.callbackUrl }),
      handoffUrl: pending.handoffUrl,
      waitOnly: true,
    };

    return { kind: 'redirect' };
  }

  async submitConnect(draft: Readonly<ConnectionDraft>): Promise<AuthEvent> {
    const context: ConnectContext = {
      fromAccounts: this.connectContext.fromAccounts,
      serviceId: draft.serviceId,
      ...(draft.serverAddress === undefined ? {} : { serverAddress: draft.serverAddress }),
    };

    this.connectContext = context;
    this.connecting = true;

    try {
      return await this.startConnectionAuth(draft);
    } catch (error) {
      return await this.reportError(error, {
        changeServer: () =>
          Promise.resolve(
            this.openConnectEvent({
              ...context,
              navigation: 'back',
            }),
          ),
        retry: () => this.submitConnect(draft),
        serviceId: draft.serviceId,
      });
    } finally {
      this.connecting = false;
    }
  }

  async submitCredentials(values: Readonly<CredentialValues>): Promise<AuthEvent> {
    const context = this.authContext;
    const current = this.credentials;

    if (context === undefined || current === undefined) {
      return { kind: 'credentials' };
    }

    this.credentials = { ...current, busy: true, error: undefined };

    try {
      await this.ensureLocalNetworkPermission(context.serviceId);
      const step = await this.#auth.submitCredentials(current.attemptId, values);
      return await this.handleAuthStep(step, context);
    } catch (error) {
      return this.handleCredentialFailure(error, context, {
        current,
        submittedValues: values,
      });
    }
  }

  performRedirect(): Promise<AuthEvent> {
    const current = this.redirect;
    const context = this.authContext;

    if (current === undefined || context === undefined) {
      return Promise.resolve({ kind: 'none' });
    }

    if (this.#redirectRun !== undefined) {
      this.#redirectRun.cancelled = true;
    }

    const run: RedirectRun = { attemptId: current.attemptId, cancelled: false };

    this.#redirectRun = run;
    return this.completeRedirect(run, current, context);
  }

  async openRedirect(): Promise<AuthEvent | undefined> {
    const current = this.redirect;
    const context = this.authContext;

    if (current === undefined || context === undefined || current.handoffUrl.length === 0) {
      return undefined;
    }

    try {
      await this.#auth.openRedirect(current.attemptId, current.handoffUrl);
      return undefined;
    } catch (error) {
      return this.handleOpenRedirectFailure(current, context, error);
    }
  }

  private handleOpenRedirectFailure(
    current: Readonly<RedirectState>,
    context: Readonly<FlowContext>,
    error: unknown,
  ): Promise<AuthEvent> {
    const run = this.#redirectRun;

    if (run !== undefined && run.attemptId === current.attemptId) {
      return this.handleRedirectFailure({
        attemptId: current.attemptId,
        context,
        error,
        run,
      });
    }

    this.invalidateRedirect(current.attemptId);
    this.redirect = undefined;
    void this.#auth.cancelAuth(current.attemptId, 'cleanup').catch(() => false);
    return this.showFlowError(toAuthCallError(error).category, context);
  }

  async cancelRedirect(attemptId: string): Promise<AuthEvent | undefined> {
    if (this.redirect?.attemptId !== attemptId) {
      return undefined;
    }

    const context = this.authContext;
    const event = await this.leaveRedirect(attemptId);

    if (event !== undefined) {
      return event;
    }

    if (
      this.snapshot.accounts.length > 0 &&
      (context?.account !== undefined || context?.resumedAfterRestart === true)
    ) {
      this.openSavedAccounts();

      return {
        kind: 'accounts',
        navigation: 'reset',
      };
    }

    return this.openConnectEvent({
      fromAccounts: this.snapshot.accounts.length > 0,
      navigation: 'replace',
      serverAddress: context?.serverAddress ?? this.connectContext.serverAddress,
      serviceId: context?.serviceId ?? this.connectContext.serviceId,
    });
  }

  async leaveRedirect(attemptId: string): Promise<AuthEvent | undefined> {
    if (this.redirect?.attemptId !== attemptId) {
      return undefined;
    }

    const previousSession = this.snapshot.activeSession?.sessionRef;

    this.invalidateRedirect(attemptId);
    this.redirect = undefined;
    this.authContext = undefined;
    await this.#auth.cancelAuth(attemptId, 'user-cancel').catch(() => false);
    return this.refreshAfterRedirectLeave(previousSession);
  }

  private async refreshAfterRedirectLeave(
    previousSession: string | undefined,
  ): Promise<AuthEvent | undefined> {
    try {
      const { activeSession } = await this.refreshSnapshot();

      if (activeSession === undefined || activeSession.sessionRef === previousSession) {
        return undefined;
      }

      await this.loadPreferencesForActiveAccount();
      return { kind: 'signed-in' };
    } catch {
      return undefined;
    }
  }

  private invalidateRedirect(attemptId: string): void {
    const run = this.#redirectRun;

    if (run !== undefined && run.attemptId === attemptId) {
      run.cancelled = true;
      this.#redirectRun = undefined;
    }
  }

  private isRedirectRunActive(run: Readonly<RedirectRun>): boolean {
    return !run.cancelled && this.#redirectRun === run;
  }

  private clearRedirectRun(run: Readonly<RedirectRun>): void {
    if (this.#redirectRun === run) {
      this.#redirectRun = undefined;
    }
  }

  private obtainRedirectResult(state: Readonly<RedirectState>): Promise<RedirectResult> {
    if (state.callbackUrl !== undefined) {
      return Promise.resolve({ result: 'callback', url: state.callbackUrl });
    }

    if (state.waitOnly) {
      return this.#auth.waitForRedirect(state.attemptId);
    }

    return this.#auth.performRedirect(state.attemptId, state.handoffUrl);
  }

  private async completeRedirect(
    run: Readonly<RedirectRun>,
    state: Readonly<RedirectState>,
    context: Readonly<FlowContext>,
  ): Promise<AuthEvent> {
    try {
      const result = await this.obtainRedirectResult(state);

      if (!this.isRedirectRunActive(run)) {
        return { kind: 'none' };
      }

      const step = await this.#auth.submitRedirectResult(state.attemptId, result);

      if (!this.isRedirectRunActive(run)) {
        return { kind: 'none' };
      }

      return await this.finishRedirect(run, step, context);
    } catch (error) {
      return this.handleRedirectFailure({
        attemptId: state.attemptId,
        context,
        error,
        run,
      });
    }
  }

  private async finishRedirect(
    run: Readonly<RedirectRun>,
    step: Readonly<AuthStep>,
    context: Readonly<FlowContext>,
  ): Promise<AuthEvent> {
    this.redirect = undefined;
    const event = await this.handleAuthStep(step, context);

    if (!this.isRedirectRunActive(run)) {
      return { kind: 'none' };
    }

    this.clearRedirectRun(run);
    return event;
  }

  private handleRedirectFailure(
    failure: Readonly<{
      attemptId: string;
      context: Readonly<FlowContext>;
      error: unknown;
      run: Readonly<RedirectRun>;
    }>,
  ): Promise<AuthEvent> {
    if (!this.isRedirectRunActive(failure.run)) {
      return Promise.resolve({ kind: 'none' });
    }

    this.redirect = undefined;
    this.clearRedirectRun(failure.run);
    void this.#auth.cancelAuth(failure.attemptId, 'cleanup').catch(() => false);
    return this.showFlowError(toAuthCallError(failure.error).category, failure.context);
  }

  async handleRedirectFailureEvent(): Promise<AuthEvent | undefined> {
    try {
      return await this.handleTakenRedirectFailure(await this.#auth.takeRedirectFailure?.());
    } catch (error) {
      return this.reportError(error, {
        retry: () => this.initialize(),
      });
    }
  }

  private handleTakenRedirectFailure(
    failure: Readonly<RedirectFailure> | undefined,
  ): Promise<AuthEvent> | undefined {
    if (failure === undefined || this.hasSignedInSession()) {
      return undefined;
    }

    const current = this.redirect;

    if (current !== undefined) {
      this.invalidateRedirect(current.attemptId);
      this.redirect = undefined;
      void this.#auth.cancelAuth(current.attemptId, 'cleanup').catch(() => false);
    }

    return this.reportExternalRedirectFailure(failure);
  }

  private reportExternalRedirectFailure(failure: Readonly<RedirectFailure>): Promise<AuthEvent> {
    const context = this.externalRedirectFailureContext(failure);

    if (context !== undefined) {
      this.authContext = context;
      return this.showFlowError('cancelled', context);
    }

    return this.showAuthError('cancelled', {
      retry: () =>
        Promise.resolve(
          this.openConnectEvent({
            fromAccounts: this.snapshot.accounts.length > 0,
            navigation: 'replace',
            serverAddress: this.connectContext.serverAddress,
            serviceId: this.connectContext.serviceId,
          }),
        ),
    });
  }

  private externalRedirectFailureContext(
    failure: Readonly<RedirectFailure>,
  ): FlowContext | undefined {
    const { connection, optionId } = failure;

    if (connection !== undefined && optionId !== undefined) {
      return {
        connection,
        optionId,
        serviceId: connection.serviceId,
        ...(connection.displayAddress === '' ? {} : { serverAddress: connection.displayAddress }),
        resumedAfterRestart: true,
      };
    }

    return this.authContext;
  }

  changeServer(): AuthEvent {
    const context = this.authContext;
    const serverAddress = context?.serverAddress ?? this.connectContext.serverAddress;
    const serviceId = context?.serviceId ?? this.connectContext.serviceId;

    return this.openConnectEvent({
      fromAccounts: this.snapshot.accounts.length > 0,
      navigation: this.connectNavigation(context),
      ...(serverAddress === undefined ? {} : { serverAddress }),
      ...(serviceId === undefined ? {} : { serviceId }),
    });
  }

  async selectAccount(account: Readonly<SavedAccount>): Promise<AuthEvent> {
    this.savedAccountsError = undefined;
    this.savedAccountsBusyKey = accountKey(account.account);

    try {
      await this.ensureLocalNetworkPermission(account.serviceId);
      return await this.resolveSelectedAccount(account);
    } catch (error) {
      return await this.handleSelectFailure(error, account);
    } finally {
      this.savedAccountsBusyKey = undefined;
    }
  }

  async signOut(): Promise<AuthEvent> {
    const session = this.snapshot.activeSession;

    if (session === undefined) {
      return { kind: 'none' };
    }

    this.signingOut = true;

    try {
      return await this.completeSignOut(session);
    } catch (error) {
      return await this.reportError(error, {
        retry: () => this.signOut(),
      });
    } finally {
      this.signingOut = false;
    }
  }

  private async completeSignOut(session: Readonly<Session>): Promise<AuthEvent> {
    this.#endReauthAttempt();
    await this.#auth.signOut(session);
    await this.refreshSnapshot();
    this.credentials = undefined;
    this.authContext = undefined;
    this.message = undefined;
    return this.accountChangeEvent();
  }

  async removeAccount(account: Readonly<SavedAccount>): Promise<AuthEvent | undefined> {
    this.savedAccountsError = undefined;
    this.removeBusy = true;

    try {
      return await this.completeRemove(account);
    } catch (error) {
      this.savedAccountsError = errorCopy(toAuthCallError(error).category).copy;
      return undefined;
    } finally {
      this.removeBusy = false;
    }
  }

  private async completeRemove(account: Readonly<SavedAccount>): Promise<AuthEvent> {
    await this.#auth.forgetAccount(account.account);
    await this.refreshSnapshot();

    if (this.snapshot.activeSession !== undefined) {
      return { kind: 'shell' };
    }

    return this.accountChangeEvent();
  }

  handleSessionExpired(): void {
    const current = activeAccountRef(this.snapshot.activeSession);

    if (current === undefined || this.expiredSession !== undefined) {
      return;
    }

    const account = this.snapshot.accounts.find((entry) => sameAccount(entry.account, current));

    if (account !== undefined) {
      this.expiredSession = account;
    }
  }

  dismissSessionExpired(): void {
    if (!this.#reauthing) {
      this.expiredSession = undefined;
    }
  }

  reauthenticateExpired(): Promise<AuthEvent> {
    const account = this.expiredSession;

    if (account === undefined || this.#reauthing) {
      return Promise.resolve({ kind: 'none' });
    }

    this.#reauthing = true;
    this.reauthStep = undefined;
    return this.selectAccount(account);
  }

  async cancelReauth(): Promise<void> {
    if (!this.#reauthing) {
      return;
    }

    const redirectAttempt = this.redirect?.attemptId;
    const credentialAttempt = this.credentials?.attemptId;

    if (redirectAttempt !== undefined) {
      this.invalidateRedirect(redirectAttempt);
    }

    const attemptId = redirectAttempt ?? credentialAttempt;

    if (attemptId !== undefined) {
      await this.#auth
        .cancelAuth(attemptId, redirectAttempt === undefined ? 'cleanup' : 'user-cancel')
        .catch(() => false);
    }

    this.#endReauthAttempt();
  }

  setShowRead(page: TabDestination, value: boolean): void {
    const previous = this.showReadByTab[page];

    this.showReadByTab[page] = value;

    void this.#local.setPreference(showReadPreferenceKey(page), value).catch(() => {
      if (this.showReadByTab[page] === value) {
        this.showReadByTab[page] = previous;
      }
    });
  }

  openConnect(context: Readonly<ConnectContext>): void {
    if (this.redirect !== undefined) {
      void this.leaveRedirect(this.redirect.attemptId);
    }

    this.clearCredentialAttempt();
    this.credentials = undefined;
    this.message = undefined;
    this.savedAccountsError = undefined;
    this.savedAccountsBusyKey = undefined;

    this.connectContext = {
      fromAccounts: context.fromAccounts,
      ...(context.serverAddress === undefined ? {} : { serverAddress: context.serverAddress }),
      ...(context.serviceId === undefined ? {} : { serviceId: context.serviceId }),
    };

    this.connectFormKey += 1;
  }

  openSavedAccounts(): void {
    this.savedAccountsError = undefined;
    this.savedAccountsBusyKey = undefined;
  }

  private openConnectEvent(
    options: Readonly<{
      fromAccounts: boolean;
      navigation: 'back' | 'replace' | 'reset';
      serverAddress?: string | undefined;
      serviceId?: string | undefined;
    }>,
  ): AuthEvent {
    const context: ConnectContext = {
      fromAccounts: options.fromAccounts,
      ...(options.serverAddress === undefined ? {} : { serverAddress: options.serverAddress }),
      ...(options.serviceId === undefined ? {} : { serviceId: options.serviceId }),
    };

    this.openConnect(context);

    if (this.#reauthing) {
      this.reauthStep = 'connect';
    }

    return { kind: 'connect', navigation: options.navigation };
  }

  private clearCredentialAttempt(): void {
    const attemptId = this.credentials?.attemptId;

    this.authContext = undefined;

    if (attemptId !== undefined) {
      void this.#auth.cancelAuth(attemptId, 'cleanup').catch(() => false);
    }
  }

  private accountChangeEvent(): AuthEvent {
    return this.snapshot.accounts.length > 0
      ? { destination: 'accounts', kind: 'signed-out' }
      : { destination: 'connect', kind: 'signed-out' };
  }

  private async refreshSnapshot(): Promise<AuthSnapshot> {
    const next = await this.#auth.getSnapshot();
    this.snapshot = next;
    return next;
  }

  private reportError(error: unknown, actions: ErrorActions): Promise<AuthEvent> {
    return this.showAuthError(toAuthCallError(error).category, actions);
  }

  private async showAuthError(
    category: AuthErrorCategory,
    actions: ErrorActions = {},
  ): Promise<AuthEvent> {
    const copy = errorCopy(category);
    const recovery = await this.localNetworkRecovery(category, actions);
    const messageActions = this.messageActions(recovery, actions);

    if (this.#reauthing) {
      messageActions.push({
        label: get(i18n).t('common.back'),
        run: async () => {
          await this.cancelReauth();
          return { kind: 'none' };
        },
        variant: 'ghost',
      });

      this.reauthStep = 'message';
    }

    this.message = {
      actions: messageActions,
      copy: recovery === undefined ? copy.copy : get(i18n).t(recovery.copyKey),
      title: recovery === undefined ? copy.title : get(i18n).t('auth.errors.unreachable.title'),
    };

    return { kind: 'message' };
  }

  private messageActions(
    recovery: Readonly<LocalNetworkRecovery> | undefined,
    actions: Readonly<ErrorActions>,
  ): MessageAction[] {
    const messageActions: MessageAction[] = recovery === undefined ? [] : [recovery.action];

    if (actions.retry !== undefined) {
      messageActions.push({
        label: get(i18n).t('auth.actions.tryAgain'),
        run: actions.retry,
        variant: recovery === undefined ? 'primary' : 'ghost',
      });
    }

    if (actions.changeServer !== undefined) {
      messageActions.push({
        label: get(i18n).t('auth.actions.changeServer'),
        run: actions.changeServer,
        variant: 'ghost',
      });
    }

    return messageActions;
  }

  private async localNetworkRecovery(
    category: AuthErrorCategory,
    actions: Readonly<ErrorActions>,
  ): Promise<LocalNetworkRecovery | undefined> {
    if (
      actions.serviceId === undefined ||
      !isServerService(actions.serviceId) ||
      (category !== 'unreachable' && category !== 'networkFailure')
    ) {
      return undefined;
    }

    const status = await this.readLocalNetworkStatus();

    if (status === 'requestable') {
      return {
        action: {
          label: get(i18n).t('auth.actions.allowLocalNetwork'),
          run: () => this.grantLocalNetworkPermission(category, actions),
          variant: 'primary',
        },
        copyKey: 'auth.localNetwork.requestCopy',
      };
    }

    if (status === 'blocked') {
      return {
        action: {
          label: get(i18n).t('auth.actions.openSettings'),
          run: () => this.openLocalNetworkSettings(),
          variant: 'primary',
        },
        copyKey: 'auth.localNetwork.settingsCopy',
      };
    }

    return undefined;
  }

  private async grantLocalNetworkPermission(
    category: AuthErrorCategory,
    actions: Readonly<ErrorActions>,
  ): Promise<AuthEvent> {
    const status = await this.requestLocalNetworkPermission();

    if (status === 'granted' && actions.retry !== undefined) {
      return actions.retry();
    }

    return this.showAuthError(category, actions);
  }

  private async openLocalNetworkSettings(): Promise<AuthEvent> {
    try {
      await this.#localNetwork.openSettings();
    } catch {
      // The message screen stays usable even if settings cannot be opened.
    }

    return { kind: 'message' };
  }

  private connectNavigation(
    context: Readonly<FlowContext> | undefined,
  ): Extract<AuthEvent, { kind: 'connect' }>['navigation'] {
    return context !== undefined &&
      (context.account !== undefined || context.resumedAfterRestart === true)
      ? 'replace'
      : 'back';
  }

  private async readLocalNetworkStatus(): Promise<LocalNetworkPermissionStatus> {
    try {
      return await this.#localNetwork.getStatus();
    } catch {
      return 'notRequired';
    }
  }

  private async requestLocalNetworkPermission(): Promise<LocalNetworkPermissionStatus> {
    try {
      return await this.#localNetwork.requestPermission();
    } catch {
      return 'notRequired';
    }
  }

  private async ensureLocalNetworkPermission(serviceId: string): Promise<void> {
    if (!isServerService(serviceId)) {
      return;
    }

    await this.requestLocalNetworkPermission();
  }

  private showFlowError(
    category: AuthErrorCategory,
    context: Readonly<FlowContext>,
  ): Promise<AuthEvent> {
    return this.showAuthError(category, {
      changeServer: () =>
        Promise.resolve(
          this.openConnectEvent({
            fromAccounts: this.snapshot.accounts.length > 0,
            navigation: this.connectNavigation(context),
            ...(context.serverAddress === undefined
              ? {}
              : { serverAddress: context.serverAddress }),
            serviceId: context.serviceId,
          }),
        ),
      retry: () => this.retryFlow(context),
      serviceId: context.serviceId,
    });
  }

  private async retryFlow(context: Readonly<FlowContext>): Promise<AuthEvent> {
    try {
      return await this.startConnectionAuth(this.requestFromContext(context), context);
    } catch (error) {
      return this.reportError(error, {
        changeServer: () =>
          Promise.resolve(
            this.openConnectEvent({
              fromAccounts: this.snapshot.accounts.length > 0,
              navigation: this.connectNavigation(context),
              ...(context.serverAddress === undefined
                ? {}
                : { serverAddress: context.serverAddress }),
              serviceId: context.serviceId,
            }),
          ),
        retry: () => this.retryFlow(context),
        serviceId: context.serviceId,
      });
    }
  }

  private handleCredentialFailure(
    error: unknown,
    context: Readonly<FlowContext>,
    submission: Readonly<{
      current: CredentialsState;
      submittedValues: CredentialValues;
    }>,
  ): Promise<AuthEvent> {
    const { category } = toAuthCallError(error);

    if (category !== 'invalidCredentials') {
      return this.showFlowError(category, context);
    }

    return this.restartCredentials(context, submission.current.help, submission.submittedValues);
  }

  private async restartCredentials(
    context: Readonly<FlowContext>,
    help: string | undefined,
    submittedValues: CredentialValues,
  ): Promise<AuthEvent> {
    try {
      const step = await this.#auth.beginAuth(context.connection.id, context.optionId);

      if (step.step === 'credentialsRequired') {
        const fields = this.withServiceHelp(step.fields, context.serviceId);

        this.credentials = {
          attemptId: step.attemptId,
          busy: false,
          error: get(i18n).t(
            context.serviceId === 'local'
              ? 'auth.errors.invalidLocalUsername'
              : 'auth.errors.invalidCredentials',
          ),
          fields,
          help,
          initialValues: this.preservedCredentialValues(fields, submittedValues),
        };

        return { kind: 'credentials' };
      }

      return await this.handleAuthStep(step, context);
    } catch (retryError) {
      return this.showFlowError(toAuthCallError(retryError).category, context);
    }
  }

  private preservedCredentialValues(
    fields: readonly CredentialField[],
    submitted: CredentialValues,
  ): CredentialValues {
    const values: Record<string, string> = {};

    for (const field of fields) {
      const value = submitted[field.id];

      if (value !== undefined) {
        values[field.id] = value;
      }
    }

    return values;
  }

  private async resolveSelectedAccount(account: Readonly<SavedAccount>): Promise<AuthEvent> {
    const previousSnapshot = this.snapshot;
    const selection = await this.#auth.selectAccount(account.account);
    const nextSnapshot = await this.#auth.getSnapshot();

    if (selection.result === 'active') {
      this.snapshot = nextSnapshot;
      await this.loadPreferencesForActiveAccount();

      if (this.#reauthing) {
        this.#completeReauthSuccess();
      }

      return { kind: 'signed-in', validation: selection.validation };
    }

    this.snapshot =
      this.#reauthing &&
      nextSnapshot.activeSession === undefined &&
      previousSnapshot.activeSession !== undefined
        ? { ...nextSnapshot, activeSession: previousSnapshot.activeSession }
        : nextSnapshot;

    return this.startConnectionAuth(
      {
        account,
        initialUsername: account.identity.username ?? account.account.userId,
        serviceId: account.serviceId,
        ...(account.displayAddress.length === 0 ? {} : { serverAddress: account.displayAddress }),
      },
      undefined,
      { localNetworkChecked: true },
    );
  }

  private handleSelectFailure(error: unknown, account: Readonly<SavedAccount>): Promise<AuthEvent> {
    this.savedAccountsBusyKey = undefined;

    return this.reportError(error, {
      changeServer: () =>
        Promise.resolve(
          this.openConnectEvent({
            fromAccounts: this.snapshot.accounts.length > 0,
            navigation: 'replace',
            ...(account.displayAddress.length === 0
              ? {}
              : { serverAddress: account.displayAddress }),
            serviceId: account.serviceId,
          }),
        ),
      retry: () => this.selectAccount(account),
      serviceId: account.serviceId,
    });
  }

  private async startConnectionAuth(
    request: Readonly<StartAuthRequest>,
    previous?: Readonly<FlowContext>,
    options: Readonly<StartConnectionAuthOptions> = {},
  ): Promise<AuthEvent> {
    if (options.localNetworkChecked !== true) {
      await this.ensureLocalNetworkPermission(request.serviceId);
    }

    const connection = await this.#auth.describeConnection({
      serviceId: request.serviceId,
      ...(request.serverAddress === undefined ? {} : { serverAddress: request.serverAddress }),
    });

    const option = connection.authOptions.length === 1 ? connection.authOptions[0] : undefined;

    if (option === undefined) {
      throw new AuthCallError('unsupported');
    }

    const baseContext = this.flowContext(connection, option.id, request);

    const context =
      previous?.resumedAfterRestart === true
        ? { ...baseContext, resumedAfterRestart: true }
        : baseContext;

    this.authContext = context;
    return this.handleAuthStep(await this.#auth.beginAuth(connection.id, option.id), context);
  }

  private flowContext(
    connection: Readonly<FlowContext['connection']>,
    optionId: string,
    request: Readonly<StartAuthRequest>,
  ): FlowContext {
    return {
      connection,
      optionId,
      serviceId: request.serviceId,
      ...(request.serverAddress === undefined ? {} : { serverAddress: request.serverAddress }),
      ...(request.account === undefined ? {} : { account: request.account }),
      ...(request.initialUsername === undefined
        ? {}
        : { initialUsername: request.initialUsername }),
    };
  }

  private requestFromContext(context: Readonly<FlowContext>): StartAuthRequest {
    return {
      ...(context.account === undefined ? {} : { account: context.account }),
      ...(context.initialUsername === undefined
        ? {}
        : { initialUsername: context.initialUsername }),
      ...(context.serverAddress === undefined ? {} : { serverAddress: context.serverAddress }),
      serviceId: context.serviceId,
    };
  }

  private handleAuthStep(
    step: Readonly<AuthStep>,
    context: Readonly<FlowContext>,
  ): Promise<AuthEvent> {
    switch (step.step) {
      case 'credentialsRequired':
      case 'challengeRequired': {
        this.showCredentialsStep(step, context);

        if (this.#reauthing) {
          this.reauthStep = 'credentials';
        }

        return Promise.resolve({ kind: 'credentials' });
      }
      case 'redirectRequired': {
        this.redirect = {
          attemptId: step.attemptId,
          handoffUrl: step.handoffUrl,
          waitOnly: false,
        };

        if (this.#reauthing) {
          this.reauthStep = 'redirect';
        }

        return Promise.resolve({ kind: 'redirect' });
      }
      case 'completed': {
        return this.completeSignIn();
      }
      case 'cancelled': {
        if (this.#reauthing) {
          this.#endReauthAttempt();
          return Promise.resolve({ kind: 'none' });
        }

        return Promise.resolve(this.openAfterCancelledStep(context));
      }
      default: {
        return assertNever(step);
      }
    }
  }

  private showCredentialsStep(
    step: Readonly<Extract<AuthStep, { step: 'credentialsRequired' | 'challengeRequired' }>>,
    context: Readonly<FlowContext>,
  ): void {
    const fields = this.withServiceHelp(step.fields, context.serviceId);
    const option = context.connection.authOptions.find((entry) => entry.id === context.optionId);

    this.credentials = {
      attemptId: step.attemptId,
      busy: false,
      error: undefined,
      fields,
      help: step.step === 'challengeRequired' ? step.help : option?.help,
      initialValues: this.initialCredentialValues(fields),
    };
  }

  private withServiceHelp(
    fields: readonly CredentialField[],
    serviceId: string,
  ): readonly CredentialField[] {
    return fields.map((field) => {
      const helpKey = credentialHelpKey(serviceId, field.id);

      return helpKey === undefined ? field : { ...field, help: get(i18n).t(helpKey) };
    });
  }

  private initialCredentialValues(fields: readonly CredentialField[]): CredentialValues {
    const username = this.authContext?.initialUsername;

    if (username === undefined) {
      return {};
    }

    const values: Record<string, string> = {};

    for (const field of fields) {
      if (!field.secret && field.id === USERNAME_FIELD_ID) {
        values[field.id] = username;
      }
    }

    return values;
  }

  private async completeSignIn(): Promise<AuthEvent> {
    this.snapshot = await this.refreshSnapshot();
    this.credentials = undefined;
    this.redirect = undefined;
    this.authContext = undefined;
    this.message = undefined;
    await this.loadPreferencesForActiveAccount();

    if (this.#reauthing || this.expiredSession !== undefined) {
      this.#completeReauthSuccess();
    }

    return { kind: 'signed-in' };
  }

  #endReauthAttempt(): void {
    this.#reauthing = false;
    this.reauthStep = undefined;
    this.credentials = undefined;
    this.redirect = undefined;
    this.authContext = undefined;
    this.message = undefined;
  }

  #completeReauthSuccess(): void {
    this.#endReauthAttempt();
    this.expiredSession = undefined;
    this.reauthCompletedToken += 1;
  }

  private async loadPreferencesForActiveAccount(): Promise<void> {
    const account = activeAccountRef(this.snapshot.activeSession);

    this.showReadByTab = { ...DEFAULT_SHOW_READ_BY_TAB };

    if (account === undefined) {
      return;
    }

    const result = await this.#local.getPreferences().then(
      (value) => ({ loaded: true as const, value }),
      () => ({ loaded: false as const }),
    );

    if (!result.loaded) {
      return;
    }

    this.applyPreferencesForAccount(account, result.value);
  }

  private applyPreferencesForAccount(
    account: Readonly<AccountRef>,
    preferences: Readonly<ReaderPreferences>,
  ): void {
    const current = activeAccountRef(this.snapshot.activeSession);

    if (current === undefined || !sameAccount(current, account)) {
      return;
    }

    this.showReadByTab = showReadByTabFromPreferences(preferences);
  }

  private openAfterCancelledStep(context: Readonly<FlowContext>): AuthEvent {
    const attemptId = this.credentials?.attemptId;

    this.credentials = undefined;
    this.redirect = undefined;
    this.authContext = undefined;

    if (attemptId !== undefined) {
      void this.#auth.cancelAuth(attemptId, 'cleanup').catch(() => false);
    }

    if (this.snapshot.accounts.length > 0) {
      this.openSavedAccounts();

      return {
        kind: 'accounts',
        navigation: context.account === undefined ? 'reset' : 'back',
      };
    }

    return this.openConnectEvent({
      fromAccounts: false,
      navigation: 'back',
      ...(context.serverAddress === undefined ? {} : { serverAddress: context.serverAddress }),
      serviceId: context.serviceId,
    });
  }
}

export { AuthFlow };
