import { beforeEach, expect, test, vi } from 'vitest';
import { runNavigationTransition, runScreenTransition } from '../screen-transition';

interface FakeViewTransition {
  readonly finished: Promise<void>;
  readonly updateCallbackDone: Promise<void>;
}

const noop = (): void => {};

const flushUpdates = (): Promise<void> =>
  new Promise((resolve) => {
    setTimeout(() => {
      resolve();
    }, 0);
  });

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
  Reflect.deleteProperty(document, 'startViewTransition');
  delete document.documentElement.dataset.screenTransition;
});

test('falls back to a direct update when view transitions are unavailable', async () => {
  const update = vi.fn(() => Promise.resolve());

  await runScreenTransition('crossfade', update);

  expect(update).toHaveBeenCalledOnce();
  expect(document.documentElement.dataset.screenTransition).toBeUndefined();
});

test('runs a screen update under the requested motion and clears it after finishing', async () => {
  const { finish, start } = installViewTransition();
  const update = vi.fn(() => Promise.resolve());

  await runScreenTransition('crossfade', update);

  expect(update).toHaveBeenCalledOnce();
  expect(start).toHaveBeenCalledOnce();
  expect(document.documentElement.dataset.screenTransition).toBe('crossfade');

  finish();
  await flushUpdates();

  expect(document.documentElement.dataset.screenTransition).toBeUndefined();
});

test('starts navigation updates inside a view transition until navigation completes', async () => {
  const completion = { resolve: noop };

  const complete = new Promise<void>((resolve) => {
    completion.resolve = resolve;
  });

  const { finish, start } = installViewTransition(() => {
    expect(document.documentElement.dataset.screenTransition).toBe('push');
  });

  const transition = runNavigationTransition('push', complete);

  await transition;
  expect(start).toHaveBeenCalledOnce();

  completion.resolve();
  finish();
  await flushUpdates();

  expect(document.documentElement.dataset.screenTransition).toBeUndefined();
});

test('suppresses nested navigation transitions during a screen update', async () => {
  const { start } = installViewTransition();

  await runScreenTransition('crossfade', () => {
    expect(runNavigationTransition('push', Promise.resolve())).toBeUndefined();
    return Promise.resolve();
  });

  expect(start).toHaveBeenCalledOnce();
});

test('skips navigation transitions for none and unavailable support', () => {
  const { start } = installViewTransition();

  expect(runNavigationTransition('none', Promise.resolve())).toBeUndefined();

  Reflect.deleteProperty(document, 'startViewTransition');

  expect(runNavigationTransition('back', Promise.resolve())).toBeUndefined();
  expect(start).not.toHaveBeenCalled();
});
