// oxlint-disable eslint/max-lines -- Auth flow scenarios share one fixture set.
// oxlint-disable eslint/max-statements -- Auth flow tests assert several state transitions per scenario.

import { expect, test, vi } from 'vitest';
import type { AuthPlatform } from '../../platform/auth-platform';
import type {
  LocalNetworkPermissionStatus,
  LocalNetworkPlatform,
} from '../../platform/local-network-platform';
import type { LocalStatePlatform, ReaderPreferences } from '../../platform/local-state-platform';
import { AuthFlow } from '../auth-flow.svelte';
import { AuthCallError } from '../errors';
import type {
  AuthSnapshot,
  AuthStep,
  Connection,
  ConnectionDraft,
  CredentialField,
  RedirectFailure,
  RedirectResult,
  SavedAccount,
  Session,
} from '../types';

const EXPECTED_ATTEMPTS = 2;
const EXPECTED_SIGN_OUT_CALLS = 2;
const SERVER_ADDRESS = 'https://reader.example';
const GREADER_DRAFT = { serverAddress: SERVER_ADDRESS, serviceId: 'freshrss-greader' } as const;

const usernameField: CredentialField = { id: 'username', label: 'Username', secret: false };

const credentialFields: readonly CredentialField[] = [
  usernameField,
  { id: 'api_password', label: 'API password', secret: true },
];

const freshrssCredentialFields: readonly CredentialField[] = [
  usernameField,
  {
    help: 'Enable API access in your FreshRSS profile and use its API password.',
    id: 'api_password',
    label: 'API password',
    secret: true,
  },
];

const connection: Connection = {
  authOptions: [
    {
      credentialFields,
      help: "Use your reader's username and API password.",
      id: 'greader-api-password',
      kind: 'credentials',
      label: 'Sign in with API password',
    },
  ],
  backendKind: 'greader',
  displayAddress: SERVER_ADDRESS,
  id: 'greader:https://reader.example/api/greader.php',
  serviceId: 'freshrss-greader',
};

const localConnection: Connection = {
  authOptions: [
    {
      credentialFields: [usernameField],
      help: 'Enter a username. New usernames create a local user on this device.',
      id: 'local-username',
      kind: 'credentials',
      label: 'Use a username',
    },
  ],
  backendKind: 'local',
  displayAddress: '',
  id: 'local',
  serviceId: 'local',
};

const localSession: Session = {
  connectionId: 'local',
  identity: { displayName: 'alice', userId: 'alice', username: 'alice' },
  sessionRef: 'local-session-1',
};

const localSavedAccount: SavedAccount = {
  account: { connectionId: 'local', userId: 'alice' },
  backendKind: 'local',
  displayAddress: '',
  hasStoredAccess: false,
  identity: localSession.identity,
  serviceId: 'local',
};

const session: Session = {
  connectionId: connection.id,
  identity: { displayName: 'Maya Reader', userId: 'maya', username: 'maya' },
  sessionRef: 'session-1',
};

const savedAccount: SavedAccount = {
  account: { connectionId: connection.id, userId: 'maya' },
  backendKind: 'greader',
  displayAddress: SERVER_ADDRESS,
  hasStoredAccess: true,
  identity: session.identity,
  serviceId: 'freshrss-greader',
};

const signedOutAccount: SavedAccount = { ...savedAccount, hasStoredAccess: false };
const notSupported = () => Promise.resolve({ remote: { status: 'notSupported' as const } });

const credentialStep: AuthStep = {
  attemptId: 'attempt-1',
  fields: credentialFields,
  step: 'credentialsRequired',
};

const createFakeAuth = (initial: AuthSnapshot, preferences?: ReaderPreferences) => {
  let current = initial;
  const storedPreferences = preferences ?? { values: {} };

  const platform: AuthPlatform = {
    beginAuth: vi.fn(() => Promise.resolve(credentialStep)),
    cancelAuth: vi.fn(() =>
      Promise.resolve({ attemptId: 'attempt-1', step: 'cancelled' as const }),
    ),
    describeConnection: vi.fn(() => Promise.resolve(connection)),
    forgetAccount: vi.fn(notSupported),
    getSnapshot: vi.fn(() => Promise.resolve(current)),
    openRedirect: vi.fn(() => Promise.resolve()),
    performRedirect: vi.fn(() => Promise.resolve({ result: 'cancelled' as const })),
    selectAccount: vi.fn(() => Promise.resolve({ result: 'signInRequired' as const })),
    signOut: vi.fn(notSupported),
    submitCredentials: vi.fn(() => Promise.resolve({ session, step: 'completed' as const })),
    submitRedirectResult: vi.fn(() =>
      Promise.resolve({ attemptId: 'attempt-1', step: 'cancelled' as const }),
    ),
    validateSession: vi.fn(() => Promise.resolve(session)),
    waitForRedirect: vi.fn(() => Promise.resolve({ result: 'cancelled' as const })),
  };

  const local: LocalStatePlatform = {
    getPreferences: vi.fn(() => Promise.resolve(storedPreferences)),
    setPreference: vi.fn(() => Promise.resolve()),
  };

  const localNetwork: LocalNetworkPlatform = {
    getStatus: vi.fn(() => Promise.resolve('notRequired' as const)),
    openSettings: vi.fn(() => Promise.resolve()),
    requestPermission: vi.fn(() => Promise.resolve('notRequired' as const)),
  };

  return {
    local,
    localNetwork,
    platform,
    setSnapshot: (next: AuthSnapshot) => {
      current = next;
    },
  };
};

const createLocalAuthFake = (accounts: readonly SavedAccount[] = []) => {
  const fake = createFakeAuth({ accounts: [...accounts] });
  fake.platform.describeConnection = vi.fn(() => Promise.resolve(localConnection));

  fake.platform.beginAuth = vi.fn(() =>
    Promise.resolve({
      attemptId: 'local-attempt-1',
      fields: [usernameField],
      step: 'credentialsRequired' as const,
    }),
  );

  return fake;
};

const reachCredentials = async (flow: Readonly<AuthFlow>): Promise<void> => {
  await flow.initialize();
  await flow.submitConnect(GREADER_DRAFT);
};

const createSavedAccountFlow = async (account: SavedAccount) => {
  const fake = createFakeAuth({ accounts: [account] });
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);
  const event = await flow.initialize();
  return { event, fake, flow };
};

const createSignedInFlow = async () => {
  const fake = createFakeAuth({ accounts: [savedAccount], activeSession: session });
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);
  const event = await flow.initialize();
  return { event, fake, flow };
};

const createInvalidCredentialsFlow = () => {
  const fake = createFakeAuth({ accounts: [] });

  const beginAuth = vi
    .fn()
    .mockResolvedValueOnce(credentialStep)
    .mockResolvedValueOnce({
      attemptId: 'attempt-2',
      fields: credentialFields,
      step: 'credentialsRequired' as const,
    });

  fake.platform.beginAuth = beginAuth;

  fake.platform.submitCredentials = vi.fn(() =>
    Promise.reject(new AuthCallError('invalidCredentials')),
  );

  return { beginAuth, flow: new AuthFlow(fake.platform, fake.local, fake.localNetwork) };
};

const findChangeServerAction = (flow: Readonly<AuthFlow>) => {
  const action = flow.message?.actions.find((entry) => entry.variant === 'ghost');

  if (action === undefined) {
    throw new Error('Expected a change server action');
  }

  return action;
};

