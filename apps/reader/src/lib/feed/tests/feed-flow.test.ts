// oxlint-disable eslint/max-lines -- Feed flow tests cover restore, refresh, load-more, and error transitions.
// oxlint-disable eslint/max-statements -- Feed flow tests assert several state transitions per scenario.
// oxlint-disable eslint/max-lines-per-function -- The in-memory feed stub keeps request routing and controls together.
import { get } from 'svelte/store';
import { expect, test, vi } from 'vitest';
import { i18n } from '../../i18n';
import type { LocalStatePlatform, PreferenceValue } from '../../platform/local-state-platform';
import { FeedCallError } from '../feed-errors';
import { FeedFlow } from '../feed-flow.svelte';
import type {
  FeedArticlePage,
  FeedArticleSummary,
  FeedPlatform,
  FeedRefreshFailure,
  FeedRefreshOutcome,
  FeedSource,
} from '../feed-types';

const PAGE_SIZE = 50;
const RESTORED_COUNT = 75;
const RESTORED_PAGES = 2;
const RESTORED_SCROLL = 420;
const SCROLLED_OFFSET = 100;
const DEEP_RESTORED_COUNT = 1001;
const RETRIED_ENSURE_CALLS = 2;
const MILLISECONDS_PER_SECOND = 1000;
const RETRY_DELAY_SECONDS = 2;
const RETRY_DELAY_MS = RETRY_DELAY_SECONDS * MILLISECONDS_PER_SECOND;
const RETRY_BEFORE_MS = RETRY_DELAY_MS - 1;
const OUTSIDE_CUTOFF_SECONDS = 5;
const RETRY_CUTOFF_PROBE_SECONDS = 3;
const RETRY_CUTOFF_PROBE_MS = RETRY_CUTOFF_PROBE_SECONDS * MILLISECONDS_PER_SECOND;
const RETRY_CUTOFF_WAIT_MS = 5000;
const EXPECTED_RETRY_CALLS = 2;
const INITIAL_ENSURE_WAIT_MS = RETRY_CUTOFF_WAIT_MS;
const VIEW_PERSIST_DELAY_MS = 200;
const SECOND_REQUEST = 2;
const THIRD_REQUEST = 3;
const RELOADED_ARTICLES = 3;

interface FeedStub {
  readonly platform: FeedPlatform;
  readonly state: {
    articleCalls: number;
    ensureCalls: number;
    refreshCalls: number;
    sourceCalls: number;
  };
  setArticles: (articles: readonly FeedArticleSummary[]) => void;
  setArticleErrorCursor: (cursor: string | undefined) => void;
  enqueueRefreshErrors: (...errors: readonly Readonly<Error>[]) => void;
  setEnsureError: (failing: boolean) => void;
  setEnsureErrorValue: (error: Readonly<Error>) => void;
  setEnsureFailures: (failures: readonly FeedRefreshFailure[]) => void;
  setRefreshError: (failing: boolean) => void;
  setRefreshFailures: (failures: readonly FeedRefreshFailure[]) => void;
  setSourcesError: (failing: boolean) => void;
}

interface LocalStub {
  readonly platform: LocalStatePlatform;
  readonly values: () => Record<string, PreferenceValue>;
}

const source: FeedSource = { sourceId: 'source-1', title: 'Field Notes' };

const makeArticle = (
  id: string,
  readingState: 'unread' | 'read' = 'unread',
): FeedArticleSummary => ({
  articleId: id,
  publishedAt: '2026-01-01T00:00:00Z',
  sourceId: source.sourceId,
  state: { dismissed: false, readLater: false, readingState, starred: false },
  title: id,
});

const makeArticles = (count: number, prefix = 'article'): FeedArticleSummary[] =>
  Array.from({ length: count }, (_value, index) => makeArticle(`${prefix}-${index}`));

const articlePage = (
  articles: readonly FeedArticleSummary[],
  query: Parameters<FeedPlatform['getArticles']>[0],
): FeedArticlePage => {
  const offset = query.cursor === undefined ? 0 : Number(query.cursor);

  const visible = articles.filter(
    (article) => query.showRead || article.state.readingState !== 'read',
  );

  const limit = query.limit ?? PAGE_SIZE;
  const items = visible.slice(offset, offset + limit);
  const nextOffset = offset + limit;
  return nextOffset < visible.length ? { items, nextCursor: String(nextOffset) } : { items };
};

