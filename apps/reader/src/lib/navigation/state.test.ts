import { expect, test } from 'vitest';
import { parseAppPageState } from './state';

const validState = {
  connect: { fromAccounts: false, serverAddress: '' },
  depth: 0,
  overlays: [],
  parent: 'none',
  screen: 'shell',
  tab: 'feed',
};

test('parseAppPageState accepts valid navigation state', () => {
  expect(parseAppPageState(validState)).toStrictEqual(validState);

  expect(
    parseAppPageState({
      ...validState,
      overlays: ['account-menu', 'sign-out'],
      screen: 'shell',
    })?.overlays,
  ).toEqual(['account-menu', 'sign-out']);
});

test('parseAppPageState rejects malformed or inconsistent state', () => {
  expect(parseAppPageState({})).toBeUndefined();

  expect(
    parseAppPageState({
      ...validState,
      overlays: ['sign-out', 'account-menu'],
    }),
  ).toBeUndefined();

  expect(
    parseAppPageState({
      ...validState,
      overlays: ['remove-account'],
      screen: 'connect',
    }),
  ).toBeUndefined();

  expect(
    parseAppPageState({
      ...validState,
      depth: -1,
    }),
  ).toBeUndefined();
});
