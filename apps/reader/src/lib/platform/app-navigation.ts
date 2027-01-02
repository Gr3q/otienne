// oxlint-disable typescript/prefer-readonly-parameter-types -- SvelteKit navigation types include mutable DOM events.
import { goto } from '$app/navigation';
import type { OnNavigate } from '$app/navigation';
import { page } from '$app/state';
import type { AuthEvent, TabDestination } from '../auth/auth-flow-types';
import { planAuthNavigation, planInitialAuthNavigation } from '../navigation/auth-navigation';
import type { NavigationAction } from '../navigation/auth-navigation';
import { AUTH_PATHS, READER_TAB_PATHS, planTabNavigation } from '../navigation/routes';
import { resolveScreenMotion } from '../navigation/screen-motion';
import type { ScreenMotion } from '../navigation/screen-motion';
import { pageStateDepth, pageStateOverlay } from '../navigation/state';
import type { AppOverlay } from '../navigation/state';
import { runNavigationTransition, runScreenTransition } from './screen-transition';

interface MotionRequest {
  readonly motion: ScreenMotion;
}

const motionRequest: { current?: MotionRequest } = {};

const pageChangeListeners = new Set<() => void>();

const notifyPageChanged = (): void => {
  for (const listener of pageChangeListeners) {
    listener();
  }
};

const onPageChanged = (listener: () => void): (() => void) => {
  pageChangeListeners.add(listener);

  return () => {
    pageChangeListeners.delete(listener);
  };
};

const currentDepth = (): number => pageStateDepth(page.state);

const withRequestedMotion = async (
  motion: ScreenMotion,
  navigate: () => Promise<void>,
): Promise<void> => {
  const request: MotionRequest = { motion };
  motionRequest.current = request;

  try {
    await navigate();
  } finally {
    if (motionRequest.current === request) {
      delete motionRequest.current;
    }
  }
};

const pushRoute = async (path: string): Promise<void> => {
  await withRequestedMotion('push', () => goto(path, { state: { depth: currentDepth() + 1 } }));
};

const replaceRoute = async (path: string): Promise<void> => {
  await withRequestedMotion('crossfade', () =>
    goto(path, { replace: true, state: { depth: currentDepth() } }),
  );
};

const performHistoryReset = async (path: string): Promise<void> => {
  const depth = currentDepth();

  if (depth > 0) {
    await new Promise<void>((resolve) => {
      const stop = onPageChanged(() => {
        if (currentDepth() === 0) {
          stop();
          resolve();
        }
      });

      globalThis.history.go(-depth);
    });
  }

  await goto(path, { replace: true, state: { depth: 0 } });
};

const resetHistoryTo = async (path: string): Promise<void> => {
  await runScreenTransition('crossfade', () => performHistoryReset(path));
};

const applyNavigationTransition = (navigation: Readonly<OnNavigate>): Promise<void> | undefined => {
  const motion = resolveScreenMotion(
    {
      delta: navigation.type === 'popstate' ? navigation.delta : undefined,
      fromPath: navigation.from?.url.pathname,
      shallow: navigation.shallow,
      toPath: navigation.to?.url.pathname,
      type: navigation.type,
    },
    navigation.type === 'goto' ? motionRequest.current?.motion : undefined,
  );

  return runNavigationTransition(motion, navigation.complete);
};

const runNavigationAction = async (action: NavigationAction): Promise<void> => {
  switch (action.type) {
    case 'none': {
      return;
    }
    case 'push': {
      await pushRoute(action.path);
      return;
    }
    case 'replace': {
      await replaceRoute(action.path);
      return;
    }
    case 'back': {
      globalThis.history.go(-action.steps);
      return;
    }
    case 'reset': {
      await resetHistoryTo(action.path);
    }
  }
};

const applyAuthEvent = async (event: AuthEvent): Promise<void> => {
  await runNavigationAction(planAuthNavigation(event, page.url.pathname));
};

const applyInitialAuthEvent = async (event: AuthEvent, landingPath?: string): Promise<void> => {
  if (
    event.kind === 'redirect' &&
    landingPath !== undefined &&
    page.url.pathname !== AUTH_PATHS.redirect
  ) {
    await replaceRoute(landingPath);
  }

  await runNavigationAction(planInitialAuthNavigation(event, page.url.pathname));
};

const goBackOrReplace = async (path: string): Promise<void> => {
  if (currentDepth() > 0) {
    globalThis.history.back();
    return;
  }

  await replaceRoute(path);
};

const applyTabNavigation = async (
  current: TabDestination,
  destination: TabDestination,
): Promise<void> => {
  switch (planTabNavigation(current, destination)) {
    case 'none': {
      return;
    }
    case 'push': {
      await pushRoute(READER_TAB_PATHS[destination]);
      return;
    }
    case 'replace': {
      await replaceRoute(READER_TAB_PATHS[destination]);
      return;
    }
    case 'back': {
      await goBackOrReplace(READER_TAB_PATHS[destination]);
    }
  }
};

const currentOverlay = (): AppOverlay | undefined => pageStateOverlay(page.state);

const replaceOverlayWithRoute = async (path: string): Promise<void> => {
  const depth = currentDepth();

  if (currentOverlay() === undefined) {
    await replaceRoute(path);
    return;
  }

  await new Promise<void>((resolve) => {
    const stop = onPageChanged(() => {
      if (currentDepth() < depth && currentOverlay() === undefined) {
        stop();
        resolve();
      }
    });

    globalThis.history.back();
  });

  await pushRoute(path);
};

const openOverlay = async (overlay: AppOverlay): Promise<void> => {
  await goto(page.url.href, {
    shallow: true,
    state: { depth: currentDepth() + 1, overlay },
  });
};

const dismissOverlay = (): void => {
  globalThis.history.back();
};

export {
  applyAuthEvent,
  applyInitialAuthEvent,
  applyNavigationTransition,
  applyTabNavigation,
  currentOverlay,
  dismissOverlay,
  goBackOrReplace,
  notifyPageChanged,
  openOverlay,
  pushRoute,
  replaceOverlayWithRoute,
  replaceRoute,
  resetHistoryTo,
};
