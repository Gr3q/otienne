import type { Connection, CredentialField, CredentialValues, SavedAccount } from './types';

type FlowPhase = 'loading' | 'connect' | 'credentials' | 'message' | 'saved-accounts' | 'shell';

type TabDestination = 'feed' | 'later' | 'favourites';

interface ConnectContext {
  readonly fromAccounts: boolean;
  readonly serverAddress: string;
}

interface FlowContext {
  readonly backendKind: string;
  readonly connection: Connection;
  readonly optionId: string;
  readonly serverAddress: string;
  readonly account?: SavedAccount;
  readonly initialUsername?: string;
}

interface CredentialsState {
  readonly attemptId: string;
  readonly busy: boolean;
  readonly error: string | undefined;
  readonly fields: readonly CredentialField[];
  readonly help: string | undefined;
  readonly initialValues: CredentialValues;
}

interface MessageAction {
  readonly label: string;
  readonly onclick: () => void;
  readonly variant?: 'primary' | 'ghost' | 'secondary';
}

interface MessageState {
  readonly actions: readonly MessageAction[];
  readonly copy: string;
  readonly title: string;
}

interface StartAuthRequest {
  readonly backendKind: string;
  readonly serverAddress: string;
  readonly account?: SavedAccount;
  readonly initialUsername?: string;
}

interface ErrorActions {
  readonly changeServer?: () => void;
  readonly retry?: () => void;
}

export type {
  ConnectContext,
  CredentialsState,
  ErrorActions,
  FlowContext,
  FlowPhase,
  MessageAction,
  MessageState,
  StartAuthRequest,
  TabDestination,
};
