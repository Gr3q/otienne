import { expect, test } from 'vitest';
import { resolveScreenMotion } from '../screen-motion';

const baseNavigation = {
  delta: undefined,
  fromPath: '/connect',
  shallow: false,
  toPath: '/credentials',
  type: 'goto' as const,
};

test('skips transitions for shallow, same-screen, and unresolved navigations', () => {
  expect(resolveScreenMotion({ ...baseNavigation, shallow: true }, 'push')).toBe('none');

  expect(resolveScreenMotion({ ...baseNavigation, fromPath: '/', toPath: '/' }, 'push')).toBe(
    'none',
  );

  expect(resolveScreenMotion({ ...baseNavigation, toPath: undefined }, 'push')).toBe('none');
});

test('uses the requested motion for pushed and replaced routes', () => {
  expect(resolveScreenMotion(baseNavigation, 'push')).toBe('push');
  expect(resolveScreenMotion(baseNavigation, 'crossfade')).toBe('crossfade');
  expect(resolveScreenMotion(baseNavigation)).toBe('crossfade');
});

test('reverses slides for history back and slides forward for forward traversal', () => {
  expect(
    resolveScreenMotion({
      ...baseNavigation,
      delta: -1,
      fromPath: '/redirect',
      toPath: '/connect',
      type: 'popstate',
    }),
  ).toBe('back');

  expect(
    resolveScreenMotion({
      ...baseNavigation,
      delta: 1,
      fromPath: '/connect',
      toPath: '/redirect',
      type: 'popstate',
    }),
  ).toBe('push');
});

test('crossfades changes between reader tabs', () => {
  expect(
    resolveScreenMotion({
      ...baseNavigation,
      delta: -1,
      fromPath: '/',
      toPath: '/later',
      type: 'popstate',
    }),
  ).toBe('crossfade');

  expect(
    resolveScreenMotion({
      ...baseNavigation,
      fromPath: '/later',
      toPath: '/favourites',
      type: 'goto',
    }),
  ).toBe('crossfade');
});

test('treats link and form navigations as forward pushes', () => {
  expect(resolveScreenMotion({ ...baseNavigation, type: 'link' })).toBe('push');
  expect(resolveScreenMotion({ ...baseNavigation, type: 'form' })).toBe('push');
});
