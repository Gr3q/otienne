// oxlint-disable typescript/prefer-readonly-parameter-types -- SvelteKit navigation types include mutable DOM events.
import type { NavigationTarget, OnNavigate } from '$app/navigation';
import { beforeEach, expect, test, vi } from 'vitest';
import {
  applyNavigationTransition,
  pushRoute,
  replaceRoute,
  resetHistoryTo,
} from '../app-navigation';

interface FakeViewTransition {
  readonly finished: Promise<void>;
  readonly updateCallbackDone: Promise<void>;
}

const BACK_DELTA = -1;
const FORWARD_DELTA = 1;
const EXPECTED_TRANSITIONS = 2;
const noop = (): void => {};

const { goto } = vi.hoisted(() => ({ goto: vi.fn() }));

vi.mock('$app/navigation', () => ({ goto }));

vi.mock('$app/state', () => ({
  page: {
    state: { depth: 0 },
    url: new URL('http://localhost/'),
  },
}));

const target = (path: string): NavigationTarget => ({
  params: {},
  route: { id: '/(app)/(tabs)' },
  // oxlint-disable-next-line eslint/id-length -- NavigationTarget scroll coordinates are named x and y.
  scroll: { x: 0, y: 0 },
  url: new URL(`http://localhost${path}`),
});

const gotoNavigation = (from: string, to: string): OnNavigate => ({
  complete: Promise.resolve(),
  from: target(from),
  shallow: false,
  to: target(to),
  type: 'goto',
  willUnload: false,
});

const popstateNavigation = (from: string, to: string, delta: number): OnNavigate => ({
  complete: Promise.resolve(),
  delta,
  event: new PopStateEvent('popstate'),
  from: target(from),
  shallow: false,
  to: target(to),
  type: 'popstate',
  willUnload: false,
});

const flushUpdates = (): Promise<void> =>
  new Promise((resolve) => {
    setTimeout(() => {
      resolve();
    }, 0);
  });

const runNavigation = async (navigation: Readonly<OnNavigate>): Promise<void> => {
  const transition = applyNavigationTransition(navigation);

  if (transition !== undefined) {
    await transition;
  }
};

const installViewTransition = (
  onStart?: () => void,
): { readonly start: ReturnType<typeof vi.fn>; readonly finish: () => void } => {
  let finishLatest = noop;

  const start = vi.fn((callback: () => Promise<void>): FakeViewTransition => {
    onStart?.();
    const update = Promise.resolve().then(callback);
    let resolveFinished = noop;

    const finished = new Promise<void>((resolve) => {
      resolveFinished = resolve;
    });

    finishLatest = resolveFinished;

    return { finished, updateCallbackDone: update };
  });

  Object.defineProperty(document, 'startViewTransition', {
    configurable: true,
    value: start,
  });

  return {
    finish: () => {
      finishLatest();
    },
    start,
  };
};

beforeEach(() => {
  goto.mockReset();
  goto.mockImplementation(() => Promise.resolve());
  Reflect.deleteProperty(document, 'startViewTransition');
  delete document.documentElement.dataset.screenTransition;
});

test('resets history directly when view transitions are unavailable', async () => {
  await resetHistoryTo('/');

  expect(goto).toHaveBeenCalledWith('/', { replace: true, state: { depth: 0 } });
});

test('runs every history reset inside a view transition so intermediate routes are not painted', async () => {
  const observed: { motion: string | undefined } = { motion: '' };

  const { start } = installViewTransition(() => {
    observed.motion = document.documentElement.dataset.screenTransition;
  });

  await resetHistoryTo('/');

  expect(start).toHaveBeenCalledOnce();
  expect(observed.motion).toBe('crossfade');
  expect(goto).toHaveBeenCalledOnce();
  expect(goto).toHaveBeenCalledWith('/', { replace: true, state: { depth: 0 } });
});

test('requests the push and crossfade motion for pushed and replaced routes', async () => {
  const motions: (string | undefined)[] = [];
  const { start } = installViewTransition();

  goto.mockImplementation((path: string) => {
    const from = path === '/credentials' ? '/' : '/credentials';
    const transition = applyNavigationTransition(gotoNavigation(from, path));
    motions.push(document.documentElement.dataset.screenTransition);

    return Promise.resolve(transition);
  });

  await pushRoute('/credentials');
  await flushUpdates();
  await replaceRoute('/');

  expect(start).toHaveBeenCalledTimes(EXPECTED_TRANSITIONS);
  expect(motions).toEqual(['push', 'crossfade']);
});

test('uses reverse and forward slides for history traversal', async () => {
  const motions: (string | undefined)[] = [];

  installViewTransition(() => {
    motions.push(document.documentElement.dataset.screenTransition);
  });

  await runNavigation(popstateNavigation('/redirect', '/connect', BACK_DELTA));
  await flushUpdates();
  await runNavigation(popstateNavigation('/connect', '/redirect', FORWARD_DELTA));

  expect(motions).toEqual(['back', 'push']);
});
