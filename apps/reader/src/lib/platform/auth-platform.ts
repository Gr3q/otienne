import type {
  AccountRef,
  AccountSelection,
  AuthSnapshot,
  AuthStep,
  Connection,
  ConnectionDraft,
  CredentialValues,
  Session,
  SignOutOutcome,
} from '../auth/types';

interface AuthPlatform {
  getSnapshot: () => Promise<AuthSnapshot>;
  describeConnection: (draft: ConnectionDraft) => Promise<Connection>;
  beginAuth: (connectionId: string, optionId: string) => Promise<AuthStep>;
  submitCredentials: (attemptId: string, values: CredentialValues) => Promise<AuthStep>;
  cancelAuth: (attemptId: string) => Promise<AuthStep>;
  selectAccount: (account: AccountRef) => Promise<AccountSelection>;
  validateSession: (session: Session) => Promise<Session>;
  signOut: (session: Session) => Promise<SignOutOutcome>;
  forgetAccount: (account: AccountRef) => Promise<SignOutOutcome>;
}

export type { AuthPlatform };
