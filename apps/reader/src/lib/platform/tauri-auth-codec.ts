import { AuthCallError, isAuthErrorCategory } from '../auth/errors';
import type {
  AccountRef,
  AccountSelection,
  AuthOption,
  AuthOptionKind,
  AuthSnapshot,
  AuthStep,
  Connection,
  CredentialField,
  RemoteSignOut,
  SavedAccount,
  Session,
  SignOutOutcome,
  UserIdentity,
} from '../auth/types';

type JsonRecord = Readonly<Record<string, unknown>>;

const isRecord = (value: unknown): value is JsonRecord =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

const requireRecord = (value: unknown): JsonRecord => {
  if (!isRecord(value)) {
    throw new AuthCallError('internal');
  }

  return value;
};

const readString = (record: JsonRecord, key: string): string => {
  const value = record[key];

  if (typeof value !== 'string') {
    throw new AuthCallError('internal');
  }

  return value;
};

const readOptionalString = (record: JsonRecord, key: string): string | undefined => {
  const value = record[key];

  if (value === undefined || value === null) {
    return undefined;
  }

  if (typeof value !== 'string') {
    throw new AuthCallError('internal');
  }

  return value;
};

const readBoolean = (record: JsonRecord, key: string): boolean => {
  const value = record[key];

  if (typeof value !== 'boolean') {
    throw new AuthCallError('internal');
  }

  return value;
};

const readArray = (record: JsonRecord, key: string): readonly unknown[] => {
  const value = record[key];

  if (!Array.isArray(value)) {
    throw new AuthCallError('internal');
  }

  return value;
};

const parseArray = <Item>(
  record: JsonRecord,
  key: string,
  parse: (value: unknown) => Item,
): readonly Item[] => readArray(record, key).map((entry) => parse(entry));

const parseCredentialField = (value: unknown): CredentialField => {
  const record = requireRecord(value);
  const help = readOptionalString(record, 'help');

  return {
    ...(help === undefined ? {} : { help }),
    id: readString(record, 'id'),
    label: readString(record, 'label'),
    secret: readBoolean(record, 'secret'),
  };
};

const parseAuthOptionKind = (value: unknown): AuthOptionKind => {
  switch (value) {
    case 'redirect':
    case 'credentials':
    case 'none': {
      return value;
    }
    default: {
      throw new AuthCallError('internal');
    }
  }
};

const parseAuthOption = (value: unknown): AuthOption => {
  const record = requireRecord(value);
  const help = readOptionalString(record, 'help');

  return {
    credentialFields: parseArray(record, 'credential_fields', parseCredentialField),
    ...(help === undefined ? {} : { help }),
    id: readString(record, 'id'),
    kind: parseAuthOptionKind(record.kind),
    label: readString(record, 'label'),
  };
};

const parseConnection = (value: unknown): Connection => {
  const record = requireRecord(value);

  return {
    authOptions: parseArray(record, 'auth_options', parseAuthOption),
    backendKind: readString(record, 'backend_kind'),
    displayAddress: readString(record, 'display_address'),
    id: readString(record, 'id'),
    serviceId: readString(record, 'service_id'),
  };
};

const parseUserIdentity = (value: unknown): UserIdentity => {
  const record = requireRecord(value);
  const avatar = readOptionalString(record, 'avatar');
  const displayName = readOptionalString(record, 'display_name');
  const username = readOptionalString(record, 'username');

  return {
    ...(avatar === undefined ? {} : { avatar }),
    ...(displayName === undefined ? {} : { displayName }),
    userId: readString(record, 'user_id'),
    ...(username === undefined ? {} : { username }),
  };
};

const parseSession = (value: unknown): Session => {
  const record = requireRecord(value);

  return {
    connectionId: readString(record, 'connection_id'),
    identity: parseUserIdentity(record.identity),
    sessionRef: readString(record, 'session_ref'),
  };
};

const parseAccountRef = (value: unknown): AccountRef => {
  const record = requireRecord(value);

  return {
    connectionId: readString(record, 'connection_id'),
    userId: readString(record, 'user_id'),
  };
};

const parseChallengeStep = (record: JsonRecord, step: 'challenge_required'): AuthStep => {
  const help = readOptionalString(record, 'help');

  return {
    attemptId: readString(record, 'attempt_id'),
    fields: parseArray(record, 'fields', parseCredentialField),
    ...(help === undefined ? {} : { help }),
    step,
  };
};

const parseRedirectStep = (record: JsonRecord, step: 'redirect_required'): AuthStep => {
  const handoff = requireRecord(record.handoff);

  return {
    attemptId: readString(record, 'attempt_id'),
    handoffUrl: readString(handoff, 'url'),
    step,
  };
};

const parseAuthStep = (value: unknown): AuthStep => {
  const record = requireRecord(value);
  const step = readString(record, 'step');

  switch (step) {
    case 'credentials_required': {
      return {
        attemptId: readString(record, 'attempt_id'),
        fields: parseArray(record, 'fields', parseCredentialField),
        step,
      };
    }
    case 'challenge_required': {
      return parseChallengeStep(record, step);
    }
    case 'redirect_required': {
      return parseRedirectStep(record, step);
    }
    case 'completed': {
      return { session: parseSession(record.session), step };
    }
    case 'cancelled': {
      return { attemptId: readString(record, 'attempt_id'), step };
    }
    default: {
      throw new AuthCallError('internal');
    }
  }
};

const parseSavedAccount = (value: unknown): SavedAccount => {
  const record = requireRecord(value);

  return {
    account: parseAccountRef(record.account),
    backendKind: readString(record, 'backend_kind'),
    displayAddress: readString(record, 'display_address'),
    hasStoredAccess: readBoolean(record, 'has_stored_access'),
    identity: parseUserIdentity(record.identity),
    serviceId: readString(record, 'service_id'),
  };
};

const parseSnapshot = (value: unknown): AuthSnapshot => {
  const record = requireRecord(value);
  const rawSession = record.active_session;

  const activeSession =
    rawSession === undefined || rawSession === null ? undefined : parseSession(rawSession);

  return {
    accounts: parseArray(record, 'accounts', parseSavedAccount),
    ...(activeSession === undefined ? {} : { activeSession }),
  };
};

const parseAccountSelection = (value: unknown): AccountSelection => {
  const record = requireRecord(value);
  const result = readString(record, 'result');

  switch (result) {
    case 'active': {
      return { result, session: parseSession(record.session) };
    }
    case 'sign_in_required': {
      return { result };
    }
    default: {
      throw new AuthCallError('internal');
    }
  }
};

const parseRemoteSignOut = (value: unknown): RemoteSignOut => {
  const record = requireRecord(value);
  const status = readString(record, 'status');

  switch (status) {
    case 'ended':
    case 'not_supported': {
      return { status };
    }
    case 'failed': {
      const { category } = record;

      if (!isAuthErrorCategory(category)) {
        throw new AuthCallError('internal');
      }

      return { category, status };
    }
    default: {
      throw new AuthCallError('internal');
    }
  }
};

const parseSignOutOutcome = (value: unknown): SignOutOutcome => {
  const record = requireRecord(value);

  return { remote: parseRemoteSignOut(record.remote) };
};

export {
  parseAccountSelection,
  parseAuthStep,
  parseConnection,
  parseSession,
  parseSignOutOutcome,
  parseSnapshot,
};
