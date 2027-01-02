import { expect, test } from 'vitest';

import { FeedCallError, toFeedCallError } from '../../feed/feed-errors';
import { parseFeedError, parseRefreshOutcome } from '../tauri-feed-codec';

const RETRY_AFTER_SECONDS = 4;

test('parseRefreshOutcome parses failures with optional source ids', () => {
  expect(
    parseRefreshOutcome({
      failures: [{ category: 'unavailable', sourceId: 'source-1' }, { category: 'networkFailure' }],
    }),
  ).toEqual({
    failures: [{ category: 'unavailable', sourceId: 'source-1' }, { category: 'networkFailure' }],
  });
});

test('parseRefreshOutcome rejects unknown categories', () => {
  expect(() =>
    parseRefreshOutcome({
      failures: [{ category: 'mystery', sourceId: 'source-1' }],
    }),
  ).toThrow();
});

test('parseFeedError preserves Retry-After metadata', () => {
  const error = parseFeedError({
    category: 'rateLimited',
    retryAfterSeconds: RETRY_AFTER_SECONDS,
  });

  expect(error).toBeInstanceOf(FeedCallError);
  expect(error.category).toBe('rateLimited');
  expect(error.retryAfterSeconds).toBe(RETRY_AFTER_SECONDS);
});

test('toFeedCallError ignores invalid retry metadata without losing the category', () => {
  const error = toFeedCallError({ category: 'unavailable', retryAfterSeconds: 1.5 });

  expect(error.category).toBe('unavailable');
  expect(error.retryAfterSeconds).toBeUndefined();
});
