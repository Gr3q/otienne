interface AccountRef {
  readonly connectionId: string;
  readonly userId: string;
}

interface ConnectionDraft {
  readonly serviceId: string;
  readonly serverAddress?: string;
}

type AuthOptionKind = 'redirect' | 'credentials' | 'none';

interface CredentialField {
  readonly id: string;
  readonly label: string;
  readonly help?: string;
  readonly secret: boolean;
}

interface AuthOption {
  readonly id: string;
  readonly kind: AuthOptionKind;
  readonly label: string;
  readonly help?: string;
  readonly credentialFields: readonly CredentialField[];
}

interface Connection {
  readonly id: string;
  readonly serviceId: string;
  readonly backendKind: string;
  readonly displayAddress: string;
  readonly authOptions: readonly AuthOption[];
}

type CredentialValues = Readonly<Record<string, string>>;

interface UserIdentity {
  readonly userId: string;
  readonly displayName?: string;
  readonly username?: string;
  readonly avatar?: string;
}

interface Session {
  readonly sessionRef: string;
  readonly connectionId: string;
  readonly identity: UserIdentity;
}

interface SavedAccount {
  readonly account: AccountRef;
  readonly serviceId: string;
  readonly backendKind: string;
  readonly displayAddress: string;
  readonly identity: UserIdentity;
  readonly hasStoredAccess: boolean;
}

interface AuthSnapshot {
  readonly accounts: readonly SavedAccount[];
  readonly activeSession?: Session;
}

type AuthErrorCategory =
  | 'unreachable'
  | 'network_failure'
  | 'invalid_credentials'
  | 'cancelled'
  | 'denied'
  | 'account_unavailable'
  | 'unauthorized'
  | 'mfa_timeout'
  | 'auth_options_changed'
  | 'unsupported'
  | 'session_expired'
  | 'internal';

type AuthStep =
  | {
      readonly step: 'credentials_required';
      readonly attemptId: string;
      readonly fields: readonly CredentialField[];
    }
  | {
      readonly step: 'challenge_required';
      readonly attemptId: string;
      readonly fields: readonly CredentialField[];
      readonly help?: string;
    }
  | {
      readonly step: 'redirect_required';
      readonly attemptId: string;
      readonly handoffUrl: string;
    }
  | {
      readonly step: 'completed';
      readonly session: Session;
    }
  | {
      readonly step: 'cancelled';
      readonly attemptId: string;
    };

type AccountSelection =
  | { readonly result: 'active'; readonly session: Session }
  | { readonly result: 'sign_in_required' };

type RemoteSignOut =
  | { readonly status: 'ended' }
  | { readonly status: 'not_supported' }
  | { readonly status: 'failed'; readonly category: AuthErrorCategory };

interface SignOutOutcome {
  readonly remote: RemoteSignOut;
}

export type {
  AccountRef,
  AccountSelection,
  AuthErrorCategory,
  AuthOption,
  AuthOptionKind,
  AuthSnapshot,
  AuthStep,
  Connection,
  ConnectionDraft,
  CredentialField,
  CredentialValues,
  RemoteSignOut,
  SavedAccount,
  Session,
  SignOutOutcome,
  UserIdentity,
};
