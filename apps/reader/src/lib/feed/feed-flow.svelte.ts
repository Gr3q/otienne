// oxlint-disable eslint/max-lines -- FeedFlow keeps the feed view state machine together; snapshot, refresh, and view-restore transitions share one state.

import { get } from 'svelte/store';
import type {
  CardListBanner,
  CardListEmptyAction,
  CardListEmptyKind,
  CardListSnackbar,
  CardListStatus,
} from '../components/blocks/types';
import { i18n } from '../i18n';
import type { LocalStatePlatform } from '../platform/local-state-platform';
import type { FeedArticleSummary, FeedPlatform, FeedSource } from './feed-types';
import { DEFAULT_FEED_VIEW_STATE, parseFeedViewState } from './feed-view-state';

interface FeedSnapshotView {
  readonly sources: readonly FeedSource[];
  readonly articles: readonly FeedArticleSummary[];
  readonly nextCursor?: string;
  readonly emptyKind?: CardListEmptyKind;
}

interface LoadedPages {
  readonly items: readonly FeedArticleSummary[];
  readonly nextCursor?: string;
}

interface FetchPagesRequest {
  readonly targetCount: number;
  readonly showReadNow: boolean;
  readonly cursor?: string;
  readonly items?: readonly FeedArticleSummary[];
}

interface ShowReadAccess {
  get: () => boolean;
  set: (value: boolean) => void;
}

interface SavedView {
  readonly loadedCount: number;
  readonly scrollTop: number;
}

const PAGE_SIZE = 50;
const MAX_LOAD_COUNT = 1000;
const SCROLL_TOP_THRESHOLD = 24;
const SNACKBAR_DURATION_MS = 2500;
const VIEW_PERSIST_DELAY_MS = 200;
const VIEW_STATE_KEY = 'feed.view';

class FeedFlow {
  sources = $state<readonly FeedSource[]>([]);
  articles = $state<readonly FeedArticleSummary[]>([]);
  status = $state<CardListStatus>('loading');
  emptyKind = $state<CardListEmptyKind>();
  refreshing = $state(false);
  loadingMore = $state(false);
  loadMoreError = $state(false);
  nextCursor = $state<string>();
  banner = $state<CardListBanner>();
  snackbar = $state<CardListSnackbar>();
  showNewArticles = $state(false);
  scrollToTopToken = $state(0);
  initialScrollTop = $state(0);
  now = $state(Date.now());

  readonly #feed: FeedPlatform;
  readonly #local: LocalStatePlatform;
  readonly #showRead: ShowReadAccess;
  #scrollTop = 0;
  #pendingRefresh = $state<FeedSnapshotView>();
  #persistTimer: ReturnType<typeof setTimeout> | undefined;
  #snackbarTimer: ReturnType<typeof setTimeout> | undefined;
  #errorRetry: 'load' | 'refresh' = 'load';
  #viewLoaded = false;

  constructor(
    feed: Readonly<FeedPlatform>,
    local: Readonly<LocalStatePlatform>,
    showRead: Readonly<ShowReadAccess>,
  ) {
    this.#feed = feed;
    this.#local = local;
    this.#showRead = showRead;
  }

  async open(): Promise<void> {
    await this.#loadFeed();
  }

  clear(): void {
    this.sources = [];
    this.articles = [];
    this.emptyKind = undefined;
    this.nextCursor = undefined;
    this.#resetTransientState();
    this.snackbar = undefined;
    this.#scrollTop = 0;
    this.initialScrollTop = 0;
    this.#viewLoaded = false;
  }