const createFeedStub = (
  initialSources: readonly FeedSource[],
  initialArticles: readonly FeedArticleSummary[],
): FeedStub => {
  let articles = initialArticles;

  const controls = {
    articleErrorCursor: undefined as string | undefined,
    ensureError: false,
    ensureErrorValue: undefined as Error | undefined,
    ensureFailures: [] as readonly FeedRefreshFailure[],
    refreshError: false,
    refreshErrors: [] as Error[],
    refreshFailures: [] as readonly FeedRefreshFailure[],
    sourcesError: false,
  };

  const state = { articleCalls: 0, ensureCalls: 0, refreshCalls: 0, sourceCalls: 0 };

  const platform: FeedPlatform = {
    ensureInitialSnapshot: () => {
      state.ensureCalls += 1;

      if (controls.ensureErrorValue !== undefined) {
        return Promise.reject(controls.ensureErrorValue);
      }

      return controls.ensureError
        ? Promise.reject(new Error('initial snapshot failed'))
        : Promise.resolve({ failures: controls.ensureFailures });
    },
    getArticles: (query) => {
      state.articleCalls += 1;
      const offset = query.cursor === undefined ? 0 : Number(query.cursor);

      if (
        controls.articleErrorCursor !== undefined &&
        offset === Number(controls.articleErrorCursor)
      ) {
        return Promise.reject(new Error('page failed'));
      }

      return Promise.resolve(articlePage(articles, query));
    },
    getSources: () => {
      state.sourceCalls += 1;

      return controls.sourcesError
        ? Promise.reject(new Error('sources failed'))
        : Promise.resolve(initialSources);
    },
    refresh: () => {
      state.refreshCalls += 1;

      const nextError = controls.refreshErrors.shift();

      if (nextError !== undefined) {
        return Promise.reject(nextError);
      }

      return controls.refreshError
        ? Promise.reject(new Error('refresh failed'))
        : Promise.resolve({ failures: controls.refreshFailures });
    },
  };

  return {
    enqueueRefreshErrors: (...errors) => {
      controls.refreshErrors.push(...errors);
    },
    platform,
    setArticleErrorCursor: (cursor) => {
      controls.articleErrorCursor = cursor;
    },
    setArticles: (nextArticles) => {
      articles = nextArticles;
    },
    setEnsureError: (failing) => {
      controls.ensureError = failing;
    },
    setEnsureErrorValue: (error) => {
      controls.ensureErrorValue = error;
    },
    setEnsureFailures: (failures) => {
      controls.ensureFailures = failures;
    },
    setRefreshError: (failing) => {
      controls.refreshError = failing;
    },
    setRefreshFailures: (failures) => {
      controls.refreshFailures = failures;
    },
    setSourcesError: (failing) => {
      controls.sourcesError = failing;
    },
    state,
  };
};

const createLocal = (initial?: Readonly<Record<string, PreferenceValue>>): LocalStub => {
  let values: Record<string, PreferenceValue> = { ...initial };

  const platform: LocalStatePlatform = {
    getPreferences: () => Promise.resolve({ values }),
    setPreference: (key, value) => {
      values = { ...values, [key]: value };
      return Promise.resolve();
    },
  };

  return { platform, values: () => values };
};

const createFlow = (
  feed: Readonly<FeedPlatform>,
  local: Readonly<LocalStatePlatform>,
  onSessionExpired?: () => void,
): FeedFlow => {
  let showRead = false;

  return new FeedFlow(feed, local, {
    ...(onSessionExpired === undefined ? {} : { onSessionExpired }),
    showRead: {
      get: () => showRead,
      set: (value) => {
        showRead = value;
      },
    },
  });
};

test('FeedFlow restores saved loaded pages and scroll position', async () => {
  const stub = createFeedStub([source], makeArticles(RESTORED_COUNT));

  const local = createLocal({
    'feed.view': {
      anchorArticleId: 'article-42',
      loadedCount: RESTORED_COUNT,
      saved: true,
      scrollTop: RESTORED_SCROLL,
    },
  });

  const flow = createFlow(stub.platform, local.platform);

  await flow.open();

  expect(flow).toMatchObject({
    initialAnchorArticleId: 'article-42',
    initialScrollTop: RESTORED_SCROLL,
    status: 'ready',
  });

  expect(flow.articles).toHaveLength(RESTORED_COUNT);
  expect(stub.state).toMatchObject({ articleCalls: RESTORED_PAGES, sourceCalls: 1 });
  flow.dispose();
});

test('FeedFlow collapses duplicate article ids in a loaded snapshot', async () => {
  const stub = createFeedStub(
    [source],
    [makeArticle('top'), makeArticle('second'), makeArticle('top')],
  );

  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  expect(flow.articles.map((article) => article.articleId)).toEqual(['top', 'second']);
  flow.dispose();
});

test('FeedFlow skips duplicate article ids from the next page', async () => {
  const articles = makeArticles(PAGE_SIZE + 1);
  const stub = createFeedStub([source], articles);
  const base = stub.platform;

  const platform: FeedPlatform = {
    ...base,
    getArticles: async (query) => {
      const page = await base.getArticles(query);

      if (query.cursor !== String(PAGE_SIZE)) {
        return page;
      }

      return {
        ...page,
        items: [makeArticle(`article-${PAGE_SIZE - 1}`), ...page.items],
      };
    },
  };

  const flow = createFlow(platform, createLocal().platform);
  await flow.open();

  expect(flow.articles).toHaveLength(PAGE_SIZE);

  await flow.loadMore();

  expect(flow.articles.map((article) => article.articleId)).toEqual(
    articles.map((article) => article.articleId),
  );

  flow.dispose();
});

test('FeedFlow failed load-more waits for explicit retry and does not show refresh banner', async () => {
  const stub = createFeedStub([source], makeArticles(PAGE_SIZE + 1));
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  stub.setArticleErrorCursor(String(PAGE_SIZE));
  await flow.loadMore();

  expect(flow).toMatchObject({ banner: undefined, loadMoreError: true });
  expect(flow.articles).toHaveLength(PAGE_SIZE);

  const callsAfterFailure = stub.state.articleCalls;
  await flow.loadMore();
  expect(stub.state.articleCalls).toBe(callsAfterFailure);

  stub.setArticleErrorCursor(undefined);
  flow.retryLoadMore();

  await vi.waitFor(() => {
    expect(flow.articles).toHaveLength(PAGE_SIZE + 1);
  });

  expect(flow.loadMoreError).toBe(false);
  flow.dispose();
});