test('empty snapshot lands on connect with no service selected', async () => {
  const fake = createFakeAuth({ accounts: [] });
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  const event = await flow.initialize();

  expect(event).toEqual({ kind: 'connect', navigation: 'reset' });
  expect(flow.connectContext).toEqual({ fromAccounts: false });
  expect(flow.ready).toBe(true);
});

test('opening connect from saved accounts starts with no service selected', async () => {
  const { flow } = await createSavedAccountFlow(signedOutAccount);

  flow.openConnect({ fromAccounts: true });

  expect(flow.connectContext).toEqual({ fromAccounts: true });
  expect(flow.connectFormKey).toBe(1);
});

test('saved accounts land on the saved-accounts screen', async () => {
  const { event, flow } = await createSavedAccountFlow(signedOutAccount);

  expect(event).toEqual({ kind: 'accounts', navigation: 'reset' });
  expect(flow.ready).toBe(true);
});

test('signed-in snapshot opens the shell and loads stored show-read preferences', async () => {
  const fake = createFakeAuth(
    { accounts: [savedAccount], activeSession: session },
    { values: { 'show_read.feed': true, 'show_read.later': false } },
  );

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  const event = await flow.initialize();

  expect(event).toEqual({ kind: 'signed-in' });
  expect(fake.local.getPreferences).toHaveBeenCalledWith();
  expect(flow.showReadByTab).toEqual({ favourites: true, feed: true, later: false });
});

test('connecting probes the server and shows provider credential fields', async () => {
  const fake = createFakeAuth({ accounts: [] });
  const describeConnection = vi.fn(() => Promise.resolve(connection));
  fake.platform.describeConnection = describeConnection;
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await reachCredentials(flow);

  expect(describeConnection).toHaveBeenCalledWith({
    serverAddress: SERVER_ADDRESS,
    serviceId: 'freshrss-greader',
  });

  expect(flow.credentials?.fields).toEqual(freshrssCredentialFields);
  expect(flow.credentials?.help).toBe("Use your reader's username and API password.");
});

test('submitting credentials saves the account and signs in', async () => {
  const fake = createFakeAuth({ accounts: [] });

  const submitCredentials = vi.fn(() => {
    fake.setSnapshot({ accounts: [savedAccount], activeSession: session });
    return Promise.resolve({ session, step: 'completed' as const });
  });

  fake.platform.submitCredentials = submitCredentials;
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await reachCredentials(flow);
  const event = await flow.submitCredentials({ api_password: 'secret', username: 'maya' });

  expect(submitCredentials).toHaveBeenCalledWith('attempt-1', {
    api_password: 'secret',
    username: 'maya',
  });

  expect(event).toEqual({ kind: 'signed-in' });
  expect(flow.snapshot).toEqual({ accounts: [savedAccount], activeSession: session });
  expect(flow.credentials).toBeUndefined();
});

test('invalid credentials stay in the form with a fresh attempt and plain error copy', async () => {
  const { beginAuth, flow } = createInvalidCredentialsFlow();

  await reachCredentials(flow);
  const event = await flow.submitCredentials({ api_password: 'wrong', username: 'maya' });

  expect(beginAuth).toHaveBeenCalledTimes(EXPECTED_ATTEMPTS);
  expect(event).toEqual({ kind: 'credentials' });
  expect(flow.credentials?.attemptId).toBe('attempt-2');
  expect(flow.credentials?.busy).toBe(false);
  expect(flow.credentials?.initialValues).toEqual({ api_password: 'wrong', username: 'maya' });

  expect(flow.credentials?.error).toBe(
    "That username or password didn't work. Check your details and try again.",
  );
});

test('a signed-out saved account opens sign-in with its username prefilled', async () => {
  const { fake, flow } = await createSavedAccountFlow(signedOutAccount);
  const selectAccount = vi.fn(() => Promise.resolve({ result: 'signInRequired' as const }));
  fake.platform.selectAccount = selectAccount;

  const event = await flow.selectAccount(signedOutAccount);

  expect(selectAccount).toHaveBeenCalledWith(signedOutAccount.account);
  expect(event).toEqual({ kind: 'credentials' });
  expect(flow.credentials?.initialValues).toEqual({ username: 'maya' });
  expect(flow.savedAccountsBusyKey).toBeUndefined();
});

test('selecting a stored account preserves selection validation status', async () => {
  const { fake, flow } = await createSavedAccountFlow(savedAccount);
  fake.setSnapshot({ accounts: [savedAccount], activeSession: session });

  fake.platform.selectAccount = vi.fn(() =>
    Promise.resolve({ result: 'active', session, validation: 'deferred' } as const),
  );

  const event = await flow.selectAccount(savedAccount);

  expect(event).toEqual({ kind: 'signed-in', validation: 'deferred' });
  expect(flow.snapshot.activeSession).toEqual(session);
});

test('sign out keeps the account without stored access and returns to saved accounts', async () => {
  const { fake, flow } = await createSignedInFlow();
  const signOut = vi.fn(notSupported);
  fake.platform.signOut = signOut;
  fake.setSnapshot({ accounts: [signedOutAccount] });

  const event = await flow.signOut();

  expect(signOut).toHaveBeenCalledWith(session);
  expect(event).toEqual({ destination: 'accounts', kind: 'signed-out' });
  expect(flow.snapshot).toEqual({ accounts: [signedOutAccount] });
  expect(flow.signingOut).toBe(false);
});

test('sign-out failure shows a retryable error screen', async () => {
  const { fake, flow } = await createSignedInFlow();
  fake.platform.signOut = vi.fn(() => Promise.reject(new AuthCallError('networkFailure')));

  const event = await flow.signOut();

  expect(event).toEqual({ kind: 'message' });
  expect(flow.message?.actions.map((action) => action.variant)).toEqual(['primary']);
  expect(flow.snapshot.activeSession).toEqual(session);
});

test('removing the last saved account returns to the connect screen', async () => {
  const { fake, flow } = await createSavedAccountFlow(signedOutAccount);
  const forgetAccount = vi.fn(notSupported);
  fake.platform.forgetAccount = forgetAccount;
  fake.setSnapshot({ accounts: [] });

  const event = await flow.removeAccount(signedOutAccount);

  expect(forgetAccount).toHaveBeenCalledWith(signedOutAccount.account);
  expect(flow.snapshot.accounts).toEqual([]);
  expect(event).toEqual({ destination: 'connect', kind: 'signed-out' });
});

test('removing another account while signed in returns to the shell', async () => {
  const { fake, flow } = await createSignedInFlow();
  const forgetAccount = vi.fn(notSupported);
  fake.platform.forgetAccount = forgetAccount;

  const event = await flow.removeAccount(signedOutAccount);

  expect(forgetAccount).toHaveBeenCalledWith(signedOutAccount.account);
  expect(event).toEqual({ kind: 'shell' });
});

test('removing an account failure keeps the saved account and reports the error inline', async () => {
  const { fake, flow } = await createSavedAccountFlow(signedOutAccount);
  fake.platform.forgetAccount = vi.fn(() => Promise.reject(new AuthCallError('networkFailure')));

  const event = await flow.removeAccount(signedOutAccount);

  expect(event).toBeUndefined();
  expect(flow.snapshot.accounts).toEqual([signedOutAccount]);
  expect(flow.savedAccountsError).toBeTruthy();
});

test('session expiry prompts in place and can be dismissed', async () => {
  const { flow } = await createSignedInFlow();

  flow.handleSessionExpired();
  expect(flow.expiredSession).toEqual(savedAccount);

  flow.dismissSessionExpired();
  expect(flow.expiredSession).toBeUndefined();
});

