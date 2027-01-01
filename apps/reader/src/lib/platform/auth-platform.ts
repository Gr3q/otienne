import type {
  AccountRef,
  AccountSelection,
  AuthSnapshot,
  AuthStep,
  Connection,
  ConnectionDraft,
  CredentialValues,
  PendingRedirect,
  RedirectResult,
  Session,
  SignOutOutcome,
} from '../auth/types';

interface AuthPlatform {
  getPendingRedirect?: () => Promise<PendingRedirect | undefined>;
  getSnapshot: () => Promise<AuthSnapshot>;
  describeConnection: (draft: ConnectionDraft) => Promise<Connection>;
  beginAuth: (connectionId: string, optionId: string) => Promise<AuthStep>;
  submitCredentials: (attemptId: string, values: CredentialValues) => Promise<AuthStep>;
  openRedirect: (attemptId: string, handoffUrl: string) => Promise<void>;
  performRedirect: (attemptId: string, handoffUrl: string) => Promise<RedirectResult>;
  waitForRedirect: (attemptId: string) => Promise<RedirectResult>;
  submitRedirectResult: (attemptId: string, result: RedirectResult) => Promise<AuthStep>;
  cancelAuth: (attemptId: string) => Promise<AuthStep>;
  selectAccount: (account: AccountRef) => Promise<AccountSelection>;
  validateSession: (session: Session) => Promise<Session>;
  signOut: (session: Session) => Promise<SignOutOutcome>;
  forgetAccount: (account: AccountRef) => Promise<SignOutOutcome>;
}

export type { AuthPlatform };
