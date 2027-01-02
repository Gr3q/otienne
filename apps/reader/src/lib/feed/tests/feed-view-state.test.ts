import { expect, test } from 'vitest';
import { DEFAULT_FEED_VIEW_STATE, parseFeedViewState } from '../feed-view-state';

test('parseFeedViewState accepts valid saved view state', () => {
  expect(
    parseFeedViewState({
      anchorArticleId: 'article-42',
      loadedCount: 150,
      saved: true,
      scrollTop: 812,
    }),
  ).toEqual({
    anchorArticleId: 'article-42',
    loadedCount: 150,
    saved: true,
    scrollTop: 812,
  });

  expect(parseFeedViewState({ loadedCount: 0, saved: true, scrollTop: 0 })).toEqual({
    loadedCount: 0,
    saved: true,
    scrollTop: 0,
  });
});

test('parseFeedViewState distinguishes a missing saved view from a saved empty view', () => {
  expect(parseFeedViewState({ loadedCount: 0, scrollTop: 0 })).toEqual(DEFAULT_FEED_VIEW_STATE);
  expect(parseFeedViewState({})).toEqual(DEFAULT_FEED_VIEW_STATE);
});

test('parseFeedViewState falls back to the default for invalid values', () => {
  expect(parseFeedViewState({ loadedCount: -1, saved: true, scrollTop: 20 })).toEqual(
    DEFAULT_FEED_VIEW_STATE,
  );

  expect(
    parseFeedViewState({ anchorArticleId: '', loadedCount: 1, saved: true, scrollTop: 0 }),
  ).toEqual(DEFAULT_FEED_VIEW_STATE);

  expect(parseFeedViewState('nope')).toEqual(DEFAULT_FEED_VIEW_STATE);
});
