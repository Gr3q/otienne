// oxlint-disable eslint/max-lines -- Auth platform wire tests share command fixtures.

import { beforeEach, expect, test, vi } from 'vitest';
import { parsePendingRedirect, parseRedirectFailure } from '../tauri-auth-codec';
import { createTauriAuthPlatform } from '../tauri-auth';

const { invoke, listen } = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen }));

const jsonNull: unknown = JSON.parse('null');
const noop = (): void => {};
const account = { connectionId: 'connection-1', userId: 'maya' };

const session = {
  connectionId: 'connection-1',
  identity: { userId: 'maya' },
  sessionRef: 'session-1',
};

beforeEach(() => {
  invoke.mockReset();
  listen.mockReset();
});

test('sends camelCase account arguments', async () => {
  const platform = createTauriAuthPlatform();

  invoke.mockResolvedValueOnce({ result: 'signInRequired' });
  await platform.selectAccount(account);
  expect(invoke).toHaveBeenLastCalledWith('auth_select_account', { account });

  invoke.mockResolvedValueOnce({ remote: { status: 'ended' } });
  await platform.forgetAccount(account);
  expect(invoke).toHaveBeenLastCalledWith('auth_forget_account', { account });
});

test('sends camelCase session arguments', async () => {
  const platform = createTauriAuthPlatform();

  invoke.mockResolvedValueOnce({ remote: { status: 'ended' } });
  await platform.signOut(session);
  expect(invoke).toHaveBeenLastCalledWith('auth_sign_out', { session });

  invoke.mockResolvedValueOnce(session);
  await platform.validateSession(session);
  expect(invoke).toHaveBeenLastCalledWith('auth_validate_session', { session });
});

test('sends camelCase connection draft arguments', async () => {
  const platform = createTauriAuthPlatform();

  invoke.mockResolvedValueOnce({
    authOptions: [],
    backendKind: 'greader',
    displayAddress: 'https://reader.example',
    id: 'connection-1',
    serviceId: 'freshrss-greader',
  });

  await platform.describeConnection({
    serverAddress: 'https://reader.example',
    serviceId: 'freshrss-greader',
  });

  expect(invoke).toHaveBeenLastCalledWith('auth_describe_connection', {
    serverAddress: 'https://reader.example',
    serviceId: 'freshrss-greader',
  });
});

test('loads a pending redirect attempt for restart recovery', async () => {
  const platform = createTauriAuthPlatform();

  invoke.mockResolvedValueOnce(JSON.parse('null'));
  expect(await platform.getPendingRedirect?.()).toBeUndefined();
  expect(invoke).toHaveBeenLastCalledWith('auth_pending_redirect');

  const pending = {
    attemptId: 'attempt-1',
    callbackUrl: 'dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1',
    connection: {
      authOptions: [],
      backendKind: 'freshrss',
      displayAddress: 'https://reader.example',
      id: 'freshrss:https://reader.example',
      serviceId: 'freshrss-extension',
    },
    handoffUrl: 'https://idp.example/authorize?state=state-1',
    optionId: 'freshrss-oidc',
  };

  invoke.mockResolvedValueOnce(pending);
  expect(await platform.getPendingRedirect?.()).toEqual(pending);
});

test('opens the pending handoff URL without waiting for a callback', async () => {
  const platform = createTauriAuthPlatform();

  invoke.mockResolvedValueOnce(JSON.parse('null'));

  await expect(
    platform.openRedirect('attempt-1', 'https://idp.example/authorize?state=state-1'),
  ).resolves.toBeUndefined();

  expect(invoke).toHaveBeenLastCalledWith('auth_open_redirect', {
    attemptId: 'attempt-1',
    url: 'https://idp.example/authorize?state=state-1',
  });

  invoke.mockRejectedValueOnce({ category: 'unreachable' });

  await expect(
    platform.openRedirect('attempt-1', 'https://idp.example/authorize?state=state-1'),
  ).rejects.toMatchObject({ category: 'unreachable' });
});

