import type { TabDestination } from '../auth/auth-flow-types';

const READER_TAB_PATHS = {
  favourites: '/favourites',
  feed: '/',
  later: '/later',
} as const satisfies Record<TabDestination, string>;

const AUTH_PATHS = {
  accounts: '/accounts',
  connect: '/connect',
  credentials: '/credentials',
  message: '/message',
  redirect: '/redirect',
} as const;

type TabNavigationAction = 'none' | 'push' | 'replace' | 'back';

const readerTabForPath = (pathname: string): TabDestination | undefined => {
  if (pathname === READER_TAB_PATHS.feed) {
    return 'feed';
  }

  if (pathname === READER_TAB_PATHS.later) {
    return 'later';
  }

  if (pathname === READER_TAB_PATHS.favourites) {
    return 'favourites';
  }

  return undefined;
};

const isReaderPath = (pathname: string): boolean => readerTabForPath(pathname) !== undefined;

const authLandingPath = (accounts: readonly unknown[]): string =>
  accounts.length > 0 ? AUTH_PATHS.accounts : AUTH_PATHS.connect;

const planTabNavigation = (
  current: TabDestination,
  destination: TabDestination,
): TabNavigationAction => {
  if (current === destination) {
    return 'none';
  }

  if (destination === 'feed') {
    return 'back';
  }

  return current === 'feed' ? 'push' : 'replace';
};

export {
  AUTH_PATHS,
  READER_TAB_PATHS,
  authLandingPath,
  isReaderPath,
  planTabNavigation,
  readerTabForPath,
};

export type { TabNavigationAction };
