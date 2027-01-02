import { expect, test } from 'vitest';
import { toArticleCardData } from '../feed-cards';
import type { FeedArticleSummary, FeedSource } from '../feed-types';

const NOW = Date.parse('2026-12-31T12:00:00Z');
const HOUR_MS = 3_600_000;

test('toArticleCardData maps backend summary and source title', () => {
  const source: FeedSource = { sourceId: 'source-1', title: 'Field Notes' };

  const article: FeedArticleSummary = {
    articleId: 'article-1',
    excerpt: 'A short excerpt',
    publishedAt: new Date(NOW - HOUR_MS).toISOString(),
    sourceId: 'source-1',
    state: { dismissed: false, readLater: false, readingState: 'unread', starred: true },
    title: 'A title',
  };

  const card = toArticleCardData(article, [source]);

  expect(card).toMatchObject({
    excerpt: 'A short excerpt',
    id: 'article-1',
    publishedAt: article.publishedAt,
    readLater: false,
    readingState: 'unread',
    sourceName: 'Field Notes',
    starred: true,
    title: 'A title',
  });
});
