import { invoke } from '@tauri-apps/api/core';
import { toAuthCallError } from '../auth/errors';
import type {
  AccountRef,
  ConnectionDraft,
  CredentialValues,
  Session,
  UserIdentity,
} from '../auth/types';
import type { AuthPlatform } from './auth-platform';
import {
  parseAccountSelection,
  parseAuthStep,
  parseConnection,
  parseSession,
  parseSignOutOutcome,
  parseSnapshot,
} from './tauri-auth-codec';

const toRawAccountRef = (account: AccountRef) => ({
  connection_id: account.connectionId,
  user_id: account.userId,
});

const toRawIdentity = (identity: UserIdentity) => ({
  ...(identity.avatar === undefined ? {} : { avatar: identity.avatar }),
  ...(identity.displayName === undefined ? {} : { display_name: identity.displayName }),
  user_id: identity.userId,
  ...(identity.username === undefined ? {} : { username: identity.username }),
});

const toRawSession = (session: Session) => ({
  connection_id: session.connectionId,
  identity: toRawIdentity(session.identity),
  session_ref: session.sessionRef,
});

const call = async <Parsed>(
  operation: () => Promise<unknown>,
  parse: (value: unknown) => Parsed,
): Promise<Parsed> => {
  try {
    return parse(await operation());
  } catch (error) {
    throw toAuthCallError(error);
  }
};

const createTauriAuthPlatform = (): AuthPlatform => ({
  beginAuth: (connectionId: string, optionId: string) =>
    call(() => invoke<unknown>('auth_begin', { connectionId, optionId }), parseAuthStep),
  cancelAuth: (attemptId: string) =>
    call(() => invoke<unknown>('auth_cancel', { attemptId }), parseAuthStep),
  describeConnection: (draft: Readonly<ConnectionDraft>) =>
    call(
      () =>
        invoke<unknown>('auth_describe_connection', {
          backendKind: draft.backendKind,
          serverAddress: draft.serverAddress ?? '',
        }),
      parseConnection,
    ),
  forgetAccount: (account: Readonly<AccountRef>) =>
    call(
      () => invoke<unknown>('auth_forget_account', { account: toRawAccountRef(account) }),
      parseSignOutOutcome,
    ),
  getSnapshot: () => call(() => invoke<unknown>('auth_get_snapshot'), parseSnapshot),
  selectAccount: (account: Readonly<AccountRef>) =>
    call(
      () => invoke<unknown>('auth_select_account', { account: toRawAccountRef(account) }),
      parseAccountSelection,
    ),
  signOut: (session: Readonly<Session>) =>
    call(
      () => invoke<unknown>('auth_sign_out', { session: toRawSession(session) }),
      parseSignOutOutcome,
    ),
  submitCredentials: (attemptId: string, values: Readonly<CredentialValues>) =>
    call(() => invoke<unknown>('auth_submit_credentials', { attemptId, values }), parseAuthStep),
  validateSession: (session: Readonly<Session>) =>
    call(
      () => invoke<unknown>('auth_validate_session', { session: toRawSession(session) }),
      parseSession,
    ),
});

export { createTauriAuthPlatform };
