import { invoke } from '@tauri-apps/api/core';
import { toAuthCallError } from '../auth/errors';
import type {
  AccountRef,
  ConnectionDraft,
  CredentialValues,
  PendingRedirect,
  RedirectResult,
  Session,
} from '../auth/types';
import type { AuthPlatform } from './auth-platform';
import {
  parseAccountSelection,
  parseAuthStep,
  parseConnection,
  parsePendingRedirect,
  parseRedirectResult,
  parseSession,
  parseSignOutOutcome,
  parseSnapshot,
  toRawConnectionDraft,
} from './tauri-auth-codec';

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

const callVoid = async (operation: () => Promise<unknown>): Promise<void> => {
  try {
    await operation();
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
      () => invoke<unknown>('auth_describe_connection', toRawConnectionDraft(draft)),
      parseConnection,
    ),
  forgetAccount: (account: Readonly<AccountRef>) =>
    call(() => invoke<unknown>('auth_forget_account', { account }), parseSignOutOutcome),
  getPendingRedirect: async (): Promise<PendingRedirect | undefined> => {
    try {
      const raw = await invoke<unknown>('auth_pending_redirect');
      return raw === null || raw === undefined ? undefined : parsePendingRedirect(raw);
    } catch (error) {
      throw toAuthCallError(error);
    }
  },
  getSnapshot: () => call(() => invoke<unknown>('auth_get_snapshot'), parseSnapshot),
  openRedirect: (attemptId: string, handoffUrl: string) =>
    callVoid(() => invoke<unknown>('auth_open_redirect', { attemptId, url: handoffUrl })),
  performRedirect: (attemptId: string, handoffUrl: string) =>
    call(
      () => invoke<unknown>('auth_redirect_handoff', { attemptId, url: handoffUrl }),
      parseRedirectResult,
    ),
  selectAccount: (account: Readonly<AccountRef>) =>
    call(() => invoke<unknown>('auth_select_account', { account }), parseAccountSelection),
  signOut: (session: Readonly<Session>) =>
    call(() => invoke<unknown>('auth_sign_out', { session }), parseSignOutOutcome),
  submitCredentials: (attemptId: string, values: Readonly<CredentialValues>) =>
    call(() => invoke<unknown>('auth_submit_credentials', { attemptId, values }), parseAuthStep),
  submitRedirectResult: (attemptId: string, result: Readonly<RedirectResult>) =>
    call(
      () => invoke<unknown>('auth_submit_redirect_result', { attemptId, result }),
      parseAuthStep,
    ),
  validateSession: (session: Readonly<Session>) =>
    call(() => invoke<unknown>('auth_validate_session', { session }), parseSession),
  waitForRedirect: (attemptId: string) =>
    call(() => invoke<unknown>('auth_wait_redirect', { attemptId }), parseRedirectResult),
});

export { createTauriAuthPlatform };
