// oxlint-disable eslint/max-lines -- Auth flow scenarios share one fixture set.

import { expect, test, vi } from 'vitest';
import type { AuthPlatform } from '../platform/auth-platform';
import type { LocalStatePlatform, ReaderPreferences } from '../platform/local-state-platform';
import { AuthFlow } from './auth-flow.svelte';
import { AuthCallError } from './errors';
import type {
  AuthSnapshot,
  AuthStep,
  Connection,
  CredentialField,
  SavedAccount,
  Session,
} from './types';

const EXPECTED_ATTEMPTS = 2;
const SERVER_ADDRESS = 'https://reader.example';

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
const notSupported = () => Promise.resolve({ remote: { status: 'not_supported' as const } });

const credentialStep: AuthStep = {
  attemptId: 'attempt-1',
  fields: credentialFields,
  step: 'credentials_required',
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
    selectAccount: vi.fn(() => Promise.resolve({ result: 'sign_in_required' as const })),
    signOut: vi.fn(notSupported),
    submitCredentials: vi.fn(() => Promise.resolve({ session, step: 'completed' as const })),
    validateSession: vi.fn(() => Promise.resolve(session)),
  };

  const local: LocalStatePlatform = {
    getPreferences: vi.fn(() => Promise.resolve(storedPreferences)),
    setPreference: vi.fn(() => Promise.resolve()),
  };

  return {
    local,
    platform,
    setSnapshot: (next: AuthSnapshot) => {
      current = next;
    },
  };
};

const reachCredentials = async (flow: Readonly<AuthFlow>): Promise<void> => {
  await flow.initialize();
  await flow.submitConnect(SERVER_ADDRESS);
};

const createSavedAccountFlow = async (account: SavedAccount) => {
  const fake = createFakeAuth({ accounts: [account] });
  const flow = new AuthFlow(fake.platform, fake.local);
  await flow.initialize();
  return { fake, flow };
};

const createSignedInFlow = async () => {
  const fake = createFakeAuth({ accounts: [savedAccount], activeSession: session });
  const flow = new AuthFlow(fake.platform, fake.local);
  await flow.initialize();
  return { fake, flow };
};

const createInvalidCredentialsFlow = () => {
  const fake = createFakeAuth({ accounts: [] });

  const beginAuth = vi
    .fn()
    .mockResolvedValueOnce(credentialStep)
    .mockResolvedValueOnce({
      attemptId: 'attempt-2',
      fields: credentialFields,
      step: 'credentials_required' as const,
    });

  fake.platform.beginAuth = beginAuth;

  fake.platform.submitCredentials = vi.fn(() =>
    Promise.reject(new AuthCallError('invalid_credentials')),
  );

  return { beginAuth, flow: new AuthFlow(fake.platform, fake.local) };
};

test('empty snapshot opens the connect screen', async () => {
  const fake = createFakeAuth({ accounts: [] });
  const flow = new AuthFlow(fake.platform, fake.local);

  await flow.initialize();

  expect(flow.phase).toBe('connect');
});

test('connecting probes the server and shows provider credential fields', async () => {
  const fake = createFakeAuth({ accounts: [] });
  const describeConnection = vi.fn(() => Promise.resolve(connection));
  fake.platform.describeConnection = describeConnection;
  const flow = new AuthFlow(fake.platform, fake.local);

  await reachCredentials(flow);

  expect(describeConnection).toHaveBeenCalledWith({
    serverAddress: SERVER_ADDRESS,
    serviceId: 'freshrss-greader',
  });

  expect(flow.phase).toBe('credentials');
  expect(flow.credentials?.fields).toEqual(freshrssCredentialFields);
});

test('submitting credentials saves the account and opens the empty shell', async () => {
  const fake = createFakeAuth({ accounts: [] });

  const submitCredentials = vi.fn(() => {
    fake.setSnapshot({ accounts: [savedAccount], activeSession: session });
    return Promise.resolve({ session, step: 'completed' as const });
  });

  fake.platform.submitCredentials = submitCredentials;
  const flow = new AuthFlow(fake.platform, fake.local);

  await reachCredentials(flow);
  await flow.submitCredentials({ api_password: 'secret', username: 'maya' });

  expect(submitCredentials).toHaveBeenCalledWith('attempt-1', {
    api_password: 'secret',
    username: 'maya',
  });

  expect(flow.phase).toBe('shell');
  expect(flow.snapshot).toEqual({ accounts: [savedAccount], activeSession: session });
});

test('invalid credentials stay in the form with a fresh attempt and plain error copy', async () => {
  const { beginAuth, flow } = createInvalidCredentialsFlow();

  await reachCredentials(flow);
  await flow.submitCredentials({ api_password: 'wrong', username: 'maya' });

  expect(beginAuth).toHaveBeenCalledTimes(EXPECTED_ATTEMPTS);
  expect(flow.phase).toBe('credentials');
  expect(flow.credentials?.attemptId).toBe('attempt-2');
  expect(flow.credentials?.busy).toBe(false);
  expect(flow.credentials?.initialValues).toEqual({ api_password: 'wrong', username: 'maya' });

  expect(flow.credentials?.error).toBe(
    "That username or password didn't work. Check your details and try again.",
  );
});