  dispose(): void {
    if (this.#persistTimer !== undefined) {
      clearTimeout(this.#persistTimer);
    }

    if (this.#snackbarTimer !== undefined) {
      clearTimeout(this.#snackbarTimer);
    }

    if (this.#viewLoaded) {
      this.#persistView();
    }
  }

  handleScroll(nextTop: number): void {
    this.#scrollTop = nextTop;

    if (this.#persistTimer !== undefined) {
      clearTimeout(this.#persistTimer);
    }

    this.#persistTimer = setTimeout(() => {
      this.#persistTimer = undefined;
      this.#persistView();
    }, VIEW_PERSIST_DELAY_MS);
  }

  async refresh(): Promise<void> {
    if (this.refreshing) {
      return;
    }

    this.refreshing = true;

    try {
      await this.#runRefresh();
    } finally {
      this.refreshing = false;
    }
  }

  async loadMore(): Promise<void> {
    if (this.loadingMore || this.loadMoreError || this.nextCursor === undefined) {
      return;
    }

    this.loadingMore = true;

    try {
      await this.#appendNextPage();
    } catch {
      this.loadMoreError = true;
    } finally {
      this.loadingMore = false;
    }
  }

  retryLoadMore(): void {
    this.loadMoreError = false;
    void this.loadMore();
  }

  showPendingRefresh(): void {
    if (this.#pendingRefresh === undefined) {
      return;
    }

    this.#applySnapshot(this.#pendingRefresh);
    this.#scrollTop = 0;
    this.scrollToTopToken += 1;
    this.snackbar = undefined;
    this.#persistView();
  }

  changeShowRead(next: boolean): void {
    this.#showRead.set(next);
    void this.#reloadVisibleFeed();
  }

  handleEmptyAction(action: CardListEmptyAction): void {
    if (action === 'refresh') {
      void this.refresh();
      return;
    }

    if (action === 'show-read') {
      this.changeShowRead(true);
    }
  }

  retryFeed(): void {
    if (this.#errorRetry === 'refresh') {
      void this.refresh();
      return;
    }

    void this.#loadFeed();
  }

  async #runRefresh(): Promise<void> {
    this.banner = undefined;
    this.snackbar = undefined;

    try {
      await this.#feed.refresh();

      const previousTop = this.articles[0]?.articleId;
      const targetCount = Math.max(this.articles.length, PAGE_SIZE);
      const snapshot = await this.#loadSnapshot(targetCount);

      this.#applyRefreshResult(snapshot, previousTop);
      this.status = 'ready';
    } catch {
      this.#handleRefreshFailure();
    }
  }

  async #loadFeed(): Promise<void> {
    this.status = 'loading';
    this.banner = undefined;

