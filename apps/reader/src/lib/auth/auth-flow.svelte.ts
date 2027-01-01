// oxlint-disable eslint/max-lines -- AuthFlow keeps one auth state machine together; its transitions share one set of state.
// oxlint-disable eslint/max-statements -- AuthFlow transitions guard several state updates per auth step.

import { get } from 'svelte/store';
import { i18n } from '../i18n';
import type { AuthPlatform } from '../platform/auth-platform';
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
import { credentialHelpKey, defaultService } from './services';
import type {
  AccountRef,
  AuthErrorCategory,
  AuthSnapshot,
  AuthStep,
  ConnectionDraft,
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

class AuthFlow {
  readonly #auth: AuthPlatform;
  readonly #local: LocalStatePlatform;

  ready = $state(false);
  snapshot = $state<AuthSnapshot>({ accounts: [] });
  connectContext = $state<ConnectContext>({
    fromAccounts: false,
    serverAddress: '',
    serviceId: defaultService.id,
  });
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

  constructor(auth: Readonly<AuthPlatform>, local: Readonly<LocalStatePlatform>) {
    this.#auth = auth;
    this.#local = local;
  }

  async initialize(): Promise<AuthEvent> {
    try {
      return await this.loadInitialState();
    } catch (error) {
      return this.reportError(error, {
        retry: () => this.initialize(),
      });
    } finally {
      this.ready = true;
    }
  }

  private async loadInitialState(): Promise<AuthEvent> {
    const next = await this.refreshSnapshot();
    const pending = await this.#auth.getPendingRedirect?.();

    if (pending !== undefined) {
      this.authContext = {
        connection: pending.connection,
        optionId: pending.optionId,
        serviceId: pending.connection.serviceId,
        ...(pending.connection.displayAddress === ''
          ? {}
          : { serverAddress: pending.connection.displayAddress }),
        resumedAfterRestart: true,
      };

      this.redirect = {
        attemptId: pending.attemptId,
        callbackUrl: pending.callbackUrl,
        handoffUrl: '',
      };

      return { kind: 'redirect' };
    }

    if (next.activeSession !== undefined) {
      await this.loadPreferencesForActiveAccount();
      return { kind: 'signed-in' };
    }

    return next.accounts.length > 0
      ? { kind: 'accounts', navigation: 'reset' }
      : { kind: 'connect', navigation: 'reset' };
  }

  async submitConnect(draft: Readonly<ConnectionDraft>): Promise<AuthEvent> {
    const serverAddress = draft.serverAddress ?? '';

    this.connectContext = {
      fromAccounts: this.connectContext.fromAccounts,
      serverAddress,
      serviceId: draft.serviceId,
    };

    this.connecting = true;

    try {
      return await this.startConnectionAuth(draft);
    } catch (error) {
      return this.reportError(error, {
        changeServer: () =>
          Promise.resolve(
            this.openConnectEvent({
              fromAccounts: this.snapshot.accounts.length > 0,
              navigation: 'back',
              serverAddress,
              serviceId: draft.serviceId,
            }),
          ),
        retry: () => this.submitConnect(draft),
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

    return this.completeRedirect(current, context);
  }

  private async completeRedirect(
    state: Readonly<RedirectState>,
    context: Readonly<FlowContext>,
  ): Promise<AuthEvent> {
    try {
      const result =
        state.callbackUrl === undefined
          ? await this.#auth.performRedirect(state.handoffUrl)
          : { result: 'callback' as const, url: state.callbackUrl };

      const step = await this.#auth.submitRedirectResult(state.attemptId, result);
      this.redirect = undefined;
      return await this.handleAuthStep(step, context);
    } catch (error) {
      this.redirect = undefined;
      void this.#auth.cancelAuth(state.attemptId).catch(() => false);
      return this.showFlowError(toAuthCallError(error).category, context);
    }
  }

  changeServer(): AuthEvent {
    const context = this.authContext;
    const serverAddress = context?.serverAddress ?? this.connectContext.serverAddress;
    const serviceId = context?.serviceId ?? this.connectContext.serviceId;

    return this.openConnectEvent({
      fromAccounts: this.snapshot.accounts.length > 0,
      navigation: this.connectNavigation(context),
      serverAddress,
      serviceId,
    });
  }

  async selectAccount(account: Readonly<SavedAccount>): Promise<AuthEvent> {
    this.savedAccountsError = undefined;
    this.savedAccountsBusyKey = accountKey(account.account);

    try {
      return await this.resolveSelectedAccount(account);
    } catch (error) {
      return this.handleSelectFailure(error, account);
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
      return this.reportError(error, {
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
    this.expiredSession = undefined;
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

    const attemptId = this.credentials?.attemptId ?? this.redirect?.attemptId;

    if (attemptId !== undefined) {
      await this.#auth.cancelAuth(attemptId).catch(() => false);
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

  openConnect(serviceId: string, serverAddress: string, fromAccounts: boolean): void {
    this.clearCredentialAttempt();
    this.credentials = undefined;
    this.redirect = undefined;
    this.message = undefined;
    this.savedAccountsError = undefined;
    this.savedAccountsBusyKey = undefined;
    this.connectContext = { fromAccounts, serverAddress, serviceId };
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
      serverAddress: string;
      serviceId: string;
    }>,
  ): AuthEvent {
    this.openConnect(options.serviceId, options.serverAddress, options.fromAccounts);

    if (this.#reauthing) {
      this.reauthStep = 'connect';
    }

    return { kind: 'connect', navigation: options.navigation };
  }

  private clearCredentialAttempt(): void {
    const attemptId = this.credentials?.attemptId;

    this.authContext = undefined;

    if (attemptId !== undefined) {
      void this.#auth.cancelAuth(attemptId).catch(() => false);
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

  private reportError(error: unknown, actions: ErrorActions): AuthEvent {
    return this.showAuthError(toAuthCallError(error).category, actions);
  }

  private showAuthError(category: AuthErrorCategory, actions: ErrorActions = {}): AuthEvent {
    const copy = errorCopy(category);
    const messageActions: MessageAction[] = [];

    if (actions.retry !== undefined) {
      messageActions.push({
        label: get(i18n).t('auth.actions.tryAgain'),
        run: actions.retry,
        variant: 'primary',
      });
    }

    if (actions.changeServer !== undefined) {
      messageActions.push({
        label: get(i18n).t('auth.actions.changeServer'),
        run: actions.changeServer,
        variant: 'ghost',
      });
    }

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

    this.message = { actions: messageActions, copy: copy.copy, title: copy.title };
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

  private showFlowError(category: AuthErrorCategory, context: Readonly<FlowContext>): AuthEvent {
    return this.showAuthError(category, {
      changeServer: () =>
        Promise.resolve(
          this.openConnectEvent({
            fromAccounts: this.snapshot.accounts.length > 0,
            navigation: this.connectNavigation(context),
            serverAddress: context.serverAddress ?? '',
            serviceId: context.serviceId,
          }),
        ),
      retry: () => this.retryFlow(context),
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
              serverAddress: context.serverAddress ?? '',
              serviceId: context.serviceId,
            }),
          ),
        retry: () => this.retryFlow(context),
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
      return Promise.resolve(this.showFlowError(category, context));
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
    const nextSnapshot = await this.refreshSnapshot();

    if (selection.result === 'active') {
      await this.loadPreferencesForActiveAccount();

      if (this.#reauthing) {
        this.#completeReauthSuccess();
      }

      return { kind: 'signed-in', validation: selection.validation };
    }

    if (this.#reauthing && nextSnapshot.activeSession === undefined) {
      this.snapshot = {
        ...nextSnapshot,
        ...(previousSnapshot.activeSession === undefined
          ? {}
          : { activeSession: previousSnapshot.activeSession }),
      };
    }

    return this.startConnectionAuth({
      account,
      initialUsername: account.identity.username ?? account.account.userId,
      serviceId: account.serviceId,
      ...(account.displayAddress.length === 0 ? {} : { serverAddress: account.displayAddress }),
    });
  }

  private handleSelectFailure(error: unknown, account: Readonly<SavedAccount>): AuthEvent {
    this.savedAccountsBusyKey = undefined;

    return this.reportError(error, {
      changeServer: () =>
        Promise.resolve(
          this.openConnectEvent({
            fromAccounts: this.snapshot.accounts.length > 0,
            navigation: 'replace',
            serverAddress: account.displayAddress,
            serviceId: account.serviceId,
          }),
        ),
      retry: () => this.selectAccount(account),
    });
  }

  private async startConnectionAuth(
    request: Readonly<StartAuthRequest>,
    previous?: Readonly<FlowContext>,
  ): Promise<AuthEvent> {
    const connection = await this.#auth.describeConnection({
      serviceId: request.serviceId,
      ...(request.serverAddress === undefined ? {} : { serverAddress: request.serverAddress }),
    });

    if (connection.authOptions.length !== 1) {
      throw new AuthCallError('unsupported');
    }

    const [option] = connection.authOptions;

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
      void this.#auth.cancelAuth(attemptId).catch(() => false);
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
      serverAddress: context.serverAddress ?? '',
      serviceId: context.serviceId,
    });
  }
}

export { AuthFlow };
