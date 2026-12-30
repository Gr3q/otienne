import { expect, test } from 'vitest';
import { ZodError } from 'zod';
import {
  parseAccountSelection,
  parseAuthStep,
  parseConnection,
  parseSession,
  parseSignOutOutcome,
  parseSnapshot,
  toRawConnectionDraft,
} from './tauri-auth-codec';

const jsonNull: unknown = JSON.parse('null');

const rawIdentity = {
  avatar: jsonNull,
  display_name: 'Maya',
  user_id: 'user-1',
  username: jsonNull,
};

const rawSession = {
  connection_id: 'connection-1',
  identity: rawIdentity,
  session_ref: 'session-1',
};

const rawCredentialField = {
  help: jsonNull,
  id: 'api_password',
  label: 'API password',
  secret: true,
};

const parsedIdentity = {
  displayName: 'Maya',
  userId: 'user-1',
};

const parsedSession = {
  connectionId: 'connection-1',
  identity: parsedIdentity,
  sessionRef: 'session-1',
};

const parsedCredentialField = {
  id: 'api_password',
  label: 'API password',
  secret: true,
};

const rawConnection = {
  auth_options: [
    {
      credential_fields: [rawCredentialField],
      help: 'Use the API password from your profile.',
      id: 'credentials',
      kind: 'credentials',
      label: 'Sign in',
    },
    {
      credential_fields: [],
      help: jsonNull,
      id: 'none',
      kind: 'none',
      label: 'Continue',
    },
  ],
  backend_kind: 'greader',
  display_address: 'reader.example',
  id: 'connection-1',
  service_id: 'freshrss-greader',
};

const expectedConnection = {
  authOptions: [
    {
      credentialFields: [parsedCredentialField],
      help: 'Use the API password from your profile.',
      id: 'credentials',
      kind: 'credentials',
      label: 'Sign in',
    },
    {
      credentialFields: [],
      id: 'none',
      kind: 'none',
      label: 'Continue',
    },
  ],
  backendKind: 'greader',
  displayAddress: 'reader.example',
  id: 'connection-1',
  serviceId: 'freshrss-greader',
};

const rawAccount = {
  account: { connection_id: 'connection-1', user_id: 'user-1' },
  backend_kind: 'greader',
  display_address: 'reader.example',
  has_stored_access: true,
  identity: rawIdentity,
  service_id: 'freshrss-greader',
};

const parsedAccount = {
  account: { connectionId: 'connection-1', userId: 'user-1' },
  backendKind: 'greader',
  displayAddress: 'reader.example',
  hasStoredAccess: true,
  identity: parsedIdentity,
  serviceId: 'freshrss-greader',
};

test('parseConnection maps auth options and omits absent help', () => {
  expect(parseConnection(rawConnection)).toStrictEqual(expectedConnection);
});

test('parseSession maps identity and omits absent optional fields', () => {
  expect(parseSession(rawSession)).toStrictEqual(parsedSession);
});

test('parseAuthStep maps credential and challenge steps', () => {
  expect(
    parseAuthStep({
      attempt_id: 'attempt-1',
      fields: [rawCredentialField],
      step: 'credentials_required',
    }),
  ).toStrictEqual({
    attemptId: 'attempt-1',
    fields: [parsedCredentialField],
    step: 'credentials_required',
  });

  expect(
    parseAuthStep({
      attempt_id: 'attempt-1',
      fields: [rawCredentialField],
      help: jsonNull,
      step: 'challenge_required',
    }),
  ).toStrictEqual({
    attemptId: 'attempt-1',
    fields: [parsedCredentialField],
    step: 'challenge_required',
  });
});

test('parseAuthStep maps redirect, completed, and cancelled steps', () => {
  expect(
    parseAuthStep({
      attempt_id: 'attempt-1',
      handoff: { url: 'https://reader.example/login' },
      step: 'redirect_required',
    }),
  ).toStrictEqual({
    attemptId: 'attempt-1',
    handoffUrl: 'https://reader.example/login',
    step: 'redirect_required',
  });

  expect(
    parseAuthStep({
      session: rawSession,
      step: 'completed',
    }),
  ).toStrictEqual({
    session: parsedSession,
    step: 'completed',
  });

  expect(
    parseAuthStep({
      attempt_id: 'attempt-1',
      step: 'cancelled',
    }),
  ).toStrictEqual({
    attemptId: 'attempt-1',
    step: 'cancelled',
  });
});

test('parseAuthStep rejects malformed steps with a validation error', () => {
  expect(() => parseAuthStep({ step: 'unknown' })).toThrow(ZodError);

  expect(() =>
    parseAuthStep({
      attempt_id: 'attempt-1',
      fields: [{ id: 'api_password', label: 'API password', secret: 'yes' }],
      step: 'credentials_required',
    }),
  ).toThrow(ZodError);
});

test('parseSnapshot maps saved accounts and handles active session presence', () => {
  expect(
    parseSnapshot({
      accounts: [rawAccount],
      active_session: jsonNull,
    }),
  ).toStrictEqual({
    accounts: [parsedAccount],
  });

  expect(
    parseSnapshot({
      accounts: [],
      active_session: rawSession,
    }),
  ).toStrictEqual({
    accounts: [],
    activeSession: parsedSession,
  });
});

test('parseAccountSelection maps both selection results', () => {
  expect(
    parseAccountSelection({
      result: 'active',
      session: rawSession,
    }),
  ).toStrictEqual({
    result: 'active',
    session: parsedSession,
  });

  expect(parseAccountSelection({ result: 'sign_in_required' })).toStrictEqual({
    result: 'sign_in_required',
  });
});

test('parseSignOutOutcome maps remote results and validates categories', () => {
  expect(parseSignOutOutcome({ remote: { status: 'ended' } })).toStrictEqual({
    remote: { status: 'ended' },
  });

  expect(parseSignOutOutcome({ remote: { status: 'not_supported' } })).toStrictEqual({
    remote: { status: 'not_supported' },
  });

  expect(
    parseSignOutOutcome({
      remote: { category: 'network_failure', status: 'failed' },
    }),
  ).toStrictEqual({
    remote: { category: 'network_failure', status: 'failed' },
  });

  expect(() =>
    parseSignOutOutcome({
      remote: { category: 'not_a_category', status: 'failed' },
    }),
  ).toThrow(ZodError);
});

test('keeps an absent server address absent for backends without a server', () => {
  expect(toRawConnectionDraft({ serviceId: 'local' })).toEqual({ serviceId: 'local' });

  expect(
    toRawConnectionDraft({
      serverAddress: 'https://reader.example',
      serviceId: 'freshrss-greader',
    }),
  ).toEqual({
    serverAddress: 'https://reader.example',
    serviceId: 'freshrss-greader',
  });
});