test('runs redirect handoff and submits its callback outcome', async () => {
  const platform = createTauriAuthPlatform();

  invoke.mockResolvedValueOnce({
    result: 'callback',
    url: 'dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1',
  });

  const redirect = await platform.performRedirect(
    'attempt-1',
    'https://idp.example/authorize?state=state-1',
  );

  expect(invoke).toHaveBeenLastCalledWith('auth_redirect_handoff', {
    attemptId: 'attempt-1',
    url: 'https://idp.example/authorize?state=state-1',
  });

  expect(redirect).toEqual({
    result: 'callback',
    url: 'dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1',
  });

  invoke.mockResolvedValueOnce({ attemptId: 'attempt-1', step: 'cancelled' });

  await platform.submitRedirectResult('attempt-1', redirect);

  expect(invoke).toHaveBeenLastCalledWith('auth_submit_redirect_result', {
    attemptId: 'attempt-1',
    result: redirect,
  });
});

test('waits for a resumed redirect without reopening the browser', async () => {
  const platform = createTauriAuthPlatform();

  invoke.mockResolvedValueOnce({
    result: 'callback',
    url: 'dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1',
  });

  const redirect = await platform.waitForRedirect('attempt-1');

  expect(invoke).toHaveBeenLastCalledWith('auth_wait_redirect', {
    attemptId: 'attempt-1',
  });

  expect(redirect).toEqual({
    result: 'callback',
    url: 'dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1',
  });
});

test('preserves selection validation status', async () => {
  const platform = createTauriAuthPlatform();

  const rawSession = {
    connectionId: 'connection-1',
    identity: { userId: 'maya' },
    sessionRef: 'session-1',
  };

  invoke.mockResolvedValueOnce({
    result: 'active',
    session: rawSession,
    validation: 'deferred',
  });

  const selection = await platform.selectAccount(account);

  expect(selection).toEqual({
    result: 'active',
    session: rawSession,
    validation: 'deferred',
  });
});

test('parsePendingRedirect maps connection, handoff, and callback details', () => {
  expect(
    parsePendingRedirect({
      attemptId: 'attempt-1',
      callbackUrl: 'dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1',
      connection: {
        authOptions: [],
        backendKind: 'freshrss',
        displayAddress: 'https://reader.example',
        id: 'freshrss:https://reader.example',
        serviceId: 'freshrss-extension',
      },
      handoffUrl: 'https://idp.example/authorize?state=state-1',
      optionId: 'freshrss-oidc',
    }),
  ).toStrictEqual({
    attemptId: 'attempt-1',
    callbackUrl: 'dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1',
    connection: {
      authOptions: [],
      backendKind: 'freshrss',
      displayAddress: 'https://reader.example',
      id: 'freshrss:https://reader.example',
      serviceId: 'freshrss-extension',
    },
    handoffUrl: 'https://idp.example/authorize?state=state-1',
    optionId: 'freshrss-oidc',
  });
});

test('parsePendingRedirect omits an absent callback URL and requires a handoff URL', () => {
  const parsed = parsePendingRedirect({
    attemptId: 'attempt-1',
    connection: {
      authOptions: [],
      backendKind: 'freshrss',
      displayAddress: 'https://reader.example',
      id: 'freshrss:https://reader.example',
      serviceId: 'freshrss-extension',
    },
    handoffUrl: 'https://idp.example/authorize?state=state-1',
    optionId: 'freshrss-oidc',
  });

  expect(parsed).toStrictEqual({
    attemptId: 'attempt-1',
    connection: {
      authOptions: [],
      backendKind: 'freshrss',
      displayAddress: 'https://reader.example',
      id: 'freshrss:https://reader.example',
      serviceId: 'freshrss-extension',
    },
    handoffUrl: 'https://idp.example/authorize?state=state-1',
    optionId: 'freshrss-oidc',
  });

  expect('callbackUrl' in parsed).toBe(false);

  expect(() =>
    parsePendingRedirect({
      attemptId: 'attempt-1',
      connection: {
        authOptions: [],
        backendKind: 'freshrss',
        displayAddress: 'https://reader.example',
        id: 'freshrss:https://reader.example',
        serviceId: 'freshrss-extension',
      },
      optionId: 'freshrss-oidc',
    }),
  ).toThrow();
});

