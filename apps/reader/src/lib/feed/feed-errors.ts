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
  readonly retryAfterSeconds: number | undefined;

  constructor(category: FeedErrorCategory, retryAfterSeconds?: number) {
    super(category);
    this.name = 'FeedCallError';
    this.category = category;
    this.retryAfterSeconds = retryAfterSeconds;
  }
}

const isFeedErrorCategory = (value: unknown): value is FeedErrorCategory =>
  feedErrorCategorySchema.safeParse(value).success;

const parseRetryAfterSeconds = (value: unknown): number | undefined =>
  typeof value === 'number' && Number.isInteger(value) && value >= 0 ? value : undefined;

const toFeedCallError = (error: unknown): FeedCallError => {
  if (error instanceof FeedCallError) {
    return error;
  }

  if (typeof error === 'object' && error !== null && 'category' in error) {
    const { category } = error;

    if (isFeedErrorCategory(category)) {
      const retryAfterSeconds =
        'retryAfterSeconds' in error ? parseRetryAfterSeconds(error.retryAfterSeconds) : undefined;

      return new FeedCallError(category, retryAfterSeconds);
    }
  }

  return new FeedCallError('internal');
};

export {
  FeedCallError,
  feedErrorCategorySchema,
  isFeedErrorCategory,
  parseRetryAfterSeconds,
  toFeedCallError,
};
