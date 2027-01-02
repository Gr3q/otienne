import type {
  Connection,
  CredentialField,
  CredentialValues,
  SavedAccount,
  ValidationStatus,
} from './types';

type TabDestination = 'feed' | 'later' | 'favourites';

type ReauthStep = 'connect' | 'credentials' | 'message' | 'redirect';

type AuthEvent =
  | { readonly kind: 'none' }
  | { readonly kind: 'credentials' }
  | { readonly kind: 'redirect' }
  | { readonly kind: 'message' }
  | { readonly kind: 'signed-in'; readonly validation?: ValidationStatus }
  | { readonly kind: 'accounts'; readonly navigation: 'back' | 'reset' }
  | { readonly kind: 'connect'; readonly navigation: 'back' | 'replace' | 'reset' }
  | { readonly kind: 'signed-out'; readonly destination: 'accounts' | 'connect' }
  | { readonly kind: 'shell' };

interface ConnectContext {
  readonly fromAccounts: boolean;
  readonly serverAddress?: string;
  readonly serviceId?: string;
}

interface FlowContext {
  readonly connection: Connection;
  readonly optionId: string;
  readonly serverAddress?: string;
  readonly serviceId: string;
  readonly account?: SavedAccount;
  readonly initialUsername?: string;
  readonly resumedAfterRestart?: boolean;
}

interface CredentialsState {
  readonly attemptId: string;
  readonly busy: boolean;
  readonly error: string | undefined;
  readonly fields: readonly CredentialField[];
  readonly help: string | undefined;
  readonly initialValues: CredentialValues;
}

interface RedirectState {
  readonly attemptId: string;
  readonly handoffUrl: string;
  readonly callbackUrl?: string;
  readonly waitOnly: boolean;
}

interface MessageAction {
  readonly label: string;
  readonly run: () => Promise<AuthEvent>;
  readonly variant?: 'primary' | 'ghost' | 'secondary';
}

interface MessageState {
  readonly actions: readonly MessageAction[];
  readonly copy: string;
  readonly title: string;
}

interface StartAuthRequest {
  readonly serverAddress?: string;
  readonly serviceId: string;
  readonly account?: SavedAccount;
  readonly initialUsername?: string;
  readonly resumedAfterRestart?: boolean;
}

interface ErrorActions {
  readonly changeServer?: () => Promise<AuthEvent>;
  readonly retry?: () => Promise<AuthEvent>;
  readonly serviceId?: string;
}

export type {
  AuthEvent,
  ConnectContext,
  CredentialsState,
  ErrorActions,
  FlowContext,
  MessageAction,
  MessageState,
  ReauthStep,
  RedirectState,
  StartAuthRequest,
  TabDestination,
};