test('a signed-out saved account opens sign-in with its username prefilled', async () => {
  const { fake, flow } = await createSavedAccountFlow(signedOutAccount);
  const selectAccount = vi.fn(() => Promise.resolve({ result: 'sign_in_required' as const }));
  fake.platform.selectAccount = selectAccount;

  expect(flow.phase).toBe('saved-accounts');
  await flow.selectAccount(signedOutAccount);

  expect(selectAccount).toHaveBeenCalledWith(signedOutAccount.account);
  expect(flow.phase).toBe('credentials');
  expect(flow.credentials?.initialValues).toEqual({ username: 'maya' });
  expect(flow.savedAccountsBusyKey).toBeUndefined();
});

test('sign-out request waits for confirmation and cancel keeps the session', async () => {
  const { fake, flow } = await createSignedInFlow();
  flow.accountMenuOpen = true;
  flow.requestSignOut();

  expect(flow.accountMenuOpen).toBe(true);
  expect(flow.signOutConfirmOpen).toBe(true);

  flow.cancelSignOut();

  expect(flow.accountMenuOpen).toBe(true);
  expect(flow.signOutConfirmOpen).toBe(false);
  expect(fake.platform.signOut).not.toHaveBeenCalled();
  expect(flow.snapshot.activeSession).toEqual(session);
});

test('sign out keeps the account without stored access and opens saved accounts', async () => {
  const { fake, flow } = await createSignedInFlow();
  const signOut = vi.fn(notSupported);
  fake.platform.signOut = signOut;
  fake.setSnapshot({ accounts: [signedOutAccount] });

  await flow.signOut();

  expect(signOut).toHaveBeenCalledWith(session);
  expect(flow.phase).toBe('saved-accounts');
  expect(flow.snapshot).toEqual({ accounts: [signedOutAccount] });
});

test('removing the last saved account returns to the connect screen', async () => {
  const { fake, flow } = await createSavedAccountFlow(signedOutAccount);
  const forgetAccount = vi.fn(notSupported);
  fake.platform.forgetAccount = forgetAccount;
  flow.requestRemove(signedOutAccount);
  fake.setSnapshot({ accounts: [] });

  await flow.confirmRemove();

  expect(forgetAccount).toHaveBeenCalledWith(signedOutAccount.account);
  expect(flow.snapshot.accounts).toEqual([]);
  expect(flow.phase).toBe('connect');
});

test('signed-in shell loads stored show-read preferences', async () => {
  const fake = createFakeAuth(
    { accounts: [savedAccount], activeSession: session },
    { values: { 'show_read.feed': true, 'show_read.later': false } },
  );

  const flow = new AuthFlow(fake.platform, fake.local);

  await flow.initialize();

  expect(fake.local.getPreferences).toHaveBeenCalledWith();
  expect(flow.showReadByTab).toEqual({ favourites: true, feed: true, later: false });
});

test('changing show read saves it for the active account', async () => {
  const { fake, flow } = await createSignedInFlow();
  await flow.initialize();
  flow.navigate('later');

  flow.setShowRead(false);

  expect(flow.showReadByTab.later).toBe(false);

  expect(fake.local.setPreference).toHaveBeenCalledWith('show_read.later', false);
});

test('restoring history state applies shell tab and overlay stack', async () => {
  const { flow } = await createSignedInFlow();

  const restored = flow.restoreNavigation({
    connect: { fromAccounts: false, serverAddress: '' },
    overlays: ['account-menu', 'sign-out'],
    screen: 'shell',
    tab: 'later',
  });

  expect(restored).toBe(true);
  expect(flow.phase).toBe('shell');
  expect(flow.activeTab).toBe('later');
  expect(flow.accountMenuOpen).toBe(true);
  expect(flow.signOutConfirmOpen).toBe(true);
});

test('restoring shell without an active session is rejected', async () => {
  const { flow } = await createSavedAccountFlow(signedOutAccount);

  const restored = flow.restoreNavigation({
    connect: { fromAccounts: false, serverAddress: '' },
    overlays: [],
    screen: 'shell',
    tab: 'feed',
  });

  expect(restored).toBe(false);
  expect(flow.phase).toBe('saved-accounts');
});

test('restoring an earlier entry from credentials cancels the attempt', async () => {
  const fake = createFakeAuth({ accounts: [] });
  const flow = new AuthFlow(fake.platform, fake.local);

  await reachCredentials(flow);

  const restored = flow.restoreNavigation({
    connect: { fromAccounts: false, serverAddress: SERVER_ADDRESS },
    overlays: [],
    screen: 'connect',
    tab: 'feed',
  });

  expect(restored).toBe(true);
  expect(flow.phase).toBe('connect');
  expect(flow.credentials).toBeUndefined();

  expect(flow.connectContext).toEqual({
    fromAccounts: false,
    serverAddress: SERVER_ADDRESS,
  });

  expect(fake.platform.cancelAuth).toHaveBeenCalledWith('attempt-1');
});

test('restoring credentials without an active attempt is rejected', async () => {
  const { flow } = await createSignedInFlow();

  const restored = flow.restoreNavigation({
    connect: { fromAccounts: false, serverAddress: '' },
    overlays: [],
    screen: 'credentials',
    tab: 'feed',
  });

  expect(restored).toBe(false);
  expect(flow.phase).toBe('shell');
});