test('FeedFlow refresh while scrolled keeps the view and offers new articles entry', async () => {
  const top = makeArticle('top');
  const existing = makeArticle('existing');
  const stub = createFeedStub([source], [top, existing]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  flow.handleScroll(SCROLLED_OFFSET);
  const fresh = makeArticle('fresh');
  stub.setArticles([fresh, top, existing]);
  await flow.refresh();

  expect(flow).toMatchObject({ banner: undefined, showNewArticles: true });
  expect(flow.articles[0]?.articleId).toBe('top');
  expect(flow.newArticleIds).not.toContain('fresh');

  flow.showPendingRefresh();
  expect(flow).toMatchObject({ scrollToTopToken: 1, showNewArticles: false });
  expect(flow.articles[0]?.articleId).toBe('fresh');
  expect(flow.newArticleIds).not.toContain('fresh');

  flow.handleScroll(0);
  expect(flow.newArticleIds).toContain('fresh');
  expect(flow.newArticleIds).not.toContain('top');
  flow.dispose();
});

test('FeedFlow marks initial and newly refreshed articles for entry animation', async () => {
  const stub = createFeedStub([source], [makeArticle('old')]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  expect(flow.newArticleIds).toEqual(['old']);

  stub.setArticles([makeArticle('fresh'), makeArticle('old')]);
  await flow.refresh();

  expect(flow.newArticleIds).toEqual(['fresh']);
  flow.dispose();
});

test('FeedFlow clears entry animation state shortly after arrival', async () => {
  const stub = createFeedStub([source], [makeArticle('old')]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  await vi.waitFor(
    () => {
      expect(flow.newArticleIds).toEqual([]);
    },
    { timeout: 1000 },
  );

  flow.dispose();
});

test('FeedFlow restores a saved view without marking restored articles for entry animation', async () => {
  const stub = createFeedStub([source], [makeArticle('old')]);

  const local = createLocal({
    'feed.view': { loadedCount: 1, saved: true, scrollTop: 0 },
  });

  const flow = createFlow(stub.platform, local.platform);
  await flow.open();

  expect(flow.newArticleIds).toEqual([]);
  flow.dispose();
});

test('FeedFlow refresh reports up to date when the top article did not change', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  await flow.refresh();

  expect(flow.snackbar?.message).toBe(get(i18n).t('cardList.refresh.upToDate'));
  expect(flow.showNewArticles).toBe(false);
  flow.dispose();
});

test('FeedFlow retryFeed retries an initial load failure', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const flow = createFlow(stub.platform, createLocal().platform);
  stub.setSourcesError(true);
  await flow.open();
  expect(flow.status).toBe('error');

  stub.setSourcesError(false);
  flow.retryFeed();

  await vi.waitFor(() => {
    expect(flow.status).toBe('ready');
  });

  expect(flow.articles).toHaveLength(1);
  flow.dispose();
});

test('FeedFlow reports session expiry during initial load', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const onSessionExpired = vi.fn(() => {});
  stub.setEnsureErrorValue(new FeedCallError('sessionExpired'));
  const flow = createFlow(stub.platform, createLocal().platform, onSessionExpired);

  await flow.open();

  expect(onSessionExpired).toHaveBeenCalledOnce();
  expect(stub.state.ensureCalls).toBe(1);
  expect(flow.status).toBe('error');
  flow.dispose();
});

test('FeedFlow reports session expiry during refresh without retrying', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const onSessionExpired = vi.fn(() => {});
  const flow = createFlow(stub.platform, createLocal().platform, onSessionExpired);
  await flow.open();

  stub.enqueueRefreshErrors(new FeedCallError('sessionExpired'));
  await flow.refresh();

  expect(onSessionExpired).toHaveBeenCalledOnce();
  expect(stub.state.refreshCalls).toBe(1);
  expect(flow.banner?.variant).toBe('refresh-error');
  expect(flow.articles).toHaveLength(1);
  flow.dispose();
});

test('FeedFlow refresh failure with cached articles keeps cards and shows refresh banner', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  stub.setRefreshError(true);
  await flow.refresh();

  expect(flow.articles).toHaveLength(1);
  expect(flow.banner?.variant).toBe('refresh-error');
  flow.dispose();
});

test('FeedFlow retries an explicit refresh after Retry-After', async () => {
  vi.useFakeTimers();

  try {
    const stub = createFeedStub([source], [makeArticle('top')]);
    const flow = createFlow(stub.platform, createLocal().platform);
    await flow.open();

    stub.enqueueRefreshErrors(new FeedCallError('unavailable', RETRY_DELAY_SECONDS));
    stub.setArticles([makeArticle('fresh'), makeArticle('top')]);
    const refreshing = flow.refresh();

    await vi.advanceTimersByTimeAsync(0);
    expect(stub.state.refreshCalls).toBe(1);
    await vi.advanceTimersByTimeAsync(RETRY_BEFORE_MS);
    expect(stub.state.refreshCalls).toBe(1);
    await vi.advanceTimersByTimeAsync(1);
    await refreshing;

    expect(stub.state.refreshCalls).toBe(EXPECTED_RETRY_CALLS);
    expect(flow.articles[0]?.articleId).toBe('fresh');
    expect(flow.banner).toBeUndefined();
    flow.dispose();
  } finally {
    vi.useRealTimers();
  }
});

