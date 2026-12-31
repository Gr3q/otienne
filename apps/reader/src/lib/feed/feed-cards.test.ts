import { expect, test } from 'vitest';
import { formatPublishedLabel, toArticleCardData } from './feed-cards';
import type { FeedArticleSummary, FeedSource } from './feed-types';

const NOW = Date.parse('2026-12-31T12:00:00Z');
const HOUR_MS = 3_600_000;
const TWO_HOURS_MS = 7_200_000;

test('formatPublishedLabel shows quiet relative and older date labels', () => {
  expect(formatPublishedLabel(new Date(NOW - TWO_HOURS_MS).toISOString(), NOW)).toBe('2 hours ago');
  expect(formatPublishedLabel('2026-10-01T12:00:00Z', NOW)).toContain('Oct');
});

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

  const card = toArticleCardData(article, [source], NOW);

  expect(card).toMatchObject({
    excerpt: 'A short excerpt',
    id: 'article-1',
    publishedLabel: '1 hour ago',
    readLater: false,
    readingState: 'unread',
    sourceName: 'Field Notes',
    starred: true,
    title: 'A title',
  });
});
