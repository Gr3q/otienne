import { expect, test } from 'vitest';
import { pageStateDepth, pageStateOverlay, parseAppPageState } from '../state';

test('parses page depth and overlay state', () => {
  expect(parseAppPageState({ depth: 2, overlay: 'account-menu' })).toEqual({
    depth: 2,
    overlay: 'account-menu',
  });
});

test('defaults missing page state to depth zero without an overlay', () => {
  expect(parseAppPageState({})).toEqual({ depth: 0 });
  expect(pageStateDepth({})).toBe(0);
  expect(pageStateOverlay({})).toBeUndefined();
});

test('rejects malformed page state', () => {
  expect(parseAppPageState({ depth: -1 })).toBeUndefined();
  expect(parseAppPageState({ overlay: 'unknown' })).toBeUndefined();
  expect(pageStateDepth(['not', 'state'])).toBe(0);
  expect(pageStateOverlay({ overlay: 'sign-out' })).toBe('sign-out');
});
