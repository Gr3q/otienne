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

interface PendingRedirect {
  readonly attemptId: string;
  readonly callbackUrl?: string;
  readonly connection: Connection;
  readonly handoffUrl: string;
  readonly optionId: string;
}

interface RedirectFailure {
  readonly connection?: Connection;
  readonly optionId?: string;
}

interface AuthSnapshot {
  readonly accounts: readonly SavedAccount[];
  readonly activeSession?: Session;
}

type AuthErrorCategory =
  | 'unreachable'
  | 'networkFailure'
  | 'invalidCredentials'
  | 'cancelled'
  | 'denied'
  | 'accountUnavailable'
  | 'unauthorized'
  | 'mfaTimeout'
  | 'authOptionsChanged'
  | 'unsupported'
  | 'missingServiceExtension'
  | 'missingAuthExtension'
  | 'sessionExpired'
  | 'internal';

type AuthStep =
  | {
      readonly step: 'credentialsRequired';
      readonly attemptId: string;
      readonly fields: readonly CredentialField[];
    }
  | {
      readonly step: 'challengeRequired';
      readonly attemptId: string;
      readonly fields: readonly CredentialField[];
      readonly help?: string;
    }
  | {
      readonly step: 'redirectRequired';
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

type RedirectResult =
  | {
      readonly result: 'callback';
      readonly url: string;
    }
  | {
      readonly result: 'cancelled';
    }
  | {
      readonly result: 'failed';
      readonly category: AuthErrorCategory;
    };

type ValidationStatus = 'validated' | 'deferred';

type AccountSelection =
  | {
      readonly result: 'active';
      readonly session: Session;
      readonly validation: ValidationStatus;
    }
  | { readonly result: 'signInRequired' };

type RemoteSignOut =
  | { readonly status: 'ended' }
  | { readonly status: 'notSupported' }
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
  PendingRedirect,
  RedirectFailure,
  RedirectResult,
  RemoteSignOut,
  SavedAccount,
  Session,
  SignOutOutcome,
  UserIdentity,
  ValidationStatus,
};