test('FeedFlow cancels a pending refresh retry when cleared', async () => {
  vi.useFakeTimers();

  try {
    const stub = createFeedStub([source], [makeArticle('top')]);
    const flow = createFlow(stub.platform, createLocal().platform);
    await flow.open();

    stub.enqueueRefreshErrors(new FeedCallError('unavailable', RETRY_DELAY_SECONDS));
    const refreshing = flow.refresh();

    await vi.advanceTimersByTimeAsync(0);
    expect(stub.state.refreshCalls).toBe(1);
    flow.clear();
    expect(flow.refreshing).toBe(false);
    await vi.advanceTimersByTimeAsync(RETRY_DELAY_MS);
    await refreshing;

    expect(stub.state.refreshCalls).toBe(1);
    expect(flow.status).toBe('restoring');
    flow.dispose();
  } finally {
    vi.useRealTimers();
  }
});

test('FeedFlow cancels a pending refresh retry on dispose', async () => {
  vi.useFakeTimers();

  try {
    const stub = createFeedStub([source], [makeArticle('top')]);
    const flow = createFlow(stub.platform, createLocal().platform);
    await flow.open();

    stub.enqueueRefreshErrors(new FeedCallError('unavailable', RETRY_DELAY_SECONDS));
    const refreshing = flow.refresh();

    await vi.advanceTimersByTimeAsync(0);
    flow.dispose();
    expect(flow.refreshing).toBe(false);
    await vi.advanceTimersByTimeAsync(RETRY_DELAY_MS);
    await refreshing;

    expect(stub.state.refreshCalls).toBe(1);
  } finally {
    vi.useRealTimers();
  }
});

test('FeedFlow ignores an in-flight refresh result after clear', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const deferred = Promise.withResolvers<FeedRefreshOutcome>();

  const platform: FeedPlatform = {
    ...stub.platform,
    refresh: () => deferred.promise,
  };

  const flow = createFlow(platform, createLocal().platform);
  await flow.open();

  const refreshing = flow.refresh();

  expect(flow.refreshing).toBe(true);
  flow.clear();
  deferred.resolve({ failures: [] });
  await refreshing;

  expect(flow.status).toBe('restoring');
  expect(flow.articles).toHaveLength(0);
  expect(flow.refreshing).toBe(false);
  flow.dispose();
});

test('FeedFlow does not retry a refresh when Retry-After is outside the cutoff', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  stub.enqueueRefreshErrors(new FeedCallError('rateLimited', OUTSIDE_CUTOFF_SECONDS));
  await flow.refresh();

  expect(stub.state.refreshCalls).toBe(1);
  expect(flow.banner?.variant).toBe('refresh-error');
  flow.dispose();
});

test('FeedFlow stops retrying once the refresh retry cutoff would be exceeded', async () => {
  vi.useFakeTimers();

  try {
    const stub = createFeedStub([source], [makeArticle('top')]);
    const flow = createFlow(stub.platform, createLocal().platform);
    await flow.open();

    stub.enqueueRefreshErrors(
      new FeedCallError('unavailable', RETRY_CUTOFF_PROBE_SECONDS),
      new FeedCallError('unavailable', RETRY_CUTOFF_PROBE_SECONDS),
    );

    const refreshing = flow.refresh();

    await vi.advanceTimersByTimeAsync(0);
    await vi.advanceTimersByTimeAsync(RETRY_CUTOFF_PROBE_MS);
    await refreshing;

    expect(stub.state.refreshCalls).toBe(EXPECTED_RETRY_CALLS);
    expect(flow.banner?.variant).toBe('refresh-error');
    flow.dispose();
  } finally {
    vi.useRealTimers();
  }
});

test('FeedFlow does not auto-retry an initial snapshot ensure', async () => {
  vi.useFakeTimers();

  try {
    const stub = createFeedStub([source], [makeArticle('top')]);
    stub.setEnsureErrorValue(new FeedCallError('unavailable', 1));
    const flow = createFlow(stub.platform, createLocal().platform);

    await flow.open();
    await vi.advanceTimersByTimeAsync(INITIAL_ENSURE_WAIT_MS);

    expect(stub.state.ensureCalls).toBe(1);
    expect(flow.status).toBe('error');
    flow.dispose();
  } finally {
    vi.useRealTimers();
  }
});

test('FeedFlow surfaces partial refresh failures without up to date feedback', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  stub.setArticles([makeArticle('fresh'), makeArticle('top')]);
  stub.setRefreshFailures([{ category: 'unavailable', sourceId: 'source-1' }]);

  await flow.refresh();

  expect(flow.articles.map((article) => article.articleId)).toEqual(['fresh', 'top']);
  expect(flow.banner?.variant).toBe('refresh-error');
  expect(flow.snackbar).toBeUndefined();
  flow.dispose();
});

test('FeedFlow keeps partial refresh failure feedback when new articles are revealed', async () => {
  const top = makeArticle('top');
  const existing = makeArticle('existing');
  const stub = createFeedStub([source], [top, existing]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  flow.handleScroll(SCROLLED_OFFSET);
  stub.setArticles([makeArticle('fresh'), top, existing]);
  stub.setRefreshFailures([{ category: 'networkFailure', sourceId: 'source-1' }]);

  await flow.refresh();
  expect(flow.banner?.variant).toBe('refresh-error');
  expect(flow.showNewArticles).toBe(true);

  flow.showPendingRefresh();
  expect(flow.banner?.variant).toBe('refresh-error');
  expect(flow.articles[0]?.articleId).toBe('fresh');
  flow.dispose();
});

test('FeedFlow shows the refresh banner when the initial snapshot partially fails', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  stub.setEnsureFailures([{ category: 'unavailable', sourceId: 'source-1' }]);
  const flow = createFlow(stub.platform, createLocal().platform);

  await flow.open();

  expect(flow.status).toBe('ready');
  expect(flow.banner?.variant).toBe('refresh-error');
  expect(flow.articles).toHaveLength(1);
  flow.dispose();
});

