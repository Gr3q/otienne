// oxlint-disable typescript/prefer-readonly-parameter-types -- DOM platform objects are mutable.
import type { ScreenMotion, ScreenNavigationMotion } from '../navigation/screen-motion';

let suppressedNavigationCount = 0;
let transitionSequence = 0;

const supportsViewTransitions = (): boolean => typeof document.startViewTransition === 'function';

const beginTransition = (motion: ScreenMotion): number => {
  transitionSequence += 1;
  document.documentElement.dataset.screenTransition = motion;
  return transitionSequence;
};

const scheduleCleanup = (transition: ViewTransition, sequence: number): void => {
  const cleanup = (): void => {
    if (transitionSequence === sequence) {
      delete document.documentElement.dataset.screenTransition;
    }
  };

  void transition.finished.then(cleanup, cleanup);
};

const runScreenTransition = async (
  motion: ScreenMotion,
  update: () => Promise<void>,
): Promise<void> => {
  if (!supportsViewTransitions()) {
    await update();
    return;
  }

  const sequence = beginTransition(motion);
  suppressedNavigationCount += 1;

  const transition = document.startViewTransition(async () => {
    try {
      await update();
    } finally {
      suppressedNavigationCount -= 1;
    }
  });

  scheduleCleanup(transition, sequence);
  await transition.updateCallbackDone;
};

const runNavigationTransition = (
  motion: ScreenNavigationMotion,
  complete: Readonly<Promise<void>>,
): Promise<void> | undefined => {
  if (motion === 'none' || suppressedNavigationCount > 0 || !supportsViewTransitions()) {
    return undefined;
  }

  const sequence = beginTransition(motion);

  return new Promise<void>((resolve) => {
    const transition = document.startViewTransition(async () => {
      resolve();
      await complete;
    });

    scheduleCleanup(transition, sequence);
    void transition.updateCallbackDone.catch(() => {});
  });
};

export { runNavigationTransition, runScreenTransition };
