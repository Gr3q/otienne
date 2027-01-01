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
} from '../tauri-auth-codec';

const jsonNull: unknown = JSON.parse('null');

const rawIdentity = {
  avatar: jsonNull,
  displayName: 'Maya',
  userId: 'user-1',
  username: jsonNull,
};

const rawSession = {
  connectionId: 'connection-1',
  identity: rawIdentity,
  sessionRef: 'session-1',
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
  authOptions: [
    {
      credentialFields: [rawCredentialField],
      help: 'Use the API password from your profile.',
      id: 'credentials',
      kind: 'credentials',
      label: 'Sign in',
    },
    {
      credentialFields: [],
      help: jsonNull,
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
  account: { connectionId: 'connection-1', userId: 'user-1' },
  backendKind: 'greader',
  displayAddress: 'reader.example',
  hasStoredAccess: true,
  identity: rawIdentity,
  serviceId: 'freshrss-greader',
};

const parsedAccount = {
  account: { connectionId: 'connection-1', userId: 'user-1' },
  backendKind: 'greader',
  displayAddress: 'reader.example',
  hasStoredAccess: true,
  identity: parsedIdentity,
  serviceId: 'freshrss-greader',
};

test('parseConnection maps camelCase auth options and omits absent help', () => {
  expect(parseConnection(rawConnection)).toStrictEqual(expectedConnection);

  expect(() =>
    parseConnection({
      auth_options: rawConnection.authOptions,
      backend_kind: 'greader',
      display_address: 'reader.example',
      id: 'connection-1',
      service_id: 'freshrss-greader',
    }),
  ).toThrow(ZodError);
});

test('parseSession maps camelCase identity and omits absent optional fields', () => {
  expect(parseSession(rawSession)).toStrictEqual(parsedSession);
});

test('parseAuthStep maps credential and challenge steps', () => {
  expect(
    parseAuthStep({
      attemptId: 'attempt-1',
      fields: [rawCredentialField],
      step: 'credentialsRequired',
    }),
  ).toStrictEqual({
    attemptId: 'attempt-1',
    fields: [parsedCredentialField],
    step: 'credentialsRequired',
  });

  expect(
    parseAuthStep({
      attemptId: 'attempt-1',
      fields: [rawCredentialField],
      help: jsonNull,
      step: 'challengeRequired',
    }),
  ).toStrictEqual({
    attemptId: 'attempt-1',
    fields: [parsedCredentialField],
    step: 'challengeRequired',
  });
});

test('parseAuthStep maps redirect, completed, and cancelled steps', () => {
  expect(
    parseAuthStep({
      attemptId: 'attempt-1',
      handoff: { url: 'https://reader.example/login' },
      step: 'redirectRequired',
    }),
  ).toStrictEqual({
    attemptId: 'attempt-1',
    handoffUrl: 'https://reader.example/login',
    step: 'redirectRequired',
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
      attemptId: 'attempt-1',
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
      attemptId: 'attempt-1',
      fields: [{ id: 'api_password', label: 'API password', secret: 'yes' }],
      step: 'credentialsRequired',
    }),
  ).toThrow(ZodError);
});

test('parseSnapshot maps saved accounts and handles active session presence', () => {
  expect(
    parseSnapshot({
      accounts: [rawAccount],
      activeSession: jsonNull,
    }),
  ).toStrictEqual({
    accounts: [parsedAccount],
  });

  expect(
    parseSnapshot({
      accounts: [],
      activeSession: rawSession,
    }),
  ).toStrictEqual({
    accounts: [],
    activeSession: parsedSession,
  });
});

test('parseAccountSelection maps both selection results and validation states', () => {
  for (const validation of ['validated', 'deferred']) {
    expect(
      parseAccountSelection({
        result: 'active',
        session: rawSession,
        validation,
      }),
    ).toStrictEqual({
      result: 'active',
      session: parsedSession,
      validation,
    });
  }

  expect(parseAccountSelection({ result: 'signInRequired' })).toStrictEqual({
    result: 'signInRequired',
  });

  expect(() =>
    parseAccountSelection({
      result: 'active',
      session: rawSession,
      validation: 'unknown',
    }),
  ).toThrow(ZodError);
});

test('parseSignOutOutcome maps remote results and validates categories', () => {
  expect(parseSignOutOutcome({ remote: { status: 'ended' } })).toStrictEqual({
    remote: { status: 'ended' },
  });

  expect(parseSignOutOutcome({ remote: { status: 'notSupported' } })).toStrictEqual({
    remote: { status: 'notSupported' },
  });

  expect(
    parseSignOutOutcome({
      remote: { category: 'networkFailure', status: 'failed' },
    }),
  ).toStrictEqual({
    remote: { category: 'networkFailure', status: 'failed' },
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