test('FeedFlow restores saved pages beyond one thousand cards and keeps the next cursor', async () => {
  const stub = createFeedStub([source], makeArticles(DEEP_RESTORED_COUNT + 1));

  const local = createLocal({
    'feed.view': { loadedCount: DEEP_RESTORED_COUNT, saved: true, scrollTop: 0 },
  });

  const flow = createFlow(stub.platform, local.platform);

  await flow.open();

  expect(flow.articles).toHaveLength(DEEP_RESTORED_COUNT);
  expect(flow.nextCursor).toBe(String(DEEP_RESTORED_COUNT));
  flow.dispose();
});

test('FeedFlow restores a saved view without entering the loading skeleton state', async () => {
  const base = createFeedStub([source], [makeArticle('top')]);
  const deferred = Promise.withResolvers<FeedRefreshOutcome>();

  const platform: FeedPlatform = {
    ...base.platform,
    ensureInitialSnapshot: () => deferred.promise,
    getSources: async () => {
      await deferred.promise;
      return base.platform.getSources();
    },
  };

  const local = createLocal({
    'feed.view': { loadedCount: 1, saved: true, scrollTop: 0 },
  });

  const flow = createFlow(platform, local.platform);

  const opening = flow.open();

  await vi.waitFor(() => {
    expect(flow.status).toBe('restoring');
  });

  deferred.resolve({ failures: [] });
  await opening;
  expect(flow.status).toBe('ready');
  flow.dispose();
});

test('FeedFlow shows up to date feedback when refreshing an empty feed', async () => {
  const stub = createFeedStub([], []);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  await flow.refresh();

  expect(flow.snackbar?.message).toBe(get(i18n).t('cardList.refresh.upToDate'));
  flow.dispose();
});

test('FeedFlow persists the top visible article as the restore anchor', async () => {
  const stub = createFeedStub([source], makeArticles(RESTORED_COUNT));
  const local = createLocal();
  const flow = createFlow(stub.platform, local.platform);
  await flow.open();

  flow.handleScroll(RESTORED_SCROLL, 'article-42');
  flow.dispose();

  expect(local.values()['feed.view']).toEqual({
    anchorArticleId: 'article-42',
    loadedCount: PAGE_SIZE,
    saved: true,
    scrollTop: RESTORED_SCROLL,
  });
});

test('FeedFlow moves the restore target to the new top article after a top refresh', async () => {
  const stub = createFeedStub([source], [makeArticle('old')]);
  const local = createLocal();
  const flow = createFlow(stub.platform, local.platform);
  await flow.open();
  flow.handleScroll(0, 'old');

  stub.setArticles([makeArticle('fresh'), makeArticle('old')]);
  await flow.refresh();

  expect(flow).toMatchObject({ initialAnchorArticleId: 'fresh', initialScrollTop: 0 });
  flow.dispose();

  const reopened = createFlow(stub.platform, local.platform);
  await reopened.open();
  expect(reopened).toMatchObject({ initialAnchorArticleId: 'fresh', initialScrollTop: 0 });
  reopened.dispose();
});

test('FeedFlow clears the restore target when the list is empty and refills at the top', async () => {
  const stub = createFeedStub([source], [makeArticle('read-item', 'read')]);

  const local = createLocal({
    'feed.view': {
      anchorArticleId: 'read-item',
      loadedCount: 3,
      saved: true,
      scrollTop: RESTORED_SCROLL,
    },
  });

  const flow = createFlow(stub.platform, local.platform);
  await flow.open();

  expect(flow).toMatchObject({ initialAnchorArticleId: undefined, initialScrollTop: 0 });

  flow.changeShowRead(true);

  await vi.waitFor(() => {
    expect(flow.articles).toHaveLength(1);
  });

  expect(flow).toMatchObject({ initialAnchorArticleId: undefined, initialScrollTop: 0 });
  flow.dispose();
});

test('FeedFlow ensures the initial snapshot only when no saved view exists', async () => {
  const freshStub = createFeedStub([source], [makeArticle('top')]);
  const fresh = createFlow(freshStub.platform, createLocal().platform);
  await fresh.open();
  expect(freshStub.state.ensureCalls).toBe(1);
  fresh.dispose();

  const restoredStub = createFeedStub([source], [makeArticle('top')]);

  const local = createLocal({
    'feed.view': { loadedCount: 1, saved: true, scrollTop: 0 },
  });

  const restored = createFlow(restoredStub.platform, local.platform);
  await restored.open();
  expect(restoredStub.state.ensureCalls).toBe(0);
  restored.dispose();
});

test('FeedFlow retries the initial snapshot pull after failure', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  stub.setEnsureError(true);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  expect(flow.status).toBe('error');
  expect(stub.state.ensureCalls).toBe(1);
  expect(stub.state.sourceCalls).toBe(0);

  flow.changeShowRead(true);
  expect(flow.status).toBe('error');
  expect(stub.state.sourceCalls).toBe(0);

  stub.setEnsureError(false);
  flow.retryFeed();

  await vi.waitFor(() => {
    expect(flow.status).toBe('ready');
  });

  expect(stub.state.ensureCalls).toBe(RETRIED_ENSURE_CALLS);
  expect(flow.articles).toHaveLength(1);
  flow.dispose();
});

