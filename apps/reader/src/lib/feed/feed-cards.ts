import type { ArticleCardData } from '../components/blocks/types';
import type { FeedArticleSummary, FeedSource } from './feed-types';

const MILLISECONDS_PER_SECOND = 1000;
const SECONDS_PER_MINUTE = 60;
const SECONDS_PER_HOUR = 3600;
const SECONDS_PER_DAY = 86_400;
const SECONDS_PER_WEEK = 604_800;

const SECONDS_PER_MONTH = 2_592_000;

const RELATIVE_UNITS = [
  { divisor: SECONDS_PER_HOUR, limit: SECONDS_PER_DAY, unit: 'hour' },
  { divisor: SECONDS_PER_DAY, limit: SECONDS_PER_WEEK, unit: 'day' },
  { divisor: SECONDS_PER_WEEK, limit: SECONDS_PER_MONTH, unit: 'week' },
] as const;

const relativeTimeFormat = new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' });

const shortDateFormat = new Intl.DateTimeFormat(undefined, { day: 'numeric', month: 'short' });

const shortDateTimeFormat = new Intl.DateTimeFormat(undefined, {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
});

const formatRelativeSeconds = (elapsedSeconds: number): string => {
  const future = elapsedSeconds < 0;

  const absolute = Math.abs(elapsedSeconds);

  if (absolute < SECONDS_PER_MINUTE) {
    return relativeTimeFormat.format(0, 'second');
  }

  if (absolute < SECONDS_PER_HOUR) {
    const minutes = Math.floor(absolute / SECONDS_PER_MINUTE);
    return relativeTimeFormat.format(future ? minutes : -minutes, 'minute');
  }

  const unit = RELATIVE_UNITS.find(({ limit }) => absolute < limit) ?? RELATIVE_UNITS[1];

  const value = Math.floor(absolute / unit.divisor);
  return relativeTimeFormat.format(future ? value : -value, unit.unit);
};

const formatPublishedLabel = (publishedAt: string, now = Date.now()): string => {
  const published = new Date(publishedAt);

  if (Number.isNaN(published.getTime())) {
    return '';
  }

  const elapsedSeconds = Math.round((now - published.getTime()) / MILLISECONDS_PER_SECOND);

  if (Math.abs(elapsedSeconds) < SECONDS_PER_MONTH) {
    return formatRelativeSeconds(elapsedSeconds);
  }

  const formatter =
    published.getFullYear() === new Date(now).getFullYear() ? shortDateFormat : shortDateTimeFormat;

  return formatter.format(published);
};

const toArticleCardData = (
  article: Readonly<FeedArticleSummary>,
  sources: readonly Readonly<FeedSource>[],
  now = Date.now(),
): ArticleCardData => {
  const source = sources.find(({ sourceId }) => sourceId === article.sourceId);

  return {
    ...(article.excerpt === undefined ? {} : { excerpt: article.excerpt }),
    id: article.articleId,
    publishedLabel: formatPublishedLabel(article.publishedAt, now),
    readLater: article.state.readLater,
    readingState:
      article.state.readingState === 'inProgress' ? 'in-progress' : article.state.readingState,
    sourceName: source?.title ?? article.sourceId,
    starred: article.state.starred,
    title: article.title,
  };
};

export { formatPublishedLabel, toArticleCardData };
