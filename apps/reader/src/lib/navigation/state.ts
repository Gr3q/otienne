import { array, boolean, int, literal, object, string } from 'zod';
import type { ConnectContext, TabDestination } from '../auth/auth-flow-types';

type AppScreen = 'connect' | 'credentials' | 'message' | 'saved-accounts' | 'shell';

type AppOverlay = 'account-menu' | 'sign-out' | 'remove-account';

interface AppNavigationView {
  readonly screen: AppScreen;
  readonly tab: TabDestination;
  readonly overlays: readonly AppOverlay[];
  readonly connect: ConnectContext;
}

interface AppPageState extends AppNavigationView {
  readonly depth: number;
  readonly parent: AppScreen | 'none';
}

const DEFAULT_CONNECT_CONTEXT: ConnectContext = {
  fromAccounts: false,
  serverAddress: '',
};

const appPageStateSchema = object({
  connect: object({
    fromAccounts: boolean(),
    serverAddress: string(),
  }).readonly(),
  depth: int().nonnegative(),
  overlays: array(literal(['account-menu', 'sign-out', 'remove-account'])).readonly(),
  parent: literal(['connect', 'credentials', 'message', 'saved-accounts', 'shell', 'none']),
  screen: literal(['connect', 'credentials', 'message', 'saved-accounts', 'shell']),
  tab: literal(['feed', 'later', 'favourites']),
}).readonly();

const ALLOWED_OVERLAYS: Readonly<Record<AppScreen, readonly (readonly AppOverlay[])[]>> = {
  connect: [[]],
  credentials: [[]],
  message: [[]],
  'saved-accounts': [[], ['remove-account']],
  shell: [[], ['account-menu'], ['account-menu', 'sign-out']],
};

const areOverlaysAllowed = (screen: AppScreen, overlays: readonly AppOverlay[]): boolean =>
  ALLOWED_OVERLAYS[screen].some(
    (allowed) =>
      allowed.length === overlays.length &&
      allowed.every((overlay, index) => overlay === overlays[index]),
  );

const parseAppPageState = (value: unknown): AppPageState | undefined => {
  const result = appPageStateSchema.safeParse(value);

  if (!result.success) {
    return undefined;
  }

  if (!areOverlaysAllowed(result.data.screen, result.data.overlays)) {
    return undefined;
  }

  return result.data;
};

const navigationViewFromPageState = (state: Readonly<AppPageState>): AppNavigationView => ({
  connect: state.connect,
  overlays: state.overlays,
  screen: state.screen,
  tab: state.tab,
});

const connectContextsEqual = (
  left: Readonly<ConnectContext>,
  right: Readonly<ConnectContext>,
): boolean =>
  left.fromAccounts === right.fromAccounts && left.serverAddress === right.serverAddress;

const overlayListsEqual = (left: readonly AppOverlay[], right: readonly AppOverlay[]): boolean =>
  left.length === right.length && left.every((overlay, index) => overlay === right[index]);

const navigationViewsEqual = (
  left: Readonly<AppNavigationView>,
  right: Readonly<AppNavigationView>,
): boolean =>
  left.screen === right.screen &&
  left.tab === right.tab &&
  overlayListsEqual(left.overlays, right.overlays) &&
  connectContextsEqual(left.connect, right.connect);

export {
  DEFAULT_CONNECT_CONTEXT,
  navigationViewFromPageState,
  navigationViewsEqual,
  parseAppPageState,
};

export type { AppNavigationView, AppOverlay, AppPageState, AppScreen };