test('FeedFlow retries failed initial snapshot sources through refresh', async () => {
  const stub = createFeedStub([source], []);
  stub.setEnsureFailures([{ category: 'unavailable', sourceId: 'source-1' }]);
  const flow = createFlow(stub.platform, createLocal().platform);

  await flow.open();

  expect(flow.status).toBe('error');
  expect(stub.state.sourceCalls).toBe(1);

  stub.setArticles([makeArticle('fresh')]);
  flow.retryFeed();

  await vi.waitFor(() => {
    expect(flow.status).toBe('ready');
  });

  expect(stub.state.ensureCalls).toBe(1);
  expect(stub.state.refreshCalls).toBe(1);
  expect(flow.articles.map((article) => article.articleId)).toEqual(['fresh']);
  flow.dispose();
});

test('FeedFlow ignores top-bar actions during the initial snapshot pull', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const deferred = Promise.withResolvers<FeedRefreshOutcome>();

  const platform: FeedPlatform = {
    ...stub.platform,
    ensureInitialSnapshot: () => deferred.promise,
  };

  const flow = createFlow(platform, createLocal().platform);
  const opening = flow.open();

  await vi.waitFor(() => {
    expect(flow.status).toBe('loading');
  });

  flow.changeShowRead(true);
  await flow.refresh();

  expect(flow.status).toBe('loading');
  expect(stub.state.refreshCalls).toBe(0);
  expect(flow.articles).toHaveLength(0);

  deferred.resolve({ failures: [] });
  await opening;

  expect(flow.status).toBe('ready');
  expect(flow.articles).toHaveLength(1);
  flow.dispose();
});

test('FeedFlow restores a saved empty view without running the initial ensure again', async () => {
  const stub = createFeedStub([], []);

  const local = createLocal({
    'feed.view': { loadedCount: 0, saved: true, scrollTop: 0 },
  });

  const flow = createFlow(stub.platform, local.platform);

  await flow.open();

  expect(stub.state.ensureCalls).toBe(0);
  expect(flow.status).toBe('ready');
  flow.dispose();
});

test('FeedFlow persists an initialized empty view and restores it without fetching', async () => {
  const stub = createFeedStub([], []);
  const local = createLocal();
  const flow = createFlow(stub.platform, local.platform);

  await flow.open();
  expect(stub.state.ensureCalls).toBe(1);
  flow.dispose();
  expect(local.values()['feed.view']).toMatchObject({ loadedCount: 0, saved: true });

  const reopened = createFlow(stub.platform, local.platform);
  await reopened.open();
  expect(stub.state.ensureCalls).toBe(1);
  reopened.dispose();
});

test('FeedFlow ignores an in-flight initial load after clear', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const deferred = Promise.withResolvers<FeedRefreshOutcome>();

  const platform: FeedPlatform = {
    ...stub.platform,
    ensureInitialSnapshot: () => deferred.promise,
  };

  const flow = createFlow(platform, createLocal().platform);
  const opening = flow.open();

  await vi.waitFor(() => {
    expect(flow.status).toBe('loading');
  });

  flow.clear();
  deferred.resolve({ failures: [] });
  await opening;

  expect(flow).toMatchObject({ articles: [], status: 'restoring' });
  expect(stub.state.sourceCalls).toBe(0);
  flow.dispose();
});

test('FeedFlow ignores an in-flight load-more page after clear', async () => {
  const stub = createFeedStub([source], makeArticles(PAGE_SIZE + 1));
  const deferred = Promise.withResolvers<FeedArticlePage>();
  const base = stub.platform;

  const platform: FeedPlatform = {
    ...base,
    getArticles: (query) =>
      query.cursor === undefined ? base.getArticles(query) : deferred.promise,
  };

  const flow = createFlow(platform, createLocal().platform);
  await flow.open();

  const loading = flow.loadMore();

  await vi.waitFor(() => {
    expect(flow.loadingMore).toBe(true);
  });

  flow.clear();
  deferred.resolve({ items: [makeArticle('page-two')] });
  await loading;

  expect(flow).toMatchObject({ articles: [], loadingMore: false, status: 'restoring' });
  flow.dispose();
});

test('FeedFlow ignores a Show read reload result after clear', async () => {
  const stub = createFeedStub([source], [makeArticle('old')]);
  const deferred = Promise.withResolvers<FeedArticlePage>();
  const base = stub.platform;
  let calls = 0;

  const platform: FeedPlatform = {
    ...base,
    getArticles: (query) => {
      calls += 1;
      return calls === 1 ? base.getArticles(query) : deferred.promise;
    },
  };

  const flow = createFlow(platform, createLocal().platform);
  await flow.open();

  flow.changeShowRead(true);

  await vi.waitFor(() => {
    expect(calls).toBe(SECOND_REQUEST);
  });

  flow.clear();
  deferred.resolve({ items: [makeArticle('reloaded')] });

  await vi.waitFor(() => {
    expect(flow.status).toBe('restoring');
  });

  expect(flow.articles).toEqual([]);
  flow.dispose();
});

test('FeedFlow cancels delayed view persistence on clear', async () => {
  vi.useFakeTimers();

  try {
    const stub = createFeedStub([source], makeArticles(PAGE_SIZE));
    const local = createLocal();
    const flow = createFlow(stub.platform, local.platform);
    await flow.open();

    flow.handleScroll(RESTORED_SCROLL, 'article-42');
    flow.clear();
    await vi.advanceTimersByTimeAsync(VIEW_PERSIST_DELAY_MS + 1);

    expect(local.values()['feed.view']).toEqual({
      loadedCount: PAGE_SIZE,
      saved: true,
      scrollTop: 0,
    });

    flow.dispose();
  } finally {
    vi.useRealTimers();
  }
});

