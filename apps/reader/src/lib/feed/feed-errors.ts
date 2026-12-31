import { literal } from 'zod';
import type { FeedErrorCategory } from './feed-types';

const feedErrorCategorySchema = literal([
  'unreachable',
  'networkFailure',
  'unavailable',
  'rateLimited',
  'sessionExpired',
  'unauthorized',
  'unsupported',
  'notFound',
  'validation',
  'storageUnavailable',
  'cancelled',
  'conflict',
  'internal',
]);

class FeedCallError extends Error {
  readonly category: FeedErrorCategory;

  constructor(category: FeedErrorCategory) {
    super(category);
    this.name = 'FeedCallError';
    this.category = category;
  }
}

const isFeedErrorCategory = (value: unknown): value is FeedErrorCategory =>
  feedErrorCategorySchema.safeParse(value).success;

const toFeedCallError = (error: unknown): FeedCallError => {
  if (error instanceof FeedCallError) {
    return error;
  }

  if (typeof error === 'object' && error !== null && 'category' in error) {
    const { category } = error;

    if (isFeedErrorCategory(category)) {
      return new FeedCallError(category);
    }
  }

  return new FeedCallError('internal');
};

export { FeedCallError, feedErrorCategorySchema, isFeedErrorCategory, toFeedCallError };
