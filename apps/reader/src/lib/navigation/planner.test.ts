import { expect, test } from 'vitest';
import { planHistoryTransition } from './planner';
import type { AppNavigationView, AppPageState } from './state';

const connectContext = { fromAccounts: false, serverAddress: '' };

const view = (
  screen: AppNavigationView['screen'],
  overrides: Partial<AppNavigationView> = {},
): AppNavigationView => ({
  connect: connectContext,
  overlays: [],
  screen,
  tab: 'feed',
  ...overrides,
});

const state = (
  screen: AppNavigationView['screen'],
  overrides: Partial<AppPageState> = {},
): AppPageState => ({
  ...view(screen),
  depth: 0,
  parent: 'none',
  ...overrides,
});

const shellFeed = state('shell');

test('the first state becomes a depth-zero root entry', () => {
  expect(planHistoryTransition(undefined, view('shell'))).toStrictEqual({
    state: { ...shellFeed },
    type: 'reset',
  });
});

test('non-Feed tabs return to Feed on back', () => {
  const later = planHistoryTransition(shellFeed, view('shell', { tab: 'later' }));

  expect(later).toStrictEqual({
    state: { ...shellFeed, depth: 1, parent: 'shell', tab: 'later' },
    type: 'push',
  });

  const laterState = later.type === 'push' ? later.state : shellFeed;

  expect(planHistoryTransition(laterState, view('shell', { tab: 'favourites' }))).toStrictEqual({
    state: { ...laterState, tab: 'favourites' },
    type: 'replace',
  });

  expect(planHistoryTransition(laterState, view('shell'))).toStrictEqual({
    steps: 1,
    type: 'back',
  });
});

test('account sheet and sign-out dialog push and pop as a stack', () => {
  const menu = planHistoryTransition(shellFeed, view('shell', { overlays: ['account-menu'] }));

  expect(menu.type).toBe('push');

  const menuState = menu.type === 'push' ? menu.state : shellFeed;

  const signOut = planHistoryTransition(
    menuState,
    view('shell', { overlays: ['account-menu', 'sign-out'] }),
  );

  expect(signOut.type).toBe('push');

  const signOutState = signOut.type === 'push' ? signOut.state : menuState;

  expect(
    planHistoryTransition(signOutState, view('shell', { overlays: ['account-menu'] })),
  ).toStrictEqual({
    steps: 1,
    type: 'back',
  });

  expect(planHistoryTransition(menuState, view('shell'))).toStrictEqual({
    steps: 1,
    type: 'back',
  });
});

test('switch account replaces the sheet entry while sign-out resets to root', () => {
  const menuState = state('shell', { depth: 1, overlays: ['account-menu'], parent: 'shell' });

  expect(planHistoryTransition(menuState, view('saved-accounts', { tab: 'later' }))).toStrictEqual({
    state: {
      ...view('saved-accounts', { tab: 'later' }),
      depth: 1,
      parent: 'shell',
    },
    type: 'replace',
  });

  const signOutState = state('shell', {
    depth: 2,
    overlays: ['account-menu', 'sign-out'],
    parent: 'shell',
  });

  expect(planHistoryTransition(signOutState, view('saved-accounts'))).toStrictEqual({
    state: { ...view('saved-accounts'), depth: 0, parent: 'none' },
    type: 'reset',
  });
});

test('auth screens push forward and return to their previous screen', () => {
  const saved = state('saved-accounts');

  expect(planHistoryTransition(saved, view('connect'))).toStrictEqual({
    state: { ...view('connect'), depth: 1, parent: 'saved-accounts' },
    type: 'push',
  });

  const connect = state('connect', { depth: 1, parent: 'saved-accounts' });

  expect(planHistoryTransition(connect, view('credentials'))).toStrictEqual({
    state: { ...view('credentials'), depth: 2, parent: 'connect' },
    type: 'push',
  });

  const credentials = state('credentials', { depth: 2, parent: 'connect' });

  expect(planHistoryTransition(credentials, view('connect'))).toStrictEqual({
    steps: 1,
    type: 'back',
  });
});

test('credential errors replace the form while retry and change server preserve flow', () => {
  const credentials = state('credentials', { depth: 2, parent: 'connect' });

  expect(planHistoryTransition(credentials, view('message'))).toStrictEqual({
    state: { ...view('message'), depth: 2, parent: 'connect' },
    type: 'replace',
  });

  const message = state('message', { depth: 2, parent: 'connect' });

  expect(planHistoryTransition(message, view('connect'))).toStrictEqual({
    steps: 1,
    type: 'back',
  });

  expect(planHistoryTransition(message, view('credentials'))).toStrictEqual({
    state: { ...view('credentials'), depth: 2, parent: 'connect' },
    type: 'replace',
  });
});

test('connect errors push over Connect while successful auth resets to root shell', () => {
  const connect = state('connect');

  expect(planHistoryTransition(connect, view('message'))).toStrictEqual({
    state: { ...view('message'), depth: 1, parent: 'connect' },
    type: 'push',
  });

  expect(planHistoryTransition(state('credentials'), view('shell'))).toStrictEqual({
    state: { ...shellFeed, depth: 0, parent: 'none' },
    type: 'reset',
  });
});

test('remove account dialog pushes and confirm returns to a clean root', () => {
  const saved = state('saved-accounts');

  const dialog = planHistoryTransition(
    saved,
    view('saved-accounts', { overlays: ['remove-account'] }),
  );

  expect(dialog.type).toBe('push');

  const dialogState = dialog.type === 'push' ? dialog.state : saved;

  expect(planHistoryTransition(dialogState, view('saved-accounts'))).toStrictEqual({
    steps: 1,
    type: 'back',
  });

  expect(planHistoryTransition(dialogState, view('shell'))).toStrictEqual({
    state: { ...shellFeed, depth: 0, parent: 'none' },
    type: 'reset',
  });
});