test('FeedFlow anchors a Show read reload to the nearest remaining card', async () => {
  const articles = [
    makeArticle('before'),
    makeArticle('hidden-read', 'read'),
    makeArticle('after'),
  ];

  const stub = createFeedStub([source], articles);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  flow.changeShowRead(true);

  await vi.waitFor(() => {
    expect(flow.articles).toHaveLength(RELOADED_ARTICLES);
  });

  flow.handleScroll(RESTORED_SCROLL, 'hidden-read');
  const { restoreToken } = flow;
  flow.changeShowRead(false);

  await vi.waitFor(() => {
    expect(flow.articles.map((article) => article.articleId)).toEqual(['before', 'after']);
  });

  expect(flow.initialAnchorArticleId).toBe('after');
  expect(flow.initialScrollTop).toBe(RESTORED_SCROLL);
  expect(flow.restoreToken).toBeGreaterThan(restoreToken);
  flow.dispose();
});

test('FeedFlow keeps an explicit refresh result when Show read changes during refresh', async () => {
  const stub = createFeedStub([source], [makeArticle('old')]);
  const deferred = Promise.withResolvers<void>();
  const base = stub.platform;
  let refreshCalls = 0;

  const platform: FeedPlatform = {
    ...base,
    refresh: async () => {
      refreshCalls += 1;
      await deferred.promise;

      stub.setArticles([makeArticle('fresh'), makeArticle('old'), makeArticle('read', 'read')]);

      return { failures: [] };
    },
  };

  const flow = createFlow(platform, createLocal().platform);
  await flow.open();

  const refreshing = flow.refresh();
  expect(refreshCalls).toBe(1);
  expect(flow.refreshing).toBe(true);

  const { restoreToken } = flow;
  flow.changeShowRead(true);

  await vi.waitFor(() => {
    expect(flow.restoreToken).toBe(restoreToken + 1);
  });

  expect(flow.articles.map((article) => article.articleId)).toEqual(['old']);
  expect(flow.refreshing).toBe(true);

  deferred.resolve();
  await refreshing;

  expect(flow.refreshing).toBe(false);
  expect(flow.articles.map((article) => article.articleId)).toEqual(['fresh', 'old', 'read']);
  expect(refreshCalls).toBe(1);
  flow.dispose();
});

test('FeedFlow retries an interrupted refresh after reauthentication completes', async () => {
  const stub = createFeedStub([source], [makeArticle('old')]);
  const onSessionExpired = vi.fn(() => {});
  const flow = createFlow(stub.platform, createLocal().platform, onSessionExpired);
  await flow.open();

  stub.enqueueRefreshErrors(new FeedCallError('sessionExpired'));
  await flow.refresh();
  expect(onSessionExpired).toHaveBeenCalledOnce();
  expect(stub.state.refreshCalls).toBe(1);

  stub.setArticles([makeArticle('fresh'), makeArticle('old')]);
  flow.resumeAfterReauth();

  await vi.waitFor(() => {
    expect(flow.articles[0]?.articleId).toBe('fresh');
  });

  expect(stub.state.refreshCalls).toBe(SECOND_REQUEST);
  expect(flow.banner).toBeUndefined();
  flow.dispose();
});

test('FeedFlow resumes an interrupted initial load after reauthentication completes', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const base = stub.platform;
  const onSessionExpired = vi.fn(() => {});
  let ensureAttempts = 0;

  const platform: FeedPlatform = {
    ...base,
    ensureInitialSnapshot: () => {
      ensureAttempts += 1;

      return ensureAttempts === 1
        ? Promise.reject(new FeedCallError('sessionExpired'))
        : base.ensureInitialSnapshot();
    },
  };

  const flow = createFlow(platform, createLocal().platform, onSessionExpired);
  await flow.open();

  expect(onSessionExpired).toHaveBeenCalledOnce();
  expect(flow.status).toBe('error');
  expect(ensureAttempts).toBe(1);

  flow.resumeAfterReauth();

  await vi.waitFor(() => {
    expect(flow.status).toBe('ready');
  });

  expect(flow.articles.map((article) => article.articleId)).toEqual(['top']);
  expect(ensureAttempts).toBe(SECOND_REQUEST);
  flow.dispose();
});

test('FeedFlow resumes an interrupted Show read reload after reauthentication completes', async () => {
  const stub = createFeedStub([source], [makeArticle('unread'), makeArticle('read', 'read')]);
  const base = stub.platform;
  const onSessionExpired = vi.fn(() => {});
  let articleCalls = 0;

  const platform: FeedPlatform = {
    ...base,
    getArticles: (query) => {
      articleCalls += 1;

      return articleCalls === SECOND_REQUEST
        ? Promise.reject(new FeedCallError('sessionExpired'))
        : base.getArticles(query);
    },
  };

  const flow = createFlow(platform, createLocal().platform, onSessionExpired);
  await flow.open();

  flow.changeShowRead(true);

  await vi.waitFor(() => {
    expect(onSessionExpired).toHaveBeenCalledOnce();
  });

  expect(articleCalls).toBe(SECOND_REQUEST);
  expect(flow.articles.map((article) => article.articleId)).toEqual(['unread']);
  expect(flow.banner?.variant).toBe('refresh-error');

  flow.resumeAfterReauth();

  await vi.waitFor(() => {
    expect(flow.articles).toHaveLength(SECOND_REQUEST);
  });

  expect(flow.articles.map((article) => article.articleId)).toEqual(['unread', 'read']);
  expect(articleCalls).toBe(THIRD_REQUEST);
  expect(flow.banner).toBeUndefined();
  flow.dispose();
});

