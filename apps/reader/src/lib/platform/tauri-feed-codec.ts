import { array, boolean, literal, number, object, string } from 'zod';
import type {
  FeedArticlePage,
  FeedArticleState,
  FeedArticleSummary,
  FeedRefreshFailure,
  FeedRefreshOutcome,
  FeedSource,
} from '../feed/feed-types';
import { FeedCallError, feedErrorCategorySchema } from '../feed/feed-errors';

const sourceSchema = object({
  feedUrl: string().nullish(),
  iconUrl: string().nullish(),
  siteUrl: string().nullish(),
  sourceId: string(),
  title: string(),
})
  .readonly()
  .transform(({ feedUrl, iconUrl, siteUrl, sourceId, title }): FeedSource => ({
    ...(feedUrl === null || feedUrl === undefined ? {} : { feedUrl }),
    ...(iconUrl === null || iconUrl === undefined ? {} : { iconUrl }),
    ...(siteUrl === null || siteUrl === undefined ? {} : { siteUrl }),
    sourceId,
    title,
  }));

const articleStateSchema = object({
  dismissed: boolean(),
  readLater: boolean(),
  readingState: literal(['unread', 'inProgress', 'read']),
  starred: boolean(),
})
  .readonly()
  .transform(({ dismissed, readLater, readingState, starred }): FeedArticleState => ({
    dismissed,
    readLater,
    readingState,
    starred,
  }));

const articleSchema = object({
  articleId: string(),
  excerpt: string().nullish(),
  originalUrl: string().nullish(),
  publishedAt: string(),
  sourceId: string(),
  state: articleStateSchema,
  title: string(),
})
  .readonly()
  .transform(
    ({
      articleId,
      excerpt,
      originalUrl,
      publishedAt,
      sourceId,
      state,
      title,
    }): FeedArticleSummary => ({
      articleId,
      ...(excerpt === null || excerpt === undefined ? {} : { excerpt }),
      ...(originalUrl === null || originalUrl === undefined ? {} : { originalUrl }),
      publishedAt,
      sourceId,
      state,
      title,
    }),
  );

const pageSchema = object({
  items: array(articleSchema).readonly(),
  nextCursor: string().nullish(),
})
  .readonly()
  .transform(({ items, nextCursor }): FeedArticlePage => ({
    items,
    ...(nextCursor === null || nextCursor === undefined ? {} : { nextCursor }),
  }));

const errorSchema = object({
  category: feedErrorCategorySchema,
  retryAfterSeconds: number().int().min(0).nullish(),
}).readonly();

const refreshFailureSchema = object({
  category: feedErrorCategorySchema,
  sourceId: string().nullish(),
})
  .readonly()
  .transform(({ category, sourceId }): FeedRefreshFailure => ({
    category,
    ...(sourceId === null || sourceId === undefined ? {} : { sourceId }),
  }));

const refreshOutcomeSchema = object({
  failures: array(refreshFailureSchema).readonly(),
})
  .readonly()
  .transform(({ failures }): FeedRefreshOutcome => ({ failures }));

const parseSources = (value: unknown): readonly FeedSource[] => array(sourceSchema).parse(value);

const parsePage = (value: unknown): FeedArticlePage => pageSchema.parse(value);

const parseRefreshOutcome = (value: unknown): FeedRefreshOutcome =>
  refreshOutcomeSchema.parse(value);

const parseFeedError = (value: unknown): FeedCallError => {
  const parsed = errorSchema.safeParse(value);

  if (parsed.success) {
    return new FeedCallError(parsed.data.category, parsed.data.retryAfterSeconds ?? undefined);
  }

  return new FeedCallError('internal');
};

export { parseFeedError, parsePage, parseRefreshOutcome, parseSources };
