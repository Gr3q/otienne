// oxlint-disable eslint/max-lines -- AuthFlow keeps one auth state machine together; its transitions share one set of state.

import { get } from 'svelte/store';
import { i18n } from '../i18n';
import type { AppNavigationView, AppOverlay } from '../navigation/state';
import type { AuthPlatform } from '../platform/auth-platform';
import type { LocalStatePlatform, ReaderPreferences } from '../platform/local-state-platform';
import type {
  ConnectContext,
  CredentialsState,
  ErrorActions,
  FlowContext,
  FlowPhase,
  MessageAction,
  MessageState,
  StartAuthRequest,
  TabDestination,
} from './auth-flow-types';
import { accountKey, sameAccount } from './display';
import { errorCopy } from './error-copy';
import { AuthCallError, toAuthCallError } from './errors';
import { credentialHelpKey, defaultService } from './services';
import type {
  AccountRef,
  AuthErrorCategory,
  AuthSnapshot,
  AuthStep,
  CredentialField,
  CredentialValues,
  SavedAccount,
  Session,
} from './types';

const USERNAME_FIELD_ID = 'username';

const DEFAULT_SHOW_READ_BY_TAB: Readonly<Record<TabDestination, boolean>> = {
  favourites: true,
  feed: false,
  later: true,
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

class AuthFlow {
  readonly #auth: AuthPlatform;
  readonly #local: LocalStatePlatform;

  phase = $state<FlowPhase>('loading');
  snapshot = $state<AuthSnapshot>({ accounts: [] });
  connectContext = $state<ConnectContext>({ fromAccounts: false, serverAddress: '' });
  connectFormKey = $state(0);
  connecting = $state(false);
  authContext = $state<FlowContext>();
  credentials = $state<CredentialsState>();
  message = $state<MessageState>();
  savedAccountsBusyKey = $state<string>();
  savedAccountsError = $state<string>();
  accountMenuOpen = $state(false);
  signOutConfirmOpen = $state(false);
  signingOut = $state(false);
  accountToRemove = $state<SavedAccount>();
  removeBusy = $state(false);
  activeTab = $state<TabDestination>('feed');
  showReadByTab = $state<Record<TabDestination, boolean>>({
    ...DEFAULT_SHOW_READ_BY_TAB,
  });

  constructor(auth: Readonly<AuthPlatform>, local: Readonly<LocalStatePlatform>) {
    this.#auth = auth;
    this.#local = local;
  }

  async initialize(): Promise<void> {
    try {
      this.routeInitial(await this.refreshSnapshot());

      if (this.phase === 'shell') {
        await this.loadPreferencesForActiveAccount();
      }
    } catch (error) {
      this.reportError(error, {
        retry: () => {
          void this.initialize();
        },
      });
    }
  }

  async submitConnect(serverAddress: string): Promise<void> {
    this.connectContext = {
      fromAccounts: this.connectContext.fromAccounts,
      serverAddress,
    };

    const { fromAccounts } = this.connectContext;
    this.connecting = true;

    try {
      await this.startConnectionAuth({ serverAddress, serviceId: defaultService.id });
    } catch (error) {
      this.reportError(error, {
        changeServer: () => {
          this.openConnect(serverAddress, fromAccounts);
        },
        retry: () => {
          void this.submitConnect(serverAddress);
        },
      });
    } finally {
      this.connecting = false;
    }
  }

  async submitCredentials(values: Readonly<CredentialValues>): Promise<void> {
    const context = this.authContext;
    const current = this.credentials;

    if (context === undefined || current === undefined) {
      return;
    }

    this.credentials = { ...current, busy: true, error: undefined };

    try {
      const step = await this.#auth.submitCredentials(current.attemptId, values);
      await this.handleAuthStep(step, context);
    } catch (error) {
      await this.handleCredentialFailure(error, context, {
        current,
        submittedValues: values,
      });
    }
  }

  changeServer(): void {
    const context = this.authContext;
    const attemptId = this.credentials?.attemptId;

    if (attemptId !== undefined) {
      void this.#auth.cancelAuth(attemptId).catch(() => false);
    }

    this.openConnect(
      context?.serverAddress ?? this.connectContext.serverAddress,
      this.snapshot.accounts.length > 0,
    );
  }

  async selectAccount(account: Readonly<SavedAccount>): Promise<void> {
    this.savedAccountsError = undefined;
    this.savedAccountsBusyKey = accountKey(account.account);

    try {
      await this.resolveSelectedAccount(account);
    } catch (error) {
      this.handleSelectFailure(error, account);
    } finally {
      this.savedAccountsBusyKey = undefined;
    }
  }

  requestSignOut(): void {
    this.signOutConfirmOpen = true;
  }

  cancelSignOut(): void {
    if (!this.signingOut) {
      this.signOutConfirmOpen = false;
    }
  }

  async signOut(): Promise<void> {
    const session = this.snapshot.activeSession;

    if (session === undefined) {
      return;
    }

    this.signingOut = true;

    try {
      await this.completeSignOut(session);
    } catch (error) {
      this.accountMenuOpen = false;
      this.signOutConfirmOpen = false;

      this.reportError(error, {
        retry: () => {
          void this.signOut();
        },
      });
    } finally {
      this.signingOut = false;
    }
  }

  switchAccount(): void {
    this.accountMenuOpen = false;
    this.openSavedAccounts();
  }

  backToShell(): void {
    if (this.snapshot.activeSession !== undefined) {
      this.phase = 'shell';
    }
  }

  requestRemove(account: Readonly<SavedAccount>): void {
    this.savedAccountsError = undefined;
    this.accountToRemove = account;
  }

  cancelRemove(): void {
    if (!this.removeBusy) {
      this.accountToRemove = undefined;
    }
  }

  async confirmRemove(): Promise<void> {
    const target = this.accountToRemove;

    if (target === undefined) {
      return;
    }

    this.removeBusy = true;

    try {
      await this.completeRemove(target);
    } catch (error) {
      this.accountToRemove = undefined;
      this.savedAccountsError = errorCopy(toAuthCallError(error).category).copy;
    } finally {
      this.removeBusy = false;
    }
  }

  navigate(destination: TabDestination): void {
    this.activeTab = destination;
  }

  setShowRead(value: boolean): void {
    const page = this.activeTab;
    const previous = this.showReadByTab[page];

    this.showReadByTab[page] = value;

    void this.#local.setPreference(showReadPreferenceKey(page), value).catch(() => {
      if (this.showReadByTab[page] === value) {
        this.showReadByTab[page] = previous;
      }
    });
  }

  openConnect(serverAddress: string, fromAccounts: boolean): void {
    this.connectContext = { fromAccounts, serverAddress };
    this.connectFormKey += 1;
    this.savedAccountsError = undefined;
    this.phase = 'connect';
  }

  openSavedAccounts(): void {
    this.savedAccountsError = undefined;
    this.savedAccountsBusyKey = undefined;
    this.phase = 'saved-accounts';
  }

  restoreNavigation(view: Readonly<AppNavigationView>): boolean {
    if (view.screen === 'shell') {
      return this.restoreShellNavigation(view);
    }

    if (view.screen === 'saved-accounts') {
      return this.restoreSavedAccountsNavigation(view);
    }

    if (view.screen === 'connect') {
      return this.restoreConnectNavigation(view);
    }

    if (view.screen === 'credentials') {
      return this.restoreCredentialsNavigation(view);
    }

    return this.restoreMessageNavigation(view);
  }

  private restoreShellNavigation(view: Readonly<AppNavigationView>): boolean {
    if (this.snapshot.activeSession === undefined) {
      return false;
    }

    this.leaveCredentials();
    this.clearTransientScreenState();
    this.phase = 'shell';
    this.activeTab = view.tab;
    this.setAccountOverlays(view.overlays);
    return true;
  }

  private restoreSavedAccountsNavigation(view: Readonly<AppNavigationView>): boolean {
    this.leaveCredentials();
    this.message = undefined;
    this.savedAccountsError = undefined;
    this.savedAccountsBusyKey = undefined;
    this.setAccountOverlays([]);

    if (!view.overlays.includes('remove-account')) {
      this.accountToRemove = undefined;
    }

    this.phase = 'saved-accounts';
    this.activeTab = view.tab;
    return true;
  }

  private restoreConnectNavigation(view: Readonly<AppNavigationView>): boolean {
    this.leaveCredentials();
    this.clearTransientScreenState();
    this.phase = 'connect';
    this.activeTab = view.tab;

    this.connectContext = {
      fromAccounts: view.connect.fromAccounts,
      serverAddress: view.connect.serverAddress,
    };

    this.connectFormKey += 1;
    this.setAccountOverlays([]);
    return true;
  }

  private restoreCredentialsNavigation(view: Readonly<AppNavigationView>): boolean {
    if (this.credentials === undefined) {
      return false;
    }

    this.clearTransientScreenState();
    this.phase = 'credentials';
    this.activeTab = view.tab;
    this.setAccountOverlays([]);
    return true;
  }

  private restoreMessageNavigation(view: Readonly<AppNavigationView>): boolean {
    if (this.message === undefined) {
      return false;
    }

    this.leaveCredentials();
    this.clearTransientScreenState();
    this.phase = 'message';
    this.activeTab = view.tab;
    this.setAccountOverlays([]);
    return true;
  }

  private clearTransientScreenState(): void {
    this.accountToRemove = undefined;
    this.message = undefined;
    this.savedAccountsError = undefined;
    this.savedAccountsBusyKey = undefined;
  }

  private setAccountOverlays(overlays: readonly AppOverlay[]): void {
    this.accountMenuOpen = overlays.includes('account-menu');
    this.signOutConfirmOpen = overlays.includes('sign-out');
  }

  private leaveCredentials(): void {
    if (this.phase !== 'credentials') {
      return;
    }

    const attemptId = this.credentials?.attemptId;

    this.credentials = undefined;
    this.authContext = undefined;

    if (attemptId !== undefined) {
      void this.#auth.cancelAuth(attemptId).catch(() => false);
    }
  }

  private routeInitial(next: Readonly<AuthSnapshot>): void {
    if (next.activeSession !== undefined) {
      this.phase = 'shell';
      return;
    }

    if (next.accounts.length > 0) {
      this.openSavedAccounts();
      return;
    }

    this.openConnect('', false);
  }

  private async refreshSnapshot(): Promise<AuthSnapshot> {
    const next = await this.#auth.getSnapshot();
    this.snapshot = next;
    return next;
  }

  private reportError(error: unknown, actions: ErrorActions): void {
    this.showAuthError(toAuthCallError(error).category, actions);
  }

  private showAuthError(category: AuthErrorCategory, actions: ErrorActions = {}): void {
    const copy = errorCopy(category);
    const messageActions: MessageAction[] = [];

    if (actions.retry !== undefined) {
      messageActions.push({
        label: get(i18n).t('auth.actions.tryAgain'),
        onclick: actions.retry,
        variant: 'primary',
      });
    }

    if (actions.changeServer !== undefined) {
      messageActions.push({
        label: get(i18n).t('auth.actions.changeServer'),
        onclick: actions.changeServer,
        variant: 'ghost',
      });
    }

    this.message = { actions: messageActions, copy: copy.copy, title: copy.title };
    this.phase = 'message';
  }

  private showFlowError(category: AuthErrorCategory, context: Readonly<FlowContext>): void {
    this.showAuthError(category, {
      changeServer: () => {
        this.openConnect(context.serverAddress, this.snapshot.accounts.length > 0);
      },
      retry: () => {
        void this.retryFlow(context);
      },
    });
  }

  private async retryFlow(context: Readonly<FlowContext>): Promise<void> {
    try {
      await this.startConnectionAuth(this.requestFromContext(context));
    } catch (error) {
      this.reportError(error, {
        changeServer: () => {
          this.openConnect(context.serverAddress, this.snapshot.accounts.length > 0);
        },
        retry: () => {
          void this.retryFlow(context);
        },
      });
    }
  }

  private async handleCredentialFailure(
    error: unknown,
    context: Readonly<FlowContext>,
    submission: Readonly<{
      current: CredentialsState;
      submittedValues: CredentialValues;
    }>,
  ): Promise<void> {
    const { category } = toAuthCallError(error);

    if (category !== 'invalid_credentials') {
      this.showFlowError(category, context);
      return;
    }

    await this.restartCredentials(context, submission.current.help, submission.submittedValues);
  }

  private async restartCredentials(
    context: Readonly<FlowContext>,
    help: string | undefined,
    submittedValues: CredentialValues,
  ): Promise<void> {
    try {
      const step = await this.#auth.beginAuth(context.connection.id, context.optionId);

      if (step.step === 'credentials_required') {
        const fields = this.withServiceHelp(step.fields, context.serviceId);

        this.credentials = {
          attemptId: step.attemptId,
          busy: false,
          error: get(i18n).t('auth.errors.invalidCredentials'),
          fields,
          help,
          initialValues: this.preservedCredentialValues(fields, submittedValues),
        };

        return;
      }

      await this.handleAuthStep(step, context);
    } catch (retryError) {
      this.showFlowError(toAuthCallError(retryError).category, context);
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

  private async resolveSelectedAccount(account: Readonly<SavedAccount>): Promise<void> {
    const selection = await this.#auth.selectAccount(account.account);
    this.snapshot = await this.refreshSnapshot();

    if (selection.result === 'active') {
      await this.loadPreferencesForActiveAccount();
      this.activeTab = 'feed';
      this.phase = 'shell';
      return;
    }

    await this.startConnectionAuth({
      account,
      initialUsername: account.identity.username ?? account.account.userId,
      serverAddress: account.displayAddress,
      serviceId: account.serviceId,
    });
  }

  private handleSelectFailure(error: unknown, account: Readonly<SavedAccount>): void {
    this.savedAccountsBusyKey = undefined;

    this.reportError(error, {
      changeServer: () => {
        this.openConnect(account.displayAddress, this.snapshot.accounts.length > 0);
      },
      retry: () => {
        void this.selectAccount(account);
      },
    });
  }

  private async completeSignOut(session: Readonly<Session>): Promise<void> {
    await this.#auth.signOut(session);
    await this.refreshSnapshot();
    this.accountMenuOpen = false;
    this.signOutConfirmOpen = false;
    this.credentials = undefined;
    this.authContext = undefined;
    this.openAfterAccountChange();
  }

  private openAfterAccountChange(): void {
    if (this.snapshot.accounts.length > 0) {
      this.openSavedAccounts();
    } else {
      this.openConnect('', false);
    }
  }

  private async completeRemove(target: Readonly<SavedAccount>): Promise<void> {
    await this.#auth.forgetAccount(target.account);
    await this.refreshSnapshot();
    this.accountToRemove = undefined;
    this.openAfterRemoval();
  }

  private openAfterRemoval(): void {
    if (this.snapshot.activeSession === undefined) {
      this.openAfterAccountChange();
    } else {
      this.phase = 'shell';
    }
  }

  private async startConnectionAuth(request: Readonly<StartAuthRequest>): Promise<void> {
    const connection = await this.#auth.describeConnection({
      serverAddress: request.serverAddress,
      serviceId: request.serviceId,
    });

    if (connection.authOptions.length !== 1) {
      throw new AuthCallError('unsupported');
    }

    const [option] = connection.authOptions;

    if (option === undefined) {
      throw new AuthCallError('unsupported');
    }

    const context = this.flowContext(connection, option.id, request);
    this.authContext = context;
    await this.handleAuthStep(await this.#auth.beginAuth(connection.id, option.id), context);
  }

  private flowContext(
    connection: Readonly<FlowContext['connection']>,
    optionId: string,
    request: Readonly<StartAuthRequest>,
  ): FlowContext {
    return {
      connection,
      optionId,
      serverAddress: request.serverAddress,
      serviceId: request.serviceId,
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
      serverAddress: context.serverAddress,
      serviceId: context.serviceId,
    };
  }

  private async handleAuthStep(
    step: Readonly<AuthStep>,
    context: Readonly<FlowContext>,
  ): Promise<void> {
    switch (step.step) {
      case 'credentials_required':
      case 'challenge_required': {
        this.showCredentialsStep(step, context);
        return;
      }
      case 'redirect_required': {
        this.showFlowError('unsupported', context);
        return;
      }
      case 'completed': {
        await this.completeSignIn();
        return;
      }
      case 'cancelled': {
        this.openAfterCancelledStep(context);
      }
    }
  }

  private showCredentialsStep(
    step: Readonly<Extract<AuthStep, { step: 'credentials_required' | 'challenge_required' }>>,
    context: Readonly<FlowContext>,
  ): void {
    const fields = this.withServiceHelp(step.fields, context.serviceId);

    this.credentials = {
      attemptId: step.attemptId,
      busy: false,
      error: undefined,
      fields,
      help: step.step === 'challenge_required' ? step.help : undefined,
      initialValues: this.initialCredentialValues(fields),
    };

    this.phase = 'credentials';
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

  private async completeSignIn(): Promise<void> {
    this.snapshot = await this.refreshSnapshot();
    this.accountMenuOpen = false;
    await this.loadPreferencesForActiveAccount();
    this.activeTab = 'feed';
    this.phase = 'shell';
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

  private openAfterCancelledStep(context: Readonly<FlowContext>): void {
    if (this.snapshot.accounts.length > 0) {
      this.openSavedAccounts();
    } else {
      this.openConnect(context.serverAddress, false);
    }
  }
}

export { AuthFlow };
