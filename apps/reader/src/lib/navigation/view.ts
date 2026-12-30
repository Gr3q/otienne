import type { AuthFlow } from '../auth/auth-flow.svelte';
import type { FlowPhase } from '../auth/auth-flow-types';
import { DEFAULT_CONNECT_CONTEXT } from './state';
import type { AppNavigationView, AppOverlay, AppScreen } from './state';

const emptyConnectContext = () => ({ ...DEFAULT_CONNECT_CONTEXT });

const shellOverlays = (flow: Readonly<AuthFlow>): readonly AppOverlay[] => {
  const overlays: AppOverlay[] = [];

  if (flow.accountMenuOpen) {
    overlays.push('account-menu');
  }

  if (flow.signOutConfirmOpen) {
    overlays.push('sign-out');
  }

  return overlays;
};

const shellNavigationView = (flow: Readonly<AuthFlow>): AppNavigationView => ({
  connect: emptyConnectContext(),
  overlays: shellOverlays(flow),
  screen: 'shell',
  tab: flow.activeTab,
});

const savedAccountsNavigationView = (flow: Readonly<AuthFlow>): AppNavigationView => ({
  connect: emptyConnectContext(),
  overlays: flow.accountToRemove === undefined ? [] : ['remove-account'],
  screen: 'saved-accounts',
  tab: flow.activeTab,
});

const connectNavigationView = (flow: Readonly<AuthFlow>): AppNavigationView => ({
  connect: {
    fromAccounts: flow.connectContext.fromAccounts,
    serverAddress: flow.connectContext.serverAddress,
  },
  overlays: [],
  screen: 'connect',
  tab: flow.activeTab,
});

const defaultNavigationView = (screen: AppScreen, flow: Readonly<AuthFlow>): AppNavigationView => ({
  connect: emptyConnectContext(),
  overlays: [],
  screen,
  tab: flow.activeTab,
});

const loadedNavigationView = (
  flow: Readonly<AuthFlow>,
  phase: Exclude<FlowPhase, 'loading'>,
): AppNavigationView => {
  if (phase === 'shell') {
    return shellNavigationView(flow);
  }

  if (phase === 'saved-accounts') {
    return savedAccountsNavigationView(flow);
  }

  if (phase === 'connect') {
    return connectNavigationView(flow);
  }

  return defaultNavigationView(phase, flow);
};

const navigationViewForFlow = (flow: Readonly<AuthFlow>): AppNavigationView | undefined => {
  const { phase } = flow;

  return phase === 'loading' ? undefined : loadedNavigationView(flow, phase);
};

export { navigationViewForFlow };