test('reauthenticating an expired session reopens saved account sign-in in place', async () => {
  const { fake, flow } = await createSignedInFlow();
  const selectAccount = vi.fn(() => Promise.resolve({ result: 'signInRequired' as const }));
  fake.platform.selectAccount = selectAccount;
  flow.handleSessionExpired();
  fake.setSnapshot({ accounts: [signedOutAccount] });

  const event = await flow.reauthenticateExpired();

  expect(selectAccount).toHaveBeenCalledWith(savedAccount.account);
  expect(event).toEqual({ kind: 'credentials' });
  expect(flow.expiredSession).toEqual(savedAccount);
  expect(flow.reauthStep).toBe('credentials');
  expect(flow.snapshot.activeSession).toEqual(session);
  expect(flow.credentials?.initialValues).toEqual({ username: 'maya' });
});

test('cancelling reauthentication returns to the session-expired context', async () => {
  const { fake, flow } = await createSignedInFlow();
  fake.platform.selectAccount = vi.fn(() => Promise.resolve({ result: 'signInRequired' as const }));
  flow.handleSessionExpired();
  fake.setSnapshot({ accounts: [signedOutAccount] });
  await flow.reauthenticateExpired();

  await flow.cancelReauth();

  expect(flow.reauthStep).toBeUndefined();
  expect(flow.credentials).toBeUndefined();
  expect(flow.expiredSession).toEqual(savedAccount);
  expect(flow.snapshot.activeSession).toEqual(session);
  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('attempt-1', 'cleanup');
});

test('changing server during reauthentication keeps the expired context', async () => {
  const { fake, flow } = await createSignedInFlow();
  fake.platform.selectAccount = vi.fn(() => Promise.resolve({ result: 'signInRequired' as const }));
  flow.handleSessionExpired();
  fake.setSnapshot({ accounts: [signedOutAccount] });

  await flow.reauthenticateExpired();
  flow.changeServer();

  expect(flow.reauthStep).toBe('connect');
  expect(flow.expiredSession).toEqual(savedAccount);
  expect(flow.snapshot.activeSession).toEqual(session);
});

test('reauth errors keep the expired context for the cached screen', async () => {
  const { fake, flow } = await createSignedInFlow();
  fake.platform.selectAccount = vi.fn(() => Promise.resolve({ result: 'signInRequired' as const }));
  flow.handleSessionExpired();
  fake.setSnapshot({ accounts: [signedOutAccount] });
  await flow.reauthenticateExpired();

  fake.platform.submitCredentials = vi.fn(() =>
    Promise.reject(new AuthCallError('networkFailure')),
  );

  const event = await flow.submitCredentials({ api_password: 'secret', username: 'maya' });

  expect(event).toEqual({ kind: 'message' });
  expect(flow.reauthStep).toBe('message');
  expect(flow.expiredSession).toEqual(savedAccount);
  expect(flow.snapshot.activeSession).toEqual(session);
  expect(flow.message?.actions.map((action) => action.label)).toContain('Back');
});

test('successful reauthentication clears the expired context and signals completion', async () => {
  const { fake, flow } = await createSignedInFlow();
  fake.platform.selectAccount = vi.fn(() => Promise.resolve({ result: 'signInRequired' as const }));
  flow.handleSessionExpired();
  fake.setSnapshot({ accounts: [signedOutAccount] });
  await flow.reauthenticateExpired();

  fake.platform.submitCredentials = vi.fn(() => {
    fake.setSnapshot({ accounts: [savedAccount], activeSession: session });
    return Promise.resolve({ session, step: 'completed' as const });
  });

  const event = await flow.submitCredentials({ api_password: 'secret', username: 'maya' });

  expect(event).toEqual({ kind: 'signed-in' });
  expect(flow.expiredSession).toBeUndefined();
  expect(flow.reauthStep).toBeUndefined();
  expect(flow.reauthCompletedToken).toBe(1);
  expect(flow.snapshot.activeSession).toEqual(session);
});

test('changing show read saves it for the selected page', async () => {
  const { fake, flow } = await createSignedInFlow();

  flow.setShowRead('later', false);

  expect(flow.showReadByTab.later).toBe(false);

  expect(fake.local.setPreference).toHaveBeenCalledWith('show_read.later', false);
});

test('changing server from credentials cancels the attempt and returns to connect', async () => {
  const fake = createFakeAuth({ accounts: [] });
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await reachCredentials(flow);

  const event = flow.changeServer();

  expect(event).toEqual({ kind: 'connect', navigation: 'back' });
  expect(flow.credentials).toBeUndefined();

  expect(flow.connectContext).toEqual({
    fromAccounts: false,
    serverAddress: SERVER_ADDRESS,
    serviceId: 'freshrss-greader',
  });

  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('attempt-1', 'cleanup');
});

test('change server after a connection error keeps the selected service and address', async () => {
  const fake = createFakeAuth({ accounts: [] });

  fake.platform.describeConnection = vi.fn(() => Promise.reject(new AuthCallError('unreachable')));

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await flow.initialize();
  const event = await flow.submitConnect(GREADER_DRAFT);

  expect(event).toEqual({ kind: 'message' });

  const nextEvent = await findChangeServerAction(flow).run();

  expect(nextEvent).toEqual({ kind: 'connect', navigation: 'back' });

  expect(flow.connectContext).toEqual({
    fromAccounts: false,
    serverAddress: SERVER_ADDRESS,
    serviceId: 'freshrss-greader',
  });
});

test('message actions run retries and report the next auth event', async () => {
  const { fake, flow } = await createSignedInFlow();

  const signOut = vi
    .fn()
    .mockRejectedValueOnce(new AuthCallError('networkFailure'))
    .mockResolvedValue(await notSupported());

  fake.platform.signOut = signOut;
  fake.setSnapshot({ accounts: [signedOutAccount] });

  const firstEvent = await flow.signOut();
  expect(firstEvent).toEqual({ kind: 'message' });
  expect(signOut).toHaveBeenCalledTimes(1);

  const nextEvent = await flow.message?.actions[0]?.run();

  expect(signOut).toHaveBeenCalledTimes(EXPECTED_SIGN_OUT_CALLS);
  expect(nextEvent).toEqual({ destination: 'accounts', kind: 'signed-out' });
});

test('connecting to the local service omits the server address and uses its option help', async () => {
  const fake = createLocalAuthFake();
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await flow.initialize();
  const event = await flow.submitConnect({ serviceId: 'local' });

  expect(fake.platform.describeConnection).toHaveBeenCalledWith({ serviceId: 'local' });
  expect(event).toEqual({ kind: 'credentials' });

  expect(flow.connectContext).toEqual({
    fromAccounts: false,
    serviceId: 'local',
  });

  expect(flow.credentials?.fields).toEqual([usernameField]);

  expect(flow.credentials?.help).toBe(
    'Enter a username. New usernames create a local user on this device.',
  );
});

test('signing in with a local username completes and saves the local account', async () => {
  const fake = createLocalAuthFake();

  fake.platform.submitCredentials = vi.fn(() => {
    fake.setSnapshot({ accounts: [localSavedAccount], activeSession: localSession });
    return Promise.resolve({ session: localSession, step: 'completed' as const });
  });

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await flow.initialize();
  await flow.submitConnect({ serviceId: 'local' });
  const event = await flow.submitCredentials({ username: 'alice' });

  expect(fake.platform.submitCredentials).toHaveBeenCalledWith('local-attempt-1', {
    username: 'alice',
  });

  expect(event).toEqual({ kind: 'signed-in' });
  expect(flow.snapshot).toEqual({ accounts: [localSavedAccount], activeSession: localSession });
});

