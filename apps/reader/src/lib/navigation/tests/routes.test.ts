import { expect, test } from 'vitest';
import {
  AUTH_PATHS,
  READER_TAB_PATHS,
  authLandingPath,
  isReaderPath,
  planTabNavigation,
  readerTabForPath,
} from '../routes';

test('maps reader paths to tabs', () => {
  expect(readerTabForPath(READER_TAB_PATHS.feed)).toBe('feed');
  expect(readerTabForPath(READER_TAB_PATHS.later)).toBe('later');
  expect(readerTabForPath(READER_TAB_PATHS.favourites)).toBe('favourites');
  expect(readerTabForPath(AUTH_PATHS.accounts)).toBeUndefined();
  expect(readerTabForPath(AUTH_PATHS.redirect)).toBeUndefined();
  expect(isReaderPath(AUTH_PATHS.accounts)).toBe(false);
  expect(isReaderPath(AUTH_PATHS.redirect)).toBe(false);
});

test('chooses the signed-out landing screen from saved accounts', () => {
  expect(authLandingPath([])).toBe(AUTH_PATHS.connect);
  expect(authLandingPath([{}])).toBe(AUTH_PATHS.accounts);
});

test('non-Feed tabs return to Feed and replace each other', () => {
  expect(planTabNavigation('feed', 'feed')).toBe('none');
  expect(planTabNavigation('feed', 'later')).toBe('push');
  expect(planTabNavigation('later', 'favourites')).toBe('replace');
  expect(planTabNavigation('favourites', 'later')).toBe('replace');
  expect(planTabNavigation('later', 'feed')).toBe('back');
  expect(planTabNavigation('favourites', 'feed')).toBe('back');
});
