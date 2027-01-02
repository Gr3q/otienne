import { expect, test } from 'vitest';
import { planAuthNavigation, planInitialAuthNavigation } from '../auth-navigation';
import { AUTH_PATHS, READER_TAB_PATHS } from '../routes';

test('auth screens push forward and replace the current failure screen', () => {
  expect(planAuthNavigation({ kind: 'credentials' }, AUTH_PATHS.connect)).toEqual({
    path: AUTH_PATHS.credentials,
    type: 'push',
  });

  expect(planAuthNavigation({ kind: 'message' }, AUTH_PATHS.connect)).toEqual({
    path: AUTH_PATHS.message,
    type: 'push',
  });

  expect(planAuthNavigation({ kind: 'redirect' }, AUTH_PATHS.connect)).toEqual({
    path: AUTH_PATHS.redirect,
    type: 'push',
  });

  expect(planAuthNavigation({ kind: 'redirect' }, AUTH_PATHS.accounts)).toEqual({
    path: AUTH_PATHS.redirect,
    type: 'push',
  });

  expect(planAuthNavigation({ kind: 'redirect' }, AUTH_PATHS.message)).toEqual({
    path: AUTH_PATHS.redirect,
    type: 'replace',
  });

  expect(planAuthNavigation({ kind: 'message' }, AUTH_PATHS.credentials)).toEqual({
    path: AUTH_PATHS.message,
    type: 'replace',
  });

  expect(planAuthNavigation({ kind: 'message' }, AUTH_PATHS.redirect)).toEqual({
    path: AUTH_PATHS.message,
    type: 'replace',
  });

  expect(planAuthNavigation({ kind: 'credentials' }, AUTH_PATHS.message)).toEqual({
    path: AUTH_PATHS.credentials,
    type: 'replace',
  });
});

test('sign-in, sign-out, and account changes reset to one root entry', () => {
  expect(planAuthNavigation({ kind: 'signed-in' }, AUTH_PATHS.redirect)).toEqual({
    path: READER_TAB_PATHS.feed,
    type: 'reset',
  });

  expect(planAuthNavigation({ kind: 'signed-in' }, AUTH_PATHS.credentials)).toEqual({
    path: READER_TAB_PATHS.feed,
    type: 'reset',
  });

  expect(planAuthNavigation({ kind: 'signed-in' }, AUTH_PATHS.accounts)).toEqual({
    path: READER_TAB_PATHS.feed,
    type: 'reset',
  });

  expect(planAuthNavigation({ kind: 'signed-in' }, AUTH_PATHS.connect)).toEqual({
    path: READER_TAB_PATHS.feed,
    type: 'reset',
  });

  expect(
    planAuthNavigation({ destination: 'accounts', kind: 'signed-out' }, READER_TAB_PATHS.later),
  ).toEqual({
    path: AUTH_PATHS.accounts,
    type: 'reset',
  });

  expect(
    planAuthNavigation({ destination: 'connect', kind: 'signed-out' }, READER_TAB_PATHS.feed),
  ).toEqual({
    path: AUTH_PATHS.connect,
    type: 'reset',
  });

  expect(
    planAuthNavigation({ kind: 'accounts', navigation: 'reset' }, AUTH_PATHS.credentials),
  ).toEqual({
    path: AUTH_PATHS.accounts,
    type: 'reset',
  });

  expect(planAuthNavigation({ kind: 'connect', navigation: 'reset' }, AUTH_PATHS.connect)).toEqual({
    path: AUTH_PATHS.connect,
    type: 'reset',
  });
});

test('server-change and cancellation transitions return or replace as needed', () => {
  expect(planAuthNavigation({ kind: 'connect', navigation: 'back' }, AUTH_PATHS.message)).toEqual({
    steps: 1,
    type: 'back',
  });

  expect(
    planAuthNavigation({ kind: 'connect', navigation: 'replace' }, AUTH_PATHS.message),
  ).toEqual({
    path: AUTH_PATHS.connect,
    type: 'replace',
  });

  expect(
    planAuthNavigation({ kind: 'accounts', navigation: 'back' }, AUTH_PATHS.credentials),
  ).toEqual({
    steps: 1,
    type: 'back',
  });
});

test('failed sign-out from a reader tab resets to the message screen', () => {
  expect(planAuthNavigation({ kind: 'message' }, READER_TAB_PATHS.feed)).toEqual({
    path: AUTH_PATHS.message,
    type: 'reset',
  });
});

test('initial auth state routes to the matching landing screen', () => {
  expect(planInitialAuthNavigation({ kind: 'signed-in' }, READER_TAB_PATHS.feed)).toEqual({
    type: 'none',
  });

  expect(
    planInitialAuthNavigation({ kind: 'accounts', navigation: 'reset' }, READER_TAB_PATHS.feed),
  ).toEqual({
    path: AUTH_PATHS.accounts,
    type: 'replace',
  });

  expect(
    planInitialAuthNavigation({ kind: 'connect', navigation: 'reset' }, READER_TAB_PATHS.later),
  ).toEqual({
    path: AUTH_PATHS.connect,
    type: 'replace',
  });

  expect(
    planInitialAuthNavigation({ kind: 'connect', navigation: 'reset' }, AUTH_PATHS.connect),
  ).toEqual({ type: 'none' });

  expect(planInitialAuthNavigation({ kind: 'message' }, READER_TAB_PATHS.feed)).toEqual({
    path: AUTH_PATHS.message,
    type: 'replace',
  });

  expect(planInitialAuthNavigation({ kind: 'redirect' }, AUTH_PATHS.redirect)).toEqual({
    type: 'none',
  });

  expect(planInitialAuthNavigation({ kind: 'redirect' }, AUTH_PATHS.connect)).toEqual({
    path: AUTH_PATHS.redirect,
    type: 'push',
  });

  expect(planInitialAuthNavigation({ kind: 'redirect' }, AUTH_PATHS.accounts)).toEqual({
    path: AUTH_PATHS.redirect,
    type: 'push',
  });

  expect(planInitialAuthNavigation({ kind: 'redirect' }, READER_TAB_PATHS.feed)).toEqual({
    path: AUTH_PATHS.redirect,
    type: 'replace',
  });
});
