import { navigationViewsEqual } from './state';
import type { AppNavigationView, AppOverlay, AppPageState } from './state';

type HistoryAction =
  | { readonly type: 'none' }
  | { readonly type: 'push'; readonly state: AppPageState }
  | { readonly type: 'replace'; readonly state: AppPageState }
  | { readonly type: 'back'; readonly steps: number }
  | { readonly type: 'reset'; readonly state: AppPageState };

const pushState = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): AppPageState => ({
  ...target,
  depth: current.depth + 1,
  parent: current.screen,
});

const replaceState = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): AppPageState => ({
  ...target,
  depth: current.depth,
  parent: current.parent,
});

const resetState = (target: Readonly<AppNavigationView>): AppPageState => ({
  ...target,
  depth: 0,
  parent: 'none',
});

const isOverlayPrefix = (prefix: readonly AppOverlay[], list: readonly AppOverlay[]): boolean =>
  prefix.length <= list.length && prefix.every((overlay, index) => overlay === list[index]);

const overlayListsEqual = (left: readonly AppOverlay[], right: readonly AppOverlay[]): boolean =>
  left.length === right.length && left.every((overlay, index) => overlay === right[index]);

const planOverlayChange = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): HistoryAction => {
  if (
    target.overlays.length > current.overlays.length &&
    isOverlayPrefix(current.overlays, target.overlays)
  ) {
    return { state: pushState(current, target), type: 'push' };
  }

  if (
    target.overlays.length < current.overlays.length &&
    isOverlayPrefix(target.overlays, current.overlays)
  ) {
    const steps = current.overlays.length - target.overlays.length;

    if (current.depth >= steps) {
      return { steps, type: 'back' };
    }

    return { state: replaceState(current, target), type: 'replace' };
  }

  if (overlayListsEqual(current.overlays, target.overlays)) {
    return { type: 'none' };
  }

  return { state: replaceState(current, target), type: 'replace' };
};

const planShellTabChange = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): HistoryAction => {
  if (target.tab === 'feed') {
    if (current.tab !== 'feed' && current.depth > 0 && current.parent === 'shell') {
      return { steps: 1, type: 'back' };
    }

    return { state: replaceState(current, target), type: 'replace' };
  }

  if (current.tab === 'feed') {
    return { state: pushState(current, target), type: 'push' };
  }

  return { state: replaceState(current, target), type: 'replace' };
};

const connectContextsEqual = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): boolean =>
  current.connect.fromAccounts === target.connect.fromAccounts &&
  current.connect.serverAddress === target.connect.serverAddress;

const planSameScreen = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): HistoryAction => {
  if (current.screen === 'shell' && current.tab !== target.tab) {
    return current.overlays.length === 0 && target.overlays.length === 0
      ? planShellTabChange(current, target)
      : { state: replaceState(current, target), type: 'replace' };
  }

  if (current.screen === 'shell' || current.screen === 'saved-accounts') {
    return planOverlayChange(current, target);
  }

  if (current.screen === 'connect') {
    return connectContextsEqual(current, target)
      ? { type: 'none' }
      : { state: replaceState(current, target), type: 'replace' };
  }

  return { type: 'none' };
};

const planToSavedAccounts = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): HistoryAction => {
  if (current.screen === 'shell') {
    const fromAccountMenu = current.overlays.length === 1 && current.overlays[0] === 'account-menu';

    return fromAccountMenu
      ? { state: replaceState(current, target), type: 'replace' }
      : { state: resetState(target), type: 'reset' };
  }

  if (current.parent === 'saved-accounts' && current.depth > 0) {
    return { steps: 1, type: 'back' };
  }

  return { state: resetState(target), type: 'reset' };
};

const planToConnect = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): HistoryAction => {
  if (current.screen === 'shell') {
    return { state: resetState(target), type: 'reset' };
  }

  if (current.screen === 'credentials' || current.screen === 'message') {
    if (current.parent === 'connect' && current.depth > 0) {
      return { steps: 1, type: 'back' };
    }

    return { state: replaceState(current, target), type: 'replace' };
  }

  if (current.screen === 'saved-accounts') {
    return { state: pushState(current, target), type: 'push' };
  }

  return { state: replaceState(current, target), type: 'replace' };
};

const planToCredentials = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): HistoryAction => {
  if (current.screen === 'message') {
    return { state: replaceState(current, target), type: 'replace' };
  }

  if (current.screen === 'credentials') {
    return { type: 'none' };
  }

  return { state: pushState(current, target), type: 'push' };
};

const planToMessage = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): HistoryAction => {
  if (current.screen === 'shell') {
    return { state: resetState(target), type: 'reset' };
  }

  if (current.screen === 'connect') {
    return { state: pushState(current, target), type: 'push' };
  }

  return { state: replaceState(current, target), type: 'replace' };
};

const planScreenChange = (
  current: Readonly<AppPageState>,
  target: Readonly<AppNavigationView>,
): HistoryAction => {
  if (target.screen === 'shell') {
    return { state: resetState(target), type: 'reset' };
  }

  if (target.screen === 'saved-accounts') {
    return planToSavedAccounts(current, target);
  }

  if (target.screen === 'connect') {
    return planToConnect(current, target);
  }

  if (target.screen === 'credentials') {
    return planToCredentials(current, target);
  }

  return planToMessage(current, target);
};

const planHistoryTransition = (
  current: Readonly<AppPageState> | undefined,
  target: Readonly<AppNavigationView>,
): HistoryAction => {
  if (current === undefined) {
    return { state: resetState(target), type: 'reset' };
  }

  if (navigationViewsEqual(current, target)) {
    return { type: 'none' };
  }

  if (current.screen !== target.screen) {
    return planScreenChange(current, target);
  }

  return planSameScreen(current, target);
};

export { planHistoryTransition };
export type { HistoryAction };