test('FeedFlow resumes an interrupted load-more page after reauthentication completes', async () => {
  const stub = createFeedStub([source], makeArticles(PAGE_SIZE + 1));
  const base = stub.platform;
  const onSessionExpired = vi.fn(() => {});
  let loadMoreAttempts = 0;

  const platform: FeedPlatform = {
    ...base,
    getArticles: (query) => {
      if (query.cursor === String(PAGE_SIZE)) {
        loadMoreAttempts += 1;

        if (loadMoreAttempts === 1) {
          return Promise.reject(new FeedCallError('sessionExpired'));
        }
      }

      return base.getArticles(query);
    },
  };

  const flow = createFlow(platform, createLocal().platform, onSessionExpired);
  await flow.open();

  await flow.loadMore();

  expect(onSessionExpired).toHaveBeenCalledOnce();
  expect(flow.loadMoreError).toBe(true);
  expect(flow.articles).toHaveLength(PAGE_SIZE);
  expect(loadMoreAttempts).toBe(1);

  flow.resumeAfterReauth();

  await vi.waitFor(() => {
    expect(flow.articles).toHaveLength(PAGE_SIZE + 1);
  });

  expect(flow.loadMoreError).toBe(false);
  expect(loadMoreAttempts).toBe(SECOND_REQUEST);
  flow.dispose();
});

test('FeedFlow resumes concurrent Refresh and Show read reload after reauthentication', async () => {
  const stub = createFeedStub([source], [makeArticle('unread'), makeArticle('read', 'read')]);
  const base = stub.platform;
  const refreshDeferred = Promise.withResolvers<void>();
  const onSessionExpired = vi.fn(() => {});
  let refreshCalls = 0;
  let articleCalls = 0;

  const platform: FeedPlatform = {
    ...base,
    getArticles: (query) => {
      articleCalls += 1;

      return articleCalls === SECOND_REQUEST
        ? Promise.reject(new FeedCallError('sessionExpired'))
        : base.getArticles(query);
    },
    refresh: async () => {
      refreshCalls += 1;

      if (refreshCalls === 1) {
        await refreshDeferred.promise;
        throw new FeedCallError('sessionExpired');
      }

      stub.setArticles([makeArticle('fresh'), makeArticle('unread'), makeArticle('read', 'read')]);

      return { failures: [] };
    },
  };

  const flow = createFlow(platform, createLocal().platform, onSessionExpired);
  await flow.open();

  const refreshing = flow.refresh();
  flow.changeShowRead(true);

  await vi.waitFor(() => {
    expect(onSessionExpired).toHaveBeenCalledOnce();
  });

  refreshDeferred.resolve();
  await refreshing;

  expect(onSessionExpired).toHaveBeenCalledTimes(SECOND_REQUEST);

  flow.resumeAfterReauth();

  await vi.waitFor(() => {
    expect(flow.articles.map((article) => article.articleId)).toEqual(['fresh', 'unread', 'read']);
  });

  expect(refreshCalls).toBe(SECOND_REQUEST);
  expect(articleCalls).toBeGreaterThanOrEqual(THIRD_REQUEST);
  expect(flow.banner).toBeUndefined();
  flow.dispose();
});

test('FeedFlow discards pending reauth retries when the session prompt closes', async () => {
  const stub = createFeedStub([source], [makeArticle('old')]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  stub.enqueueRefreshErrors(new FeedCallError('sessionExpired'));
  await flow.refresh();
  flow.discardPendingReauthResume();
  flow.resumeAfterReauth();

  expect(stub.state.refreshCalls).toBe(1);
  flow.dispose();
});

test('FeedFlow drops pending reauth retry on account clear', async () => {
  const stub = createFeedStub([source], [makeArticle('old')]);
  const flow = createFlow(stub.platform, createLocal().platform);
  await flow.open();

  stub.enqueueRefreshErrors(new FeedCallError('sessionExpired'));
  await flow.refresh();
  flow.clear();
  flow.resumeAfterReauth();

  expect(stub.state.refreshCalls).toBe(1);
  flow.dispose();
});

test('FeedFlow does not persist a stale initial view after clear', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const deferred = Promise.withResolvers<readonly FeedSource[]>();

  const platform: FeedPlatform = {
    ...stub.platform,
    getSources: () => deferred.promise,
  };

  const local = createLocal();
  const flow = createFlow(platform, local.platform);
  const opening = flow.open();

  await vi.waitFor(() => {
    expect(flow.status).toBe('loading');
  });

  flow.clear();
  deferred.resolve([source]);
  await opening;

  expect(local.values()['feed.view']).toBeUndefined();
  expect(flow).toMatchObject({ articles: [], status: 'restoring' });
  flow.dispose();
});

test('FeedFlow ignores an in-flight initial load after dispose', async () => {
  const stub = createFeedStub([source], [makeArticle('top')]);
  const deferred = Promise.withResolvers<FeedRefreshOutcome>();

  const platform: FeedPlatform = {
    ...stub.platform,
    ensureInitialSnapshot: () => deferred.promise,
  };

  const local = createLocal();
  const flow = createFlow(platform, local.platform);
  const opening = flow.open();

  await vi.waitFor(() => {
    expect(flow.status).toBe('loading');
  });

  flow.dispose();
  deferred.resolve({ failures: [] });
  await opening;

  expect(flow.articles).toEqual([]);
  expect(local.values()['feed.view']).toBeUndefined();
  expect(stub.state.sourceCalls).toBe(0);
});
