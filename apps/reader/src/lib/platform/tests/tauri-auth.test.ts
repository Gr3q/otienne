import { beforeEach, expect, test, vi } from 'vitest';
import { createTauriAuthPlatform } from '../tauri-auth';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));

const account = { connectionId: 'connection-1', userId: 'maya' };

const session = {
  connectionId: 'connection-1',
  identity: { userId: 'maya' },
  sessionRef: 'session-1',
};

beforeEach(() => {
  invoke.mockReset();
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
