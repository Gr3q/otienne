import { expect, test } from 'vitest';
import { DEFAULT_FEED_VIEW_STATE, parseFeedViewState } from './feed-view-state';

test('parseFeedViewState accepts valid saved view state', () => {
  expect(
    parseFeedViewState({ anchorArticleId: 'article-42', loadedCount: 150, scrollTop: 812 }),
  ).toEqual({
    anchorArticleId: 'article-42',
    loadedCount: 150,
    scrollTop: 812,
  });

  expect(parseFeedViewState({ loadedCount: 150, scrollTop: 812 })).toEqual({
    loadedCount: 150,
    scrollTop: 812,
  });
});

test('parseFeedViewState falls back to the default for invalid values', () => {
  expect(parseFeedViewState({ loadedCount: -1, scrollTop: 20 })).toEqual(DEFAULT_FEED_VIEW_STATE);

  expect(parseFeedViewState({ anchorArticleId: '', loadedCount: 1, scrollTop: 0 })).toEqual(
    DEFAULT_FEED_VIEW_STATE,
  );

  expect(parseFeedViewState('nope')).toEqual(DEFAULT_FEED_VIEW_STATE);
});