    try {
      await this.#loadFeedContent();
      this.status = 'ready';
    } catch {
      this.#errorRetry = 'load';
      this.status = 'error';
    }
  }

  async #loadFeedContent(): Promise<void> {
    const saved = await this.#loadSavedView();
    const snapshot = await this.#loadSnapshot(Math.max(saved.loadedCount, PAGE_SIZE));
    this.initialScrollTop = saved.scrollTop;
    this.#scrollTop = saved.scrollTop;
    this.#applySnapshot(snapshot);
  }

  async #loadSavedView(): Promise<SavedView> {
    try {
      const preferences = await this.#local.getPreferences();
      const saved = parseFeedViewState(preferences.values[VIEW_STATE_KEY]);
      return { loadedCount: saved.loadedCount, scrollTop: saved.scrollTop };
    } catch {
      return {
        loadedCount: DEFAULT_FEED_VIEW_STATE.loadedCount,
        scrollTop: DEFAULT_FEED_VIEW_STATE.scrollTop,
      };
    }
  }

  async #fetchPages(request: Readonly<FetchPagesRequest>): Promise<LoadedPages> {
    const { cursor, items = [], showReadNow, targetCount } = request;
    const target = Math.min(targetCount, MAX_LOAD_COUNT);

    if (items.length >= target) {
      return cursor === undefined ? { items } : { items, nextCursor: cursor };
    }

    const remaining = target - items.length;

    const page = await this.#feed.getArticles({
      ...(cursor === undefined ? {} : { cursor }),
      limit: Math.min(PAGE_SIZE, remaining),
      showRead: showReadNow,
    });

    const nextItems = [...items, ...page.items];

    if (page.nextCursor === undefined || page.items.length === 0) {
      return { items: nextItems };
    }

    return this.#fetchPages({
      cursor: page.nextCursor,
      items: nextItems,
      showReadNow,
      targetCount: target,
    });
  }

  async #resolveEmptyKind(
    loadedSources: readonly FeedSource[],
    loadedArticles: readonly FeedArticleSummary[],
    showReadNow: boolean,
  ): Promise<CardListEmptyKind | undefined> {
    if (loadedArticles.length > 0) {
      return undefined;
    }

    if (loadedSources.length === 0) {
      return 'feed-no-sources';
    }

    if (showReadNow) {
      return 'feed-no-articles';
    }

    const anyArticles = await this.#feed.getArticles({ limit: 1, showRead: true });
    return anyArticles.items.length > 0 ? 'feed-caught-up' : 'feed-waiting';
  }

  async #loadSnapshot(targetCount: number): Promise<FeedSnapshotView> {
    const showReadNow = this.#showRead.get();

    const [loadedSources, loaded] = await Promise.all([
      this.#feed.getSources(),
      this.#fetchPages({ showReadNow, targetCount }),
    ]);

    const resolvedEmptyKind = await this.#resolveEmptyKind(
      loadedSources,
      loaded.items,
      showReadNow,
    );

    return {
      articles: loaded.items,
      ...(resolvedEmptyKind === undefined ? {} : { emptyKind: resolvedEmptyKind }),
      ...(loaded.nextCursor === undefined ? {} : { nextCursor: loaded.nextCursor }),
      sources: loadedSources,
    };
  }

  #applySnapshot(snapshot: FeedSnapshotView): void {
    this.#replaceContent(snapshot);
    this.#resetTransientState();
    this.now = Date.now();
    this.#viewLoaded = true;
    this.#persistView();
  }

  #replaceContent(snapshot: FeedSnapshotView): void {
    const {
      articles: nextArticles,
      emptyKind: nextEmptyKind,
      nextCursor: nextPageCursor,
      sources: nextSources,
    } = snapshot;

    this.sources = nextSources;
    this.articles = nextArticles;
    this.emptyKind = nextEmptyKind;
    this.nextCursor = nextPageCursor;
  }

  #resetTransientState(): void {
    this.loadMoreError = false;
    this.showNewArticles = false;
    this.#pendingRefresh = undefined;
    this.banner = undefined;
  }

  #persistView(): void {
    void this.#local
      .setPreference(VIEW_STATE_KEY, {
        loadedCount: this.articles.length,
        scrollTop: this.#scrollTop,
      })
      .catch(() => false);
  }

  async #reloadVisibleFeed(): Promise<void> {
    try {
      const targetCount = Math.max(this.articles.length, PAGE_SIZE);
      const snapshot = await this.#loadSnapshot(targetCount);
      this.#applySnapshot(snapshot);
      this.status = 'ready';
    } catch {
      this.banner = { onretry: () => void this.#reloadVisibleFeed(), variant: 'refresh-error' };
    }
  }

  #showSnackbar(message: string): void {
    if (this.#snackbarTimer !== undefined) {
      clearTimeout(this.#snackbarTimer);
    }

    this.snackbar = { message };

    this.#snackbarTimer = setTimeout(() => {
      this.#snackbarTimer = undefined;
      this.snackbar = undefined;
    }, SNACKBAR_DURATION_MS);
  }

  #handleRefreshFailure(): void {
    if (this.articles.length === 0) {
      this.#errorRetry = 'refresh';
      this.status = 'error';
      return;
    }

    this.banner = { onretry: () => void this.refresh(), variant: 'refresh-error' };
  }

  #applyRefreshResult(snapshot: FeedSnapshotView, previousTop: string | undefined): void {
    const topChanged = snapshot.articles[0]?.articleId !== previousTop;

    if (this.#shouldDeferRefresh(topChanged)) {
      this.#pendingRefresh = snapshot;
      this.showNewArticles = true;
      return;
    }

    this.#applySnapshot(snapshot);

    if (previousTop !== undefined && !topChanged) {
      this.#showSnackbar(get(i18n).t('cardList.refresh.upToDate'));
    }
  }

  #shouldDeferRefresh(topChanged: boolean): boolean {
    return this.articles.length > 0 && topChanged && this.#scrollTop > SCROLL_TOP_THRESHOLD;
  }

  async #appendNextPage(): Promise<void> {
    const page = await this.#feed.getArticles({
      ...(this.nextCursor === undefined ? {} : { cursor: this.nextCursor }),
      limit: PAGE_SIZE,
      showRead: this.#showRead.get(),
    });

    this.articles = [...this.articles, ...page.items];
    this.nextCursor = page.nextCursor;
    this.loadMoreError = false;
    this.now = Date.now();
    this.#persistView();
  }
}

export { FeedFlow };

export type { FeedSnapshotView, ShowReadAccess };