test('a signed-out local account opens username sign-in without a server address', async () => {
  const fake = createLocalAuthFake([localSavedAccount]);
  fake.platform.selectAccount = vi.fn(() => Promise.resolve({ result: 'signInRequired' as const }));
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await flow.initialize();
  const event = await flow.selectAccount(localSavedAccount);

  expect(fake.platform.describeConnection).toHaveBeenCalledWith({ serviceId: 'local' });
  expect(event).toEqual({ kind: 'credentials' });
  expect(flow.credentials?.initialValues).toEqual({ username: 'alice' });
});

test('blank local usernames show the local username error copy', async () => {
  const fake = createLocalAuthFake();

  fake.platform.submitCredentials = vi.fn(() =>
    Promise.reject(new AuthCallError('invalidCredentials')),
  );

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await flow.initialize();
  await flow.submitConnect({ serviceId: 'local' });
  const event = await flow.submitCredentials({ username: '   ' });

  expect(event).toEqual({ kind: 'credentials' });
  expect(flow.credentials?.error).toBe('Enter a username to continue.');
});

const redirectConnection: Connection = {
  authOptions: [
    {
      credentialFields: [],
      help: 'Continue to your identity provider to sign in.',
      id: 'freshrss-oidc',
      kind: 'redirect',
      label: 'Sign in with single sign-on',
    },
  ],
  backendKind: 'freshrss',
  displayAddress: SERVER_ADDRESS,
  id: 'freshrss:https://reader.example',
  serviceId: 'freshrss-extension',
};

const redirectSession: Session = {
  connectionId: redirectConnection.id,
  identity: { displayName: 'Alice', userId: 'alice', username: 'alice' },
  sessionRef: 'redirect-session-1',
};

const REDIRECT_URL = 'https://idp.example/authorize?state=abc';
const REDIRECT_CALLBACK = 'dev.calmcolumn.reader://auth/callback?code=code-1&state=abc';

const redirectFailureMock = (failure?: Readonly<RedirectFailure>) =>
  vi.fn(() => Promise.resolve(failure));

const expectSignInNotCompleted = (flow: Readonly<AuthFlow>): void => {
  expect(flow.message?.title).toBe("Sign-in wasn't completed");

  expect(flow.message?.copy).toBe("You can try again whenever you're ready.");
};

const createLaunchFailureFlow = async (
  failure: Readonly<RedirectFailure>,
  accounts: readonly SavedAccount[] = [],
) => {
  const fake = createFakeAuth({ accounts: [...accounts] });
  fake.platform.takeRedirectFailure = redirectFailureMock(failure);
  fake.platform.describeConnection = vi.fn(() => Promise.resolve(redirectConnection));

  fake.platform.beginAuth = vi.fn(() =>
    Promise.resolve({
      attemptId: 'redirect-attempt-2',
      handoffUrl: REDIRECT_URL,
      step: 'redirectRequired' as const,
    }),
  );

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);
  const event = await flow.initialize();

  return { event, fake, flow };
};

const createWaitingHandoffFlow = async () => {
  const { fake, flow } = await createRedirectFlow();
  const deferred = Promise.withResolvers<RedirectResult>();

  fake.platform.performRedirect = vi.fn(() => deferred.promise);

  const pending = flow.performRedirect();

  return { deferred, fake, flow, pending };
};

const createRedirectFlow = async () => {
  const fake = createFakeAuth({ accounts: [] });

  fake.platform.describeConnection = vi.fn(() => Promise.resolve(redirectConnection));

  fake.platform.beginAuth = vi.fn(() =>
    Promise.resolve({
      attemptId: 'redirect-attempt-1',
      handoffUrl: REDIRECT_URL,
      step: 'redirectRequired' as const,
    }),
  );

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await flow.initialize();

  const event = await flow.submitConnect({
    serverAddress: SERVER_ADDRESS,
    serviceId: 'freshrss-extension',
  });

  return { event, fake, flow };
};

test('redirect sign-in hands off through the platform and resumes after callback', async () => {
  const { event, fake, flow } = await createRedirectFlow();

  expect(event).toEqual({ kind: 'redirect' });

  expect(flow.redirect).toEqual({
    attemptId: 'redirect-attempt-1',
    handoffUrl: REDIRECT_URL,
    waitOnly: false,
  });

  fake.platform.performRedirect = vi.fn(() =>
    Promise.resolve({ result: 'callback' as const, url: REDIRECT_CALLBACK }),
  );

  fake.platform.submitRedirectResult = vi.fn(() =>
    Promise.resolve({ session: redirectSession, step: 'completed' as const }),
  );

  fake.setSnapshot({ accounts: [], activeSession: redirectSession });

  const signedInEvent = await flow.performRedirect();

  expect(fake.platform.performRedirect).toHaveBeenCalledWith('redirect-attempt-1', REDIRECT_URL);

  expect(fake.platform.submitRedirectResult).toHaveBeenCalledWith('redirect-attempt-1', {
    result: 'callback',
    url: REDIRECT_CALLBACK,
  });

  expect(signedInEvent).toEqual({ kind: 'signed-in' });
});

test('redirect handoff failure maps to the plain-language error screen', async () => {
  const { fake, flow } = await createRedirectFlow();
  fake.platform.performRedirect = vi.fn(() => Promise.reject(new AuthCallError('unreachable')));
  const event = await flow.performRedirect();

  expect(event).toEqual({ kind: 'message' });
  expect(flow.redirect).toBeUndefined();
  expect(flow.message?.title).toBe("Couldn't reach your reader");
  expect(await flow.message?.actions[1]?.run()).toEqual({ kind: 'connect', navigation: 'back' });
});

const createPendingRedirectFlow = async (
  accounts: readonly SavedAccount[] = [],
  callbackUrl?: string,
) => {
  const fake = createFakeAuth({ accounts: [...accounts] });

  const pendingConnection: Connection = {
    authOptions: [
      {
        credentialFields: [],
        help: 'Continue to your identity provider to sign in.',
        id: 'freshrss-oidc',
        kind: 'redirect',
        label: 'Sign in with single sign-on',
      },
    ],
    backendKind: 'freshrss',
    displayAddress: SERVER_ADDRESS,
    id: 'freshrss:https://reader.example',
    serviceId: 'freshrss-extension',
  };

  fake.platform.getPendingRedirect = vi.fn(() =>
    Promise.resolve({
      attemptId: 'redirect-attempt-1',
      ...(callbackUrl === undefined ? {} : { callbackUrl }),
      connection: pendingConnection,
      handoffUrl: REDIRECT_URL,
      optionId: 'freshrss-oidc',
    }),
  );

  fake.platform.submitRedirectResult = vi.fn(() =>
    Promise.resolve({ session: redirectSession, step: 'completed' as const }),
  );

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);
  const event = await flow.initialize();

  return { event, fake, flow, pendingConnection };
};

