interface FeedSource {
  readonly sourceId: string;
  readonly title: string;
  readonly siteUrl?: string;
  readonly feedUrl?: string;
  readonly iconUrl?: string;
}

type FeedReadingState = 'unread' | 'inProgress' | 'read';

interface FeedArticleState {
  readonly readingState: FeedReadingState;
  readonly readLater: boolean;
  readonly starred: boolean;
  readonly dismissed: boolean;
}

interface FeedArticleSummary {
  readonly articleId: string;
  readonly sourceId: string;
  readonly title: string;
  readonly publishedAt: string;
  readonly excerpt?: string;
  readonly originalUrl?: string;
  readonly state: FeedArticleState;
}

interface FeedArticlePage {
  readonly items: readonly FeedArticleSummary[];
  readonly nextCursor?: string;
}

type FeedErrorCategory =
  | 'unreachable'
  | 'networkFailure'
  | 'unavailable'
  | 'rateLimited'
  | 'sessionExpired'
  | 'unauthorized'
  | 'unsupported'
  | 'notFound'
  | 'validation'
  | 'storageUnavailable'
  | 'cancelled'
  | 'conflict'
  | 'internal';

interface FeedRefreshFailure {
  readonly sourceId?: string;
  readonly category: FeedErrorCategory;
}

interface FeedRefreshOutcome {
  readonly failures: readonly FeedRefreshFailure[];
}

interface FeedListQuery {
  readonly showRead: boolean;
  readonly cursor?: string;
  readonly limit?: number;
}

interface FeedPlatform {
  ensureInitialSnapshot: () => Promise<FeedRefreshOutcome>;
  getSources: () => Promise<readonly FeedSource[]>;
  getArticles: (query: Readonly<FeedListQuery>) => Promise<FeedArticlePage>;
  refresh: () => Promise<FeedRefreshOutcome>;
}

export type {
  FeedArticlePage,
  FeedArticleState,
  FeedArticleSummary,
  FeedErrorCategory,
  FeedListQuery,
  FeedPlatform,
  FeedReadingState,
  FeedRefreshFailure,
  FeedRefreshOutcome,
  FeedSource,
};
