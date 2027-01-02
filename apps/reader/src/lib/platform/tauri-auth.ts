import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { toAuthCallError } from '../auth/errors';
import type {
  AccountRef,
  ConnectionDraft,
  CredentialValues,
  RedirectResult,
  Session,
} from '../auth/types';
import type { AuthPlatform } from './auth-platform';
import {
  parseAccountSelection,
  parseAuthStep,
  parseConnection,
  parsePendingRedirect,
  parseRedirectFailure,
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

const REDIRECT_FAILURE_EVENT = 'auth://redirect-failure';

const parseOptional =
  <Parsed>(parse: (value: unknown) => Parsed): ((value: unknown) => Parsed | undefined) =>
  (value) =>
    value === null || value === undefined ? undefined : parse(value);

const noopCleanup = (): void => {};

const subscribeToRedirectFailure = async (handler: () => void): Promise<() => void> => {
  try {
    return await listen(REDIRECT_FAILURE_EVENT, () => {
      handler();
    });
  } catch {
    return noopCleanup;
  }
};

const createTauriAuthPlatform = (): AuthPlatform => ({
  beginAuth: (connectionId: string, optionId: string) =>
    call(() => invoke<unknown>('auth_begin', { connectionId, optionId }), parseAuthStep),
  cancelAuth: (attemptId: string, source) =>
    call(
      () =>
        invoke<unknown>('auth_cancel', {
          attemptId,
          userCancelled: source === 'user-cancel',
        }),
      parseAuthStep,
    ),
  describeConnection: (draft: Readonly<ConnectionDraft>) =>
    call(
      () => invoke<unknown>('auth_describe_connection', toRawConnectionDraft(draft)),
      parseConnection,
    ),
  forgetAccount: (account: Readonly<AccountRef>) =>
    call(() => invoke<unknown>('auth_forget_account', { account }), parseSignOutOutcome),
  getPendingRedirect: () =>
    call(() => invoke<unknown>('auth_pending_redirect'), parseOptional(parsePendingRedirect)),
  getSnapshot: () => call(() => invoke<unknown>('auth_get_snapshot'), parseSnapshot),
  listenForRedirectFailure: subscribeToRedirectFailure,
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
  takeRedirectFailure: () =>
    call(() => invoke<unknown>('auth_take_redirect_failure'), parseOptional(parseRedirectFailure)),
  validateSession: (session: Readonly<Session>) =>
    call(() => invoke<unknown>('auth_validate_session', { session }), parseSession),
  waitForRedirect: (attemptId: string) =>
    call(() => invoke<unknown>('auth_wait_redirect', { attemptId }), parseRedirectResult),
});

export { createTauriAuthPlatform };