test('pending redirect sign-in resumes after app restart without reopening the browser', async () => {
  const { event, fake, flow, pendingConnection } = await createPendingRedirectFlow(
    [],
    REDIRECT_CALLBACK,
  );

  expect(event).toEqual({ kind: 'redirect' });

  expect(flow.redirect).toEqual({
    attemptId: 'redirect-attempt-1',
    callbackUrl: REDIRECT_CALLBACK,
    handoffUrl: REDIRECT_URL,
    waitOnly: true,
  });

  expect(flow.authContext?.connection).toEqual(pendingConnection);

  fake.setSnapshot({ accounts: [], activeSession: redirectSession });
  const completed = await flow.performRedirect();

  expect(fake.platform.performRedirect).not.toHaveBeenCalled();

  expect(fake.platform.submitRedirectResult).toHaveBeenCalledWith('redirect-attempt-1', {
    result: 'callback',
    url: REDIRECT_CALLBACK,
  });

  expect(completed).toEqual({ kind: 'signed-in' });
});

test('pending redirect failure keeps saved accounts loaded', async () => {
  const { fake, flow } = await createPendingRedirectFlow([savedAccount], REDIRECT_CALLBACK);

  fake.platform.submitRedirectResult = vi.fn(() => Promise.reject(new AuthCallError('denied')));
  const event = await flow.performRedirect();

  expect(event).toEqual({ kind: 'message' });
  expect(flow.snapshot.accounts).toEqual([savedAccount]);

  expect(await flow.message?.actions[1]?.run()).toEqual({
    kind: 'connect',
    navigation: 'replace',
  });
});

test('retrying a cold-start redirect keeps replacing on later failure', async () => {
  const { fake, flow, pendingConnection } = await createPendingRedirectFlow([], REDIRECT_CALLBACK);

  fake.platform.submitRedirectResult = vi
    .fn()
    .mockRejectedValueOnce(new AuthCallError('denied'))
    .mockRejectedValueOnce(new AuthCallError('denied'));

  fake.platform.describeConnection = vi.fn(() => Promise.resolve(pendingConnection));

  fake.platform.beginAuth = vi.fn(() =>
    Promise.resolve({
      attemptId: 'redirect-attempt-2',
      handoffUrl: REDIRECT_URL,
      step: 'redirectRequired' as const,
    }),
  );

  expect(await flow.performRedirect()).toEqual({ kind: 'message' });

  expect(await flow.message?.actions[0]?.run()).toEqual({ kind: 'redirect' });
  expect(flow.authContext?.resumedAfterRestart).toBe(true);
  expect(await flow.performRedirect()).toEqual({ kind: 'message' });

  expect(await flow.message?.actions[1]?.run()).toEqual({
    kind: 'connect',
    navigation: 'replace',
  });
});

test('pending redirect without startup callback waits on the resumed attempt', async () => {
  const { event, fake, flow } = await createPendingRedirectFlow();

  expect({
    connectContext: flow.connectContext,
    event,
    redirect: flow.redirect,
  }).toEqual({
    connectContext: {
      fromAccounts: false,
      serverAddress: SERVER_ADDRESS,
      serviceId: 'freshrss-extension',
    },
    event: { kind: 'redirect' },
    redirect: {
      attemptId: 'redirect-attempt-1',
      handoffUrl: REDIRECT_URL,
      waitOnly: true,
    },
  });

  fake.platform.waitForRedirect = vi.fn(() =>
    Promise.resolve({ result: 'callback' as const, url: REDIRECT_CALLBACK }),
  );

  fake.setSnapshot({ accounts: [], activeSession: redirectSession });
  const completed = await flow.performRedirect();

  expect(fake.platform.performRedirect).not.toHaveBeenCalled();
  expect(fake.platform.waitForRedirect).toHaveBeenCalledWith('redirect-attempt-1');

  expect(fake.platform.submitRedirectResult).toHaveBeenCalledWith('redirect-attempt-1', {
    result: 'callback',
    url: REDIRECT_CALLBACK,
  });

  expect(completed).toEqual({ kind: 'signed-in' });
});

const createWaitingRedirectFlow = async () => {
  const { fake, flow } = await createPendingRedirectFlow();
  const deferred = Promise.withResolvers<RedirectResult>();
  fake.platform.waitForRedirect = vi.fn(() => deferred.promise);
  const waiting = flow.performRedirect();
  return { deferred, fake, flow, waiting };
};

test('reopening a resumed redirect keeps the same waiting attempt', async () => {
  const { deferred, fake, flow, waiting } = await createWaitingRedirectFlow();
  const state = flow.redirect;

  expect(await flow.openRedirect()).toBeUndefined();
  expect(fake.platform.openRedirect).toHaveBeenCalledWith('redirect-attempt-1', REDIRECT_URL);
  expect(fake.platform.performRedirect).not.toHaveBeenCalled();
  expect(fake.platform.beginAuth).not.toHaveBeenCalled();
  expect(fake.platform.cancelAuth).not.toHaveBeenCalled();
  expect(flow.redirect).toBe(state);

  deferred.resolve({ result: 'cancelled' });
  await waiting;
});

test('reopening browser failure recovers through the redirect error flow', async () => {
  const { deferred, fake, flow, waiting } = await createWaitingRedirectFlow();
  fake.platform.openRedirect = vi.fn(() => Promise.reject(new AuthCallError('unreachable')));

  const event = await flow.openRedirect();

  expect(event).toEqual({ kind: 'message' });
  expect(flow.redirect).toBeUndefined();
  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('redirect-attempt-1', 'cleanup');

  deferred.resolve({ result: 'callback', url: REDIRECT_CALLBACK });
  expect(await waiting).toEqual({ kind: 'none' });
  expect(fake.platform.submitRedirectResult).not.toHaveBeenCalled();

  expect(await flow.message?.actions[1]?.run()).toEqual({
    kind: 'connect',
    navigation: 'replace',
  });
});

test('cancelling a waiting redirect returns to connect and cancels the attempt', async () => {
  const { fake, flow } = await createRedirectFlow();

  const event = await flow.cancelRedirect('redirect-attempt-1');

  expect(event).toEqual({ kind: 'connect', navigation: 'replace' });
  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('redirect-attempt-1', 'user-cancel');
  expect(flow.redirect).toBeUndefined();
  expect(flow.authContext).toBeUndefined();
});

test('cancelling a resumed redirect with saved accounts returns to saved accounts', async () => {
  const { fake, flow } = await createPendingRedirectFlow([savedAccount]);

  const event = await flow.cancelRedirect('redirect-attempt-1');

  expect(event).toEqual({ kind: 'accounts', navigation: 'reset' });
  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('redirect-attempt-1', 'user-cancel');
  expect(flow.redirect).toBeUndefined();
});

test('cancelling a redirect during the final exchange reflects a completed session', async () => {
  const { flow, pending } = await createDelayedExchangeFlow();

  const event = await flow.cancelRedirect('redirect-attempt-1');

  expect(event).toEqual({ kind: 'signed-in' });
  expect(await pending).toEqual({ kind: 'none' });
  expect(flow.redirect).toBeUndefined();
});

test('leaving redirect cancels and clears the current attempt', async () => {
  const { fake, flow } = await createRedirectFlow();
  const deferred = Promise.withResolvers<RedirectResult>();

  fake.platform.performRedirect = vi.fn(() => deferred.promise);
  const pending = flow.performRedirect();

  await flow.leaveRedirect('redirect-attempt-1');

  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('redirect-attempt-1', 'user-cancel');
  expect(flow.redirect).toBeUndefined();
  expect(flow.authContext).toBeUndefined();

  deferred.resolve({ result: 'cancelled' });
  expect(await pending).toEqual({ kind: 'none' });
});