test('cancels redirect attempts with a marker only for explicit in-app cancellation', async () => {
  const platform = createTauriAuthPlatform();

  invoke.mockResolvedValueOnce({ attemptId: 'attempt-1', step: 'cancelled' });
  await platform.cancelAuth('attempt-1', 'user-cancel');

  expect(invoke).toHaveBeenLastCalledWith('auth_cancel', {
    attemptId: 'attempt-1',
    userCancelled: true,
  });

  invoke.mockResolvedValueOnce({ attemptId: 'attempt-1', step: 'cancelled' });
  await platform.cancelAuth('attempt-1', 'cleanup');

  expect(invoke).toHaveBeenLastCalledWith('auth_cancel', {
    attemptId: 'attempt-1',
    userCancelled: false,
  });
});

test('loads an external redirect failure with its retry context', async () => {
  const platform = createTauriAuthPlatform();

  invoke.mockResolvedValueOnce(JSON.parse('null'));
  expect(await platform.takeRedirectFailure?.()).toBeUndefined();
  expect(invoke).toHaveBeenLastCalledWith('auth_take_redirect_failure');

  const failure = {
    connection: {
      authOptions: [],
      backendKind: 'freshrss',
      displayAddress: 'https://reader.example',
      id: 'freshrss:https://reader.example',
      serviceId: 'freshrss-extension',
    },
    optionId: 'freshrss-oidc',
  };

  invoke.mockResolvedValueOnce(failure);
  expect(await platform.takeRedirectFailure?.()).toEqual(failure);
});

test('parses an external redirect failure without attempt context', () => {
  expect(parseRedirectFailure({})).toStrictEqual({});
  expect(parseRedirectFailure({ connection: jsonNull, optionId: jsonNull })).toStrictEqual({});

  expect(
    parseRedirectFailure({
      connection: {
        authOptions: [],
        backendKind: 'freshrss',
        displayAddress: 'https://reader.example',
        id: 'freshrss:https://reader.example',
        serviceId: 'freshrss-extension',
      },
      optionId: 'freshrss-oidc',
    }),
  ).toStrictEqual({
    connection: {
      authOptions: [],
      backendKind: 'freshrss',
      displayAddress: 'https://reader.example',
      id: 'freshrss:https://reader.example',
      serviceId: 'freshrss-extension',
    },
    optionId: 'freshrss-oidc',
  });
});

test('registers for runtime redirect failures and forwards the event', async () => {
  const platform = createTauriAuthPlatform();
  let called = false;

  const handler = vi.fn(() => {
    called = true;
  });

  let registered: () => void = noop;

  listen.mockImplementationOnce((_event: string, callback: () => void) => {
    registered = callback;

    return Promise.resolve();
  });

  await platform.listenForRedirectFailure?.(handler);
  expect(listen).toHaveBeenCalledWith('auth://redirect-failure', expect.any(Function));
  registered();
  expect(called).toBe(true);
});

test('cleans up runtime redirect failure listeners', async () => {
  const platform = createTauriAuthPlatform();
  const unlisten = vi.fn();

  listen.mockResolvedValueOnce(unlisten);

  const cleanup = await platform.listenForRedirectFailure?.(() => {});

  cleanup?.();
  expect(unlisten).toHaveBeenCalledOnce();
});

test('returns a no-op cleanup when runtime redirect listener registration fails', async () => {
  const platform = createTauriAuthPlatform();
  listen.mockRejectedValueOnce(new Error('unsupported'));

  const cleanup = await platform.listenForRedirectFailure?.(noop);

  expect(cleanup).toBeTypeOf('function');
  cleanup?.();
});