test('leaving redirect ignores a late callback', async () => {
  const { fake, flow } = await createRedirectFlow();
  const deferred = Promise.withResolvers<RedirectResult>();

  fake.platform.performRedirect = vi.fn(() => deferred.promise);
  const pending = flow.performRedirect();

  await flow.leaveRedirect('redirect-attempt-1');
  deferred.resolve({ result: 'callback', url: REDIRECT_CALLBACK });

  expect(await pending).toEqual({ kind: 'none' });
  expect(fake.platform.submitRedirectResult).not.toHaveBeenCalled();
  expect(flow.message).toBeUndefined();
  expect(flow.snapshot.activeSession).toBeUndefined();
});

test('leaving redirect ignores a late handoff error', async () => {
  const { fake, flow } = await createRedirectFlow();
  const deferred = Promise.withResolvers<RedirectResult>();

  fake.platform.performRedirect = vi.fn(() => deferred.promise);
  const pending = flow.performRedirect();

  await flow.leaveRedirect('redirect-attempt-1');
  deferred.reject(new AuthCallError('mfaTimeout'));

  expect(await pending).toEqual({ kind: 'none' });
  expect(flow.message).toBeUndefined();
});

test('leaving redirect ignores a late submit result', async () => {
  const { fake, flow } = await createRedirectFlow();
  const deferred = Promise.withResolvers<AuthStep>();

  fake.platform.performRedirect = vi.fn(() =>
    Promise.resolve({ result: 'callback' as const, url: REDIRECT_CALLBACK }),
  );

  fake.platform.submitRedirectResult = vi.fn(() => deferred.promise);
  const pending = flow.performRedirect();

  await vi.waitFor(() => {
    expect(fake.platform.submitRedirectResult).toHaveBeenCalled();
  });

  await flow.leaveRedirect('redirect-attempt-1');
  deferred.resolve({ session: redirectSession, step: 'completed' });

  expect(await pending).toEqual({ kind: 'none' });
  expect(flow.message).toBeUndefined();
});

const createDelayedExchangeFlow = async () => {
  const { fake, flow } = await createRedirectFlow();
  const deferred = Promise.withResolvers<AuthStep>();

  fake.platform.performRedirect = vi.fn(() =>
    Promise.resolve({ result: 'callback' as const, url: REDIRECT_CALLBACK }),
  );

  fake.platform.submitRedirectResult = vi.fn(() => deferred.promise);

  fake.platform.cancelAuth = vi.fn(() => {
    fake.setSnapshot({ accounts: [], activeSession: redirectSession });

    deferred.resolve({ session: redirectSession, step: 'completed' });

    return Promise.resolve({
      attemptId: 'redirect-attempt-1',
      step: 'cancelled' as const,
    });
  });

  const pending = flow.performRedirect();

  await vi.waitFor(() => {
    expect(fake.platform.submitRedirectResult).toHaveBeenCalled();
  });

  return { flow, pending };
};

test('leaving redirect during the final exchange reflects a completed session', async () => {
  const { flow, pending } = await createDelayedExchangeFlow();
  const event = await flow.leaveRedirect('redirect-attempt-1');

  expect(event).toEqual({ kind: 'signed-in' });
  expect(await pending).toEqual({ kind: 'none' });
  expect(flow.snapshot.activeSession).toEqual(redirectSession);
});

test('leaving redirect ignores a different current attempt', async () => {
  const { fake, flow } = await createRedirectFlow();

  await flow.leaveRedirect('other-attempt');

  expect(fake.platform.cancelAuth).not.toHaveBeenCalled();
  expect(flow.redirect?.attemptId).toBe('redirect-attempt-1');
});

const prepareRedirectReauth = async () => {
  const { fake, flow } = await createSignedInFlow();

  fake.platform.selectAccount = vi.fn(() => Promise.resolve({ result: 'signInRequired' as const }));
  fake.platform.describeConnection = vi.fn(() => Promise.resolve(redirectConnection));

  fake.platform.beginAuth = vi.fn(() =>
    Promise.resolve({
      attemptId: 'reauth-redirect-1',
      handoffUrl: REDIRECT_URL,
      step: 'redirectRequired' as const,
    }),
  );

  flow.handleSessionExpired();
  fake.setSnapshot({ accounts: [signedOutAccount] });

  const event = await flow.reauthenticateExpired();

  return { event, fake, flow };
};

test('redirect reauthentication completes in place and clears the expired context', async () => {
  const { event, fake, flow } = await prepareRedirectReauth();

  expect(event).toEqual({ kind: 'redirect' });
  expect(flow.reauthStep).toBe('redirect');
  expect(flow.redirect?.attemptId).toBe('reauth-redirect-1');
  expect(flow.snapshot.activeSession).toEqual(session);

  fake.platform.performRedirect = vi.fn(() =>
    Promise.resolve({ result: 'callback' as const, url: REDIRECT_CALLBACK }),
  );

  fake.platform.submitRedirectResult = vi.fn(() =>
    Promise.resolve({ session: redirectSession, step: 'completed' as const }),
  );

  fake.setSnapshot({ accounts: [savedAccount], activeSession: redirectSession });

  expect(await flow.performRedirect()).toEqual({ kind: 'signed-in' });
  expect(flow.expiredSession).toBeUndefined();
  expect(flow.reauthStep).toBeUndefined();
  expect(flow.reauthCompletedToken).toBe(1);
  expect(flow.snapshot.activeSession).toEqual(redirectSession);
});

test('a runtime redirect failure during reauthentication shows the reauth message', async () => {
  const { fake, flow } = await prepareRedirectReauth();

  fake.platform.takeRedirectFailure = redirectFailureMock({
    connection: redirectConnection,
    optionId: 'freshrss-oidc',
  });

  const event = await flow.handleRedirectFailureEvent();

  expect(event).toEqual({ kind: 'message' });
  expect(flow.reauthStep).toBe('message');
  expect(flow.expiredSession).toEqual(savedAccount);
  expect(flow.message?.actions.map((action) => action.label)).toContain('Back');
  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('reauth-redirect-1', 'cleanup');
});

test('cancelling redirect reauthentication ignores a late callback', async () => {
  const { fake, flow } = await prepareRedirectReauth();
  const deferred = Promise.withResolvers<RedirectResult>();

  fake.platform.performRedirect = vi.fn(() => deferred.promise);
  const pending = flow.performRedirect();

  await flow.cancelReauth();

  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('reauth-redirect-1', 'user-cancel');
  expect(flow.reauthStep).toBeUndefined();
  expect(flow.redirect).toBeUndefined();
  expect(flow.expiredSession).toEqual(savedAccount);
  expect(flow.snapshot.activeSession).toEqual(session);

  deferred.resolve({ result: 'callback', url: REDIRECT_CALLBACK });
  expect(await pending).toEqual({ kind: 'none' });
  expect(flow.message).toBeUndefined();
});

const LOCAL_NETWORK_REQUEST_COPY =
  'Check the server address and your connection. If your reader is on your local network, allow local network access for CalmColumn.';

const LOCAL_NETWORK_SETTINGS_COPY =
  'Check the server address and your connection. If your reader is on your local network, allow local network access for CalmColumn in settings.';

const EXPECTED_PERMISSION_REQUESTS = 2;

interface FakeAuthPlatforms {
  readonly platform: Readonly<AuthPlatform>;
  readonly local: Readonly<LocalStatePlatform>;
  readonly localNetwork: Readonly<LocalNetworkPlatform>;
}

const createLocalNetworkFake = (status: LocalNetworkPermissionStatus) => {
  const fake = createFakeAuth({ accounts: [] });

  fake.localNetwork.requestPermission = vi.fn(() => Promise.resolve(status));
  fake.localNetwork.getStatus = vi.fn(() => Promise.resolve(status));
  return fake;
};

const connectFlow = async (
  fake: Readonly<FakeAuthPlatforms>,
  draft: Readonly<ConnectionDraft> = GREADER_DRAFT,
) => {
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await flow.initialize();
  const event = await flow.submitConnect(draft);
  return { event, flow };
};

const messageActions = (flow: Readonly<AuthFlow>) =>
  flow.message?.actions.map((action) => [action.label, action.variant]);

const expectStandardRecovery = (flow: Readonly<AuthFlow>): void => {
  expect(messageActions(flow)).toEqual([
    ['Try again', 'primary'],
    ['Change server', 'ghost'],
  ]);

  expect(flow.message?.copy).toBe('Check the server address and your connection, then try again.');
};

const expectRequestRecovery = (flow: Readonly<AuthFlow>): void => {
  expect(flow.message?.title).toBe("Couldn't reach your reader");
  expect(flow.message?.copy).toBe(LOCAL_NETWORK_REQUEST_COPY);

  expect(messageActions(flow)).toEqual([
    ['Allow local network', 'primary'],
    ['Try again', 'ghost'],
    ['Change server', 'ghost'],
  ]);
};

test('requests local network permission lazily before a server connection', async () => {
  const fake = createFakeAuth({ accounts: [] });
  const calls: string[] = [];

  fake.localNetwork.requestPermission = vi.fn(() => {
    calls.push('permission');
    return Promise.resolve('requestable' as const);
  });

  fake.platform.describeConnection = vi.fn(() => {
    calls.push('describe');
    return Promise.resolve(connection);
  });

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await flow.initialize();
  expect(fake.localNetwork.requestPermission).not.toHaveBeenCalled();

  const event = await flow.submitConnect(GREADER_DRAFT);

  expect(calls).toEqual(['permission', 'describe']);
  expect(event).toEqual({ kind: 'credentials' });
});

test('FreshRSS extension connections also check local network permission', async () => {
  const fake = createLocalNetworkFake('requestable');

  const { event } = await connectFlow(fake, {
    serverAddress: SERVER_ADDRESS,
    serviceId: 'freshrss-extension',
  });

  expect(event).toEqual({ kind: 'credentials' });
  expect(fake.localNetwork.requestPermission).toHaveBeenCalledTimes(1);
});

test('denied local network permission still allows the connection attempt', async () => {
  const fake = createLocalNetworkFake('blocked');
  const { event } = await connectFlow(fake);

  expect(fake.localNetwork.requestPermission).toHaveBeenCalledTimes(1);
  expect(fake.platform.describeConnection).toHaveBeenCalledTimes(1);
  expect(event).toEqual({ kind: 'credentials' });
});

test('the local service never requests local network permission', async () => {
  const fake = createLocalAuthFake();
  const { event } = await connectFlow(fake, { serviceId: 'local' });

  expect(event).toEqual({ kind: 'credentials' });
  expect(fake.localNetwork.requestPermission).not.toHaveBeenCalled();
});

test('selecting a saved server account checks local network permission once before sign-in', async () => {
  const fake = createFakeAuth({ accounts: [signedOutAccount] });
  fake.platform.selectAccount = vi.fn(() => Promise.resolve({ result: 'signInRequired' as const }));
  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await flow.initialize();
  expect(fake.localNetwork.requestPermission).not.toHaveBeenCalled();

  const event = await flow.selectAccount(signedOutAccount);

  expect(event).toEqual({ kind: 'credentials' });
  expect(fake.localNetwork.requestPermission).toHaveBeenCalledTimes(1);
});

test('submitting credentials checks local network permission again before connecting', async () => {
  const fake = createFakeAuth({ accounts: [] });
  const calls: string[] = [];

  fake.localNetwork.requestPermission = vi.fn(() => {
    calls.push('permission');
    return Promise.resolve('requestable' as const);
  });

  fake.platform.submitCredentials = vi.fn(() => {
    calls.push('submit');
    return Promise.resolve({ session, step: 'completed' as const });
  });

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await reachCredentials(flow);
  calls.length = 0;

  const event = await flow.submitCredentials({ api_password: 'secret', username: 'maya' });

  expect(calls).toEqual(['permission', 'submit']);
  expect(event).toEqual({ kind: 'signed-in' });
});

test('ordinary DNS server hostnames get lazy permission checks and local network recovery', async () => {
  const fake = createLocalNetworkFake('requestable');

  const hostnameDraft = {
    serverAddress: 'https://rss.attilagreguss.co.uk',
    serviceId: 'freshrss-greader',
  } as const;

  fake.platform.describeConnection = vi.fn(() => Promise.reject(new AuthCallError('unreachable')));
  const { event, flow } = await connectFlow(fake, hostnameDraft);

  expect(fake.localNetwork.requestPermission).toHaveBeenCalledTimes(1);
  expect(fake.platform.describeConnection).toHaveBeenCalledWith(hostnameDraft);
  expect(event).toEqual({ kind: 'message' });
  expect(flow.message?.actions[0]?.label).toBe('Allow local network');
});

test('unreachable connection offers the local network permission recovery when requestable', async () => {
  const fake = createLocalNetworkFake('requestable');

  fake.platform.describeConnection = vi
    .fn()
    .mockRejectedValueOnce(new AuthCallError('unreachable'))
    .mockResolvedValue(connection);

  const { event, flow } = await connectFlow(fake);

  expect(event).toEqual({ kind: 'message' });
  expectRequestRecovery(flow);

  fake.localNetwork.requestPermission = vi.fn(() => Promise.resolve('granted' as const));
  const nextEvent = await flow.message?.actions[0]?.run();

  expect(nextEvent).toEqual({ kind: 'credentials' });
  expect(fake.localNetwork.requestPermission).toHaveBeenCalledTimes(EXPECTED_PERMISSION_REQUESTS);
});

test('blocked local network permission offers opening app settings after a network failure', async () => {
  const fake = createLocalNetworkFake('blocked');

  fake.platform.describeConnection = vi.fn(() =>
    Promise.reject(new AuthCallError('networkFailure')),
  );

  const { event, flow } = await connectFlow(fake);

  expect(event).toEqual({ kind: 'message' });
  expect(flow.message?.title).toBe("Couldn't reach your reader");
  expect(flow.message?.copy).toBe(LOCAL_NETWORK_SETTINGS_COPY);

  expect(messageActions(flow)).toEqual([
    ['Open settings', 'primary'],
    ['Try again', 'ghost'],
    ['Change server', 'ghost'],
  ]);

  const nextEvent = await flow.message?.actions[0]?.run();

  expect(fake.localNetwork.openSettings).toHaveBeenCalledTimes(1);
  expect(nextEvent).toEqual({ kind: 'message' });
});

test('denying the recovery prompt updates the message to the settings action when blocked', async () => {
  const fake = createLocalNetworkFake('requestable');
  fake.platform.describeConnection = vi.fn(() => Promise.reject(new AuthCallError('unreachable')));
  const { flow } = await connectFlow(fake);

  expect(flow.message?.actions[0]?.label).toBe('Allow local network');

  fake.localNetwork.requestPermission = vi.fn(() => Promise.resolve('blocked' as const));
  fake.localNetwork.getStatus = vi.fn(() => Promise.resolve('blocked' as const));
  const nextEvent = await flow.message?.actions[0]?.run();

  expect(nextEvent).toEqual({ kind: 'message' });
  expect(flow.message?.actions[0]?.label).toBe('Open settings');
});

test('revoked local network permission recovers on the next failed submit', async () => {
  const fake = createLocalNetworkFake('granted');

  fake.localNetwork.getStatus = vi.fn(() => Promise.resolve('blocked' as const));
  fake.platform.submitCredentials = vi.fn(() => Promise.reject(new AuthCallError('unreachable')));

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);

  await reachCredentials(flow);
  fake.localNetwork.requestPermission = vi.fn(() => Promise.resolve('blocked' as const));

  const event = await flow.submitCredentials({ api_password: 'secret', username: 'maya' });

  expect(fake.localNetwork.requestPermission).toHaveBeenCalledTimes(1);
  expect(event).toEqual({ kind: 'message' });
  expect(flow.message?.actions[0]?.label).toBe('Open settings');
});

test('does not offer local network recovery when permission is granted', async () => {
  const fake = createLocalNetworkFake('granted');

  fake.platform.describeConnection = vi.fn(() => Promise.reject(new AuthCallError('unreachable')));
  const { event, flow } = await connectFlow(fake);

  expect(event).toEqual({ kind: 'message' });
  expectStandardRecovery(flow);
});

test('does not offer local network recovery or checks for the local service', async () => {
  const fake = createLocalAuthFake();

  fake.platform.describeConnection = vi.fn(() => Promise.reject(new AuthCallError('unreachable')));
  const { event, flow } = await connectFlow(fake, { serviceId: 'local' });

  expect(event).toEqual({ kind: 'message' });
  expectStandardRecovery(flow);
  expect(fake.localNetwork.getStatus).not.toHaveBeenCalled();
});

test('returning after an external redirect failure shows feedback and retries', async () => {
  const failure = { connection: redirectConnection, optionId: 'freshrss-oidc' };
  const { event, fake, flow } = await createLaunchFailureFlow(failure);

  expect(event).toEqual({ kind: 'message' });
  expect(flow.redirect).toBeUndefined();
  expectSignInNotCompleted(flow);

  expect(flow.message?.actions.map((action) => action.label)).toEqual([
    'Try again',
    'Change server',
  ]);

  expect(await flow.message?.actions[0]?.run()).toEqual({ kind: 'redirect' });

  expect(fake.platform.beginAuth).toHaveBeenCalledWith(
    'freshrss:https://reader.example',
    'freshrss-oidc',
  );

  expect(flow.redirect?.attemptId).toBe('redirect-attempt-2');
});

test('returning after an external redirect failure can change server with context', async () => {
  const failure = { connection: redirectConnection, optionId: 'freshrss-oidc' };
  const { flow } = await createLaunchFailureFlow(failure, [savedAccount]);
  const event = await flow.message?.actions[1]?.run();

  expect(event).toEqual({ kind: 'connect', navigation: 'replace' });

  expect(flow.connectContext).toEqual({
    fromAccounts: true,
    serverAddress: SERVER_ADDRESS,
    serviceId: 'freshrss-extension',
  });
});

test('returning after a missing redirect attempt without cancellation returns to connect', async () => {
  const { event, flow } = await createLaunchFailureFlow({});

  expect(event).toEqual({ kind: 'message' });
  expectSignInNotCompleted(flow);
  expect(flow.message?.actions.map((action) => action.label)).toEqual(['Try again']);

  expect(await flow.message?.actions[0]?.run()).toEqual({
    kind: 'connect',
    navigation: 'replace',
  });
});

test('a runtime external redirect failure cancels waiting and shows feedback', async () => {
  const { deferred, fake, flow, pending } = await createWaitingHandoffFlow();
  fake.platform.takeRedirectFailure = redirectFailureMock({});

  const event = await flow.handleRedirectFailureEvent();

  expect({
    actions: flow.message?.actions.map((action) => action.label),
    copy: flow.message?.copy,
    event,
    redirect: flow.redirect,
    title: flow.message?.title,
  }).toEqual({
    actions: ['Try again', 'Change server'],
    copy: "You can try again whenever you're ready.",
    event: { kind: 'message' },
    redirect: undefined,
    title: "Sign-in wasn't completed",
  });

  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('redirect-attempt-1', 'cleanup');

  deferred.resolve({ result: 'callback', url: REDIRECT_CALLBACK });
  expect(await pending).toEqual({ kind: 'none' });
  expect(fake.platform.submitRedirectResult).not.toHaveBeenCalled();
});

test('in-app cancellation stays quiet and ignores later stale callbacks', async () => {
  const { fake, flow } = await createRedirectFlow();

  const cancelled = await flow.cancelRedirect('redirect-attempt-1');

  expect(cancelled).toEqual({ kind: 'connect', navigation: 'replace' });
  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('redirect-attempt-1', 'user-cancel');
  expect(flow.message).toBeUndefined();

  fake.platform.takeRedirectFailure = redirectFailureMock();
  expect(await flow.handleRedirectFailureEvent()).toBeUndefined();
  expect(flow.message).toBeUndefined();
  expect(fake.platform.takeRedirectFailure).toHaveBeenCalledWith();
});

test('a callback error while actively waiting still shows the existing error screen', async () => {
  const { fake, flow } = await createRedirectFlow();

  fake.platform.performRedirect = vi.fn(() =>
    Promise.resolve({ category: 'denied' as const, result: 'failed' as const }),
  );

  fake.platform.submitRedirectResult = vi.fn(() => Promise.reject(new AuthCallError('denied')));
  const event = await flow.performRedirect();

  expect(event).toEqual({ kind: 'message' });
  expect(flow.redirect).toBeUndefined();
  expectSignInNotCompleted(flow);
  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('redirect-attempt-1', 'cleanup');
});

test('a redirect failure is ignored when a reader is already signed in', async () => {
  const { fake, flow } = await createSignedInFlow();

  fake.platform.takeRedirectFailure = redirectFailureMock({
    connection: redirectConnection,
    optionId: 'freshrss-oidc',
  });

  expect(await flow.handleRedirectFailureEvent()).toBeUndefined();
  expect(flow.message).toBeUndefined();
  expect(flow.snapshot.activeSession).toEqual(session);
});

test('a startup redirect failure is ignored when the restored session is signed in', async () => {
  const fake = createFakeAuth({ accounts: [savedAccount], activeSession: session });

  fake.platform.takeRedirectFailure = redirectFailureMock({
    connection: redirectConnection,
    optionId: 'freshrss-oidc',
  });

  const flow = new AuthFlow(fake.platform, fake.local, fake.localNetwork);
  const event = await flow.initialize();

  expect(event).toEqual({ kind: 'signed-in' });
  expect(flow.message).toBeUndefined();
  expect(flow.snapshot.activeSession).toEqual(session);
});

test('a stale redirect failure event does not disturb a newer attempt', async () => {
  const { deferred, fake, flow, pending } = await createWaitingHandoffFlow();
  fake.platform.takeRedirectFailure = redirectFailureMock();

  expect(await flow.handleRedirectFailureEvent()).toBeUndefined();
  expect(flow.redirect?.attemptId).toBe('redirect-attempt-1');
  expect(flow.message).toBeUndefined();

  deferred.resolve({ result: 'callback', url: REDIRECT_CALLBACK });

  fake.platform.submitRedirectResult = vi.fn(() =>
    Promise.resolve({ session: redirectSession, step: 'completed' as const }),
  );

  fake.setSnapshot({ accounts: [], activeSession: redirectSession });
  expect(await pending).toEqual({ kind: 'signed-in' });
});
