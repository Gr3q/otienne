// oxlint-disable eslint/max-lines -- FeedFlow keeps the feed view state machine together; snapshot, refresh, and view-restore transitions share one state.
// oxlint-disable eslint/max-params -- Coupled transition inputs stay explicit alongside the state machine.
// oxlint-disable eslint/max-statements -- FeedFlow transitions guard several async state updates per operation.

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
import { toFeedCallError } from './feed-errors';
import type { FeedArticleSummary, FeedPlatform, FeedSource } from './feed-types';
import { DEFAULT_FEED_VIEW_STATE, parseFeedViewState } from './feed-view-state';
import type { FeedViewState } from './feed-view-state';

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

interface FeedFlowOptions {
  readonly showRead: Readonly<ShowReadAccess>;
  readonly onSessionExpired?: (() => void) | undefined;
}

interface RefreshAttempt {
  readonly attempt: number;
  readonly contentGeneration: number;
  readonly refreshGeneration: number;
  readonly retryWaitMs: number;
}

interface ContentOperation {
  readonly generation: number;
  readonly sequence: number;
}

const PAGE_SIZE = 50;
const SCROLL_TOP_THRESHOLD = 24;
const SNACKBAR_DURATION_MS = 2500;
const VIEW_PERSIST_DELAY_MS = 200;
const VIEW_STATE_KEY = 'feed.view';
const NEW_ARTICLE_ENTRY_MS = 320;
const MILLISECONDS_PER_SECOND = 1000;
const REFRESH_RETRY_CUTOFF_MS = 5000;
const REFRESH_MAX_ATTEMPTS = 3;
const NOT_FOUND_INDEX = -1;

const refreshRetryDelayMs = (
  error: unknown,
  attempt: number,
  retryWaitMs: number,
): number | undefined => {
  const callError = toFeedCallError(error);

  if (callError.category !== 'rateLimited' && callError.category !== 'unavailable') {
    return undefined;
  }

  if (callError.retryAfterSeconds === undefined) {
    return undefined;
  }

  const delayMs = callError.retryAfterSeconds * MILLISECONDS_PER_SECOND;

  if (attempt >= REFRESH_MAX_ATTEMPTS || retryWaitMs + delayMs >= REFRESH_RETRY_CUTOFF_MS) {
    return undefined;
  }

  return delayMs;
};

const uniqueArticles = (articles: readonly FeedArticleSummary[]): readonly FeedArticleSummary[] => {
  const seenArticleIds = new Set<string>();

  return articles.filter((article) => {
    if (seenArticleIds.has(article.articleId)) {
      return false;
    }

    seenArticleIds.add(article.articleId);

    return true;
  });
};

const nearestRemainingArticleId = (
  previousArticles: readonly FeedArticleSummary[],
  previousAnchor: string | undefined,
  remainingArticleIds: readonly string[],
): string | undefined => {
  if (previousAnchor === undefined) {
    return undefined;
  }

  const previousIndex = previousArticles.findIndex(
    (article) => article.articleId === previousAnchor,
  );

  if (previousIndex === NOT_FOUND_INDEX) {
    return undefined;
  }

  const next = previousArticles
    .slice(previousIndex + 1)
    .find((article) => remainingArticleIds.includes(article.articleId));

  if (next !== undefined) {
    return next.articleId;
  }

  return previousArticles
    .slice(0, previousIndex)
    .toReversed()
    .find((article) => remainingArticleIds.includes(article.articleId))?.articleId;
};

class FeedFlow {
  sources = $state<readonly FeedSource[]>([]);
  articles = $state<readonly FeedArticleSummary[]>([]);
  status = $state<CardListStatus>('restoring');
  emptyKind = $state<CardListEmptyKind>();
  refreshing = $state(false);
  loadingMore = $state(false);
  loadMoreError = $state(false);
  nextCursor = $state<string>();
  banner = $state<CardListBanner>();
  snackbar = $state<CardListSnackbar>();
  showNewArticles = $state(false);
  scrollToTopToken = $state(0);
  newArticleIds = $state<readonly string[]>([]);
  initialScrollTop = $state(0);
  initialAnchorArticleId = $state<string>();
  restoreToken = $state(0);

  readonly #feed: FeedPlatform;
  readonly #local: LocalStatePlatform;
  readonly #showRead: ShowReadAccess;
  readonly #onSessionExpired: (() => void) | undefined;
  #scrollTop = 0;
  #anchorArticleId: string | undefined = undefined;
  #pendingRefresh = $state<FeedSnapshotView>();
  #pendingRefreshHasFailures = false;
  #persistTimer: ReturnType<typeof setTimeout> | undefined;
  #snackbarTimer: ReturnType<typeof setTimeout> | undefined;
  #newArticleTimer: ReturnType<typeof setTimeout> | undefined;
  #refreshRetryTimer: ReturnType<typeof setTimeout> | undefined;
  #refreshRetryResolve: (() => void) | undefined;
  #generation = 0;
  #snapshotSequence = 0;
  #refreshGeneration = 0;
  #pendingEntryArticleIds: readonly string[] = [];
  #resumeAfterReauth: (() => void)[] = [];
  #errorRetry: 'load' | 'refresh' = 'load';
  #viewLoaded = false;

  constructor(
    feed: Readonly<FeedPlatform>,
    local: Readonly<LocalStatePlatform>,
    options: Readonly<FeedFlowOptions>,
  ) {
    this.#feed = feed;
    this.#local = local;
    this.#showRead = options.showRead;
    this.#onSessionExpired = options.onSessionExpired;
  }

  async open(): Promise<void> {
    await this.#loadFeed();
  }

  clear(): void {
    this.#generation += 1;
    this.#snapshotSequence += 1;
    this.#cancelRefresh();
    this.#cancelPersistTimer();
    this.#resetContent();
    this.#resetTransientState();
    this.#resetSavedView();
    this.#clearNewArticles();
    this.loadingMore = false;
    this.#resumeAfterReauth = [];
    this.snackbar = undefined;
    this.status = 'restoring';
    this.#viewLoaded = false;
  }

  dispose(): void {
    this.#cancelPersistTimer();
    this.#cancelRefresh();

    if (this.#viewLoaded) {
      this.#persistView();
    }

    this.#generation += 1;
    this.#snapshotSequence += 1;
    this.#viewLoaded = false;
    this.#resumeAfterReauth = [];

    if (this.#snackbarTimer !== undefined) {
      clearTimeout(this.#snackbarTimer);
    }

    this.#clearNewArticles();
  }

  handleScroll(nextTop: number, anchorArticleId?: string): void {
    this.#setViewState(nextTop, anchorArticleId);

    if (this.#pendingEntryArticleIds.length > 0 && nextTop <= SCROLL_TOP_THRESHOLD) {
      this.#setNewArticles(this.#pendingEntryArticleIds);
      this.#pendingEntryArticleIds = [];
    }

    this.#cancelPersistTimer();

    const operation = this.#currentOperation();

    this.#persistTimer = setTimeout(() => {
      this.#persistTimer = undefined;
      this.#persistView(operation);
    }, VIEW_PERSIST_DELAY_MS);
  }

  async refresh(): Promise<void> {
    if (this.refreshing || this.status === 'loading' || this.status === 'restoring') {
      return;
    }

    const contentGeneration = this.#generation;
    const refreshGeneration = this.#refreshGeneration;

    this.refreshing = true;

    try {
      await this.#runRefresh(contentGeneration, refreshGeneration);
    } finally {
      if (this.#isCurrent(contentGeneration) && refreshGeneration === this.#refreshGeneration) {
        this.refreshing = false;
      }
    }
  }

  async loadMore(): Promise<void> {
    if (this.loadingMore || this.loadMoreError || this.nextCursor === undefined) {
      return;
    }

    const operation = this.#currentOperation();

    this.loadingMore = true;

    try {
      await this.#appendNextPage(operation);
    } catch (error) {
      if (!this.#isCurrentOperation(operation)) {
        return;
      }

      this.#notifySessionExpired(error, () => {
        this.retryLoadMore();
      });

      this.loadMoreError = true;
    } finally {
      if (this.#isCurrentOperation(operation)) {
        this.loadingMore = false;
      }
    }
  }

  retryLoadMore(): void {
    this.loadMoreError = false;
    void this.loadMore();
  }

  resumeAfterReauth(): void {
    const resumes = this.#resumeAfterReauth;

    this.#resumeAfterReauth = [];

    for (const resume of resumes) {
      resume();
    }
  }

  discardPendingReauthResume(): void {
    this.#resumeAfterReauth = [];
  }

  showPendingRefresh(): void {
    const pendingRefresh = this.#pendingRefresh;

    if (pendingRefresh === undefined) {
      return;
    }

    const operation = this.#beginSnapshotOperation();
    this.#applyPendingRefresh(pendingRefresh, this.#pendingRefreshHasFailures, operation);
  }

  #applyPendingRefresh(
    pendingRefresh: FeedSnapshotView,
    hasFailures: boolean,
    operation: Readonly<ContentOperation>,
  ): void {
    const addedArticleIds = this.#addedArticleIds(pendingRefresh);
    this.#applySnapshot(pendingRefresh);
    this.#pendingEntryArticleIds = addedArticleIds;
    this.#setViewState(0);
    this.scrollToTopToken += 1;
    this.snackbar = undefined;

    if (hasFailures) {
      this.#showRefreshError();
    }

    this.#persistView(operation);
  }

  changeShowRead(next: boolean): void {
    if (this.status === 'loading' || this.status === 'restoring' || this.status === 'error') {
      return;
    }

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

  #beginSnapshotOperation(): ContentOperation {
    this.#snapshotSequence += 1;
    this.loadingMore = false;
    return this.#currentOperation();
  }

  #currentOperation(): ContentOperation {
    return { generation: this.#generation, sequence: this.#snapshotSequence };
  }

  #isCurrent(generation: number): boolean {
    return generation === this.#generation;
  }

  #isCurrentOperation(operation: Readonly<ContentOperation>): boolean {
    return this.#isCurrent(operation.generation) && operation.sequence === this.#snapshotSequence;
  }

  #cancelPersistTimer(): void {
    if (this.#persistTimer !== undefined) {
      clearTimeout(this.#persistTimer);
      this.#persistTimer = undefined;
    }
  }

  #cancelRefresh(): void {
    this.#refreshGeneration += 1;
    this.refreshing = false;

    if (this.#refreshRetryTimer !== undefined) {
      clearTimeout(this.#refreshRetryTimer);
      this.#refreshRetryTimer = undefined;
    }

    const resolve = this.#refreshRetryResolve;

    this.#refreshRetryResolve = undefined;
    resolve?.();
  }

  #isCurrentRefresh(refreshAttempt: Readonly<RefreshAttempt>): boolean {
    return (
      this.#isCurrent(refreshAttempt.contentGeneration) &&
      refreshAttempt.refreshGeneration === this.#refreshGeneration
    );
  }

  #waitForRetry(delayMs: number): Promise<void> {
    return new Promise((resolve) => {
      this.#refreshRetryResolve = resolve;

      this.#refreshRetryTimer = setTimeout(() => {
        this.#refreshRetryTimer = undefined;
        this.#refreshRetryResolve = undefined;
        resolve();
      }, delayMs);
    });
  }

  async #runRefresh(contentGeneration: number, refreshGeneration: number): Promise<void> {
    this.banner = undefined;
    this.snackbar = undefined;

    await this.#attemptRefresh({
      attempt: 1,
      contentGeneration,
      refreshGeneration,
      retryWaitMs: 0,
    });
  }

  async #attemptRefresh(refreshAttempt: RefreshAttempt): Promise<void> {
    if (!this.#isCurrentRefresh(refreshAttempt)) {
      return;
    }

    try {
      const outcome = await this.#feed.refresh();

      if (this.#isCurrentRefresh(refreshAttempt)) {
        await this.#finishRefresh(outcome.failures.length > 0, refreshAttempt);
      }
    } catch (error) {
      await this.#retryRefresh(refreshAttempt, error);
    }
  }

  async #retryRefresh(refreshAttempt: RefreshAttempt, error: unknown): Promise<void> {
    if (!this.#isCurrentRefresh(refreshAttempt)) {
      return;
    }

    const delayMs = this.#refreshRetryDelay(refreshAttempt, error);

    if (delayMs === undefined) {
      this.#handleRefreshFailure(refreshAttempt.contentGeneration);
      return;
    }

    await this.#waitForRetry(delayMs);

    await this.#attemptRefresh({
      ...refreshAttempt,
      attempt: refreshAttempt.attempt + 1,
      retryWaitMs: refreshAttempt.retryWaitMs + delayMs,
    });
  }

  #refreshRetryDelay(refreshAttempt: RefreshAttempt, error: unknown): number | undefined {
    if (this.#notifySessionExpired(error, () => void this.refresh())) {
      return undefined;
    }

    return refreshRetryDelayMs(error, refreshAttempt.attempt, refreshAttempt.retryWaitMs);
  }

  async #finishRefresh(
    hasFailures: boolean,
    refreshAttempt: Readonly<RefreshAttempt>,
  ): Promise<void> {
    const previousTop = this.articles[0]?.articleId;
    const targetCount = Math.max(this.articles.length, PAGE_SIZE);
    const operation = this.#beginSnapshotOperation();
    const snapshot = await this.#loadSnapshot(targetCount);

    if (!this.#isCurrentRefresh(refreshAttempt) || !this.#isCurrentOperation(operation)) {
      return;
    }

    this.#completeRefresh(snapshot, previousTop, hasFailures, operation);
  }

  #completeRefresh(
    snapshot: FeedSnapshotView,
    previousTop: string | undefined,
    hasFailures: boolean,
    operation: Readonly<ContentOperation>,
  ): void {
    if (hasFailures && this.articles.length === 0 && snapshot.articles.length === 0) {
      this.#errorRetry = 'refresh';
      this.status = 'error';
      return;
    }

    this.#applyRefreshResult(snapshot, previousTop, hasFailures, operation);
    this.status = 'ready';
  }

  async #loadFeed(): Promise<void> {
    this.#cancelRefresh();
    this.#generation += 1;
    const operation = this.#beginSnapshotOperation();
    this.banner = undefined;

    try {
      const snapshotUsable = await this.#loadSavedContent(operation);

      if (!this.#isCurrentOperation(operation)) {
        return;
      }

      if (!snapshotUsable) {
        this.#errorRetry = 'refresh';
        this.status = 'error';
        return;
      }

      this.status = 'ready';
    } catch (error) {
      if (!this.#isCurrentOperation(operation)) {
        return;
      }

      this.#handleLoadFailure(error);
    }
  }

  #handleLoadFailure(error: unknown): void {
    this.#notifySessionExpired(error, () => {
      void this.#loadFeed();
    });

    this.#errorRetry = 'load';
    this.status = 'error';
  }

  async #loadSavedContent(operation: Readonly<ContentOperation>): Promise<boolean> {
    const saved = await this.#loadSavedView();

    if (!this.#isCurrentOperation(operation)) {
      return false;
    }

    this.status = saved.saved ? 'restoring' : 'loading';

    const initialFailures = await this.#initialFailures(saved);

    if (!this.#isCurrentOperation(operation)) {
      return false;
    }

    const snapshot = await this.#loadSnapshot(Math.max(saved.loadedCount, PAGE_SIZE));

    if (!this.#isCurrentOperation(operation)) {
      return false;
    }

    return this.#applyLoadedSnapshot(saved, snapshot, initialFailures, operation);
  }

  #applyLoadedSnapshot(
    saved: Readonly<FeedViewState>,
    snapshot: FeedSnapshotView,
    initialFailures: number,
    operation: Readonly<ContentOperation>,
  ): boolean {
    const entryArticleIds = saved.saved
      ? []
      : snapshot.articles.map((article) => article.articleId);

    if (initialFailures > 0 && snapshot.articles.length === 0) {
      return false;
    }

    this.#setViewState(saved.scrollTop, saved.anchorArticleId);
    this.#applySnapshot(snapshot, entryArticleIds);

    if (initialFailures > 0) {
      this.#showRefreshError();
    }

    this.#persistView(operation);
    return true;
  }

  async #initialFailures(saved: Readonly<FeedViewState>): Promise<number> {
    if (saved.saved) {
      return 0;
    }

    const outcome = await this.#feed.ensureInitialSnapshot();
    return outcome.failures.length;
  }

  async #loadSavedView(): Promise<FeedViewState> {
    try {
      const preferences = await this.#local.getPreferences();
      const saved = parseFeedViewState(preferences.values[VIEW_STATE_KEY]);

      return {
        ...(saved.anchorArticleId === undefined ? {} : { anchorArticleId: saved.anchorArticleId }),
        loadedCount: saved.loadedCount,
        saved: saved.saved,
        scrollTop: saved.scrollTop,
      };
    } catch {
      return {
        loadedCount: DEFAULT_FEED_VIEW_STATE.loadedCount,
        saved: DEFAULT_FEED_VIEW_STATE.saved,
        scrollTop: DEFAULT_FEED_VIEW_STATE.scrollTop,
      };
    }
  }

  async #fetchPages(request: Readonly<FetchPagesRequest>): Promise<LoadedPages> {
    const { cursor, items = [], showReadNow, targetCount } = request;

    if (items.length >= targetCount) {
      return cursor === undefined ? { items } : { items, nextCursor: cursor };
    }

    const remaining = targetCount - items.length;

    const page = await this.#feed.getArticles({
      ...(cursor === undefined ? {} : { cursor }),
      limit: Math.min(PAGE_SIZE, remaining),
      showRead: showReadNow,
    });

    const nextItems = uniqueArticles([...items, ...page.items]);

    if (page.nextCursor === undefined || page.items.length === 0) {
      return { items: nextItems };
    }

    return this.#fetchPages({
      cursor: page.nextCursor,
      items: nextItems,
      showReadNow,
      targetCount,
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

  #applySnapshot(snapshot: FeedSnapshotView, entryArticleIds: readonly string[] = []): void {
    this.#cancelPersistTimer();
    this.#replaceContent(snapshot);
    this.#resetTransientState();
    this.#setNewArticles(entryArticleIds);
    this.#viewLoaded = true;

    if (snapshot.articles.length === 0) {
      this.#setViewState(0);
    }
  }

  #resetContent(): void {
    this.sources = [];
    this.articles = [];
    this.emptyKind = undefined;
    this.nextCursor = undefined;
  }

  #replaceContent(snapshot: FeedSnapshotView): void {
    const {
      articles: nextArticles,
      emptyKind: nextEmptyKind,
      nextCursor: nextPageCursor,
      sources: nextSources,
    } = snapshot;

    this.sources = nextSources;
    this.articles = uniqueArticles(nextArticles);
    this.emptyKind = nextEmptyKind;
    this.nextCursor = nextPageCursor;
  }

  #setViewState(scrollTop: number, anchorArticleId?: string): void {
    this.#scrollTop = scrollTop;
    this.#anchorArticleId = anchorArticleId;
    this.initialScrollTop = scrollTop;
    this.initialAnchorArticleId = anchorArticleId;
  }

  #resetSavedView(): void {
    this.#setViewState(0);
  }

  #resetTransientState(): void {
    this.loadMoreError = false;
    this.showNewArticles = false;
    this.#pendingRefresh = undefined;
    this.#pendingRefreshHasFailures = false;
    this.#pendingEntryArticleIds = [];
    this.banner = undefined;
  }

  #persistView(operation: Readonly<ContentOperation> = this.#currentOperation()): void {
    if (!this.#isCurrentOperation(operation)) {
      return;
    }

    void this.#local
      .setPreference(VIEW_STATE_KEY, {
        ...(this.#anchorArticleId === undefined ? {} : { anchorArticleId: this.#anchorArticleId }),
        loadedCount: this.articles.length,
        saved: true,
        scrollTop: this.#scrollTop,
      })
      .catch(() => false);
  }

  async #reloadVisibleFeed(): Promise<void> {
    const operation = this.#beginSnapshotOperation();
    const previousArticles = this.articles;
    const previousAnchor = this.#anchorArticleId;
    const previousScrollTop = this.#scrollTop;

    try {
      const targetCount = Math.max(this.articles.length, PAGE_SIZE);
      const snapshot = await this.#loadSnapshot(targetCount);

      if (!this.#isCurrentOperation(operation)) {
        return;
      }

      this.#applySnapshot(snapshot);
      this.#restoreReloadAnchor(snapshot, previousArticles, previousAnchor, previousScrollTop);
      this.restoreToken += 1;
      this.#persistView(operation);
      this.status = 'ready';
    } catch (error) {
      if (!this.#isCurrentOperation(operation)) {
        return;
      }

      this.#notifySessionExpired(error, () => {
        void this.#reloadVisibleFeed();
      });

      this.banner = { onretry: () => void this.#reloadVisibleFeed(), variant: 'refresh-error' };
    }
  }

  #restoreReloadAnchor(
    snapshot: FeedSnapshotView,
    previousArticles: readonly FeedArticleSummary[],
    previousAnchor: string | undefined,
    previousScrollTop: number,
  ): void {
    if (snapshot.articles.length === 0) {
      this.#setViewState(0);
      return;
    }

    const remainingArticleIds = snapshot.articles.map((article) => article.articleId);

    if (previousAnchor !== undefined && remainingArticleIds.includes(previousAnchor)) {
      this.#setViewState(previousScrollTop, previousAnchor);
      return;
    }

    const anchorArticleId = nearestRemainingArticleId(
      previousArticles,
      previousAnchor,
      remainingArticleIds,
    );

    if (anchorArticleId === undefined) {
      this.#setViewState(0);
      return;
    }

    this.#setViewState(previousScrollTop, anchorArticleId);
  }

  #notifySessionExpired(error: unknown, resumeAfterReauth?: () => void): boolean {
    if (toFeedCallError(error).category !== 'sessionExpired') {
      return false;
    }

    if (resumeAfterReauth !== undefined) {
      this.#resumeAfterReauth.push(resumeAfterReauth);
    }

    this.#onSessionExpired?.();
    return true;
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

  #showRefreshError(): void {
    this.banner = { onretry: () => void this.refresh(), variant: 'refresh-error' };
  }

  #handleRefreshFailure(generation: number): void {
    if (!this.#isCurrent(generation)) {
      return;
    }

    if (this.articles.length === 0) {
      this.#errorRetry = 'refresh';
      this.status = 'error';
      return;
    }

    this.#showRefreshError();
  }

  #applyRefreshResult(
    snapshot: FeedSnapshotView,
    previousTop: string | undefined,
    hasFailures: boolean,
    operation: Readonly<ContentOperation>,
  ): void {
    const topChanged = snapshot.articles[0]?.articleId !== previousTop;

    if (this.#shouldDeferRefresh(topChanged)) {
      this.#deferRefresh(snapshot, hasFailures);
      return;
    }

    this.#finishCurrentRefresh(snapshot, topChanged, hasFailures, operation);
  }

  #deferRefresh(snapshot: FeedSnapshotView, hasFailures: boolean): void {
    this.#pendingRefresh = snapshot;
    this.#pendingRefreshHasFailures = hasFailures;
    this.showNewArticles = true;

    if (hasFailures) {
      this.#showRefreshError();
    }
  }

  #finishCurrentRefresh(
    snapshot: FeedSnapshotView,
    topChanged: boolean,
    hasFailures: boolean,
    operation: Readonly<ContentOperation>,
  ): void {
    this.#applyCurrentRefresh(snapshot, topChanged, operation);

    if (hasFailures) {
      this.#showRefreshError();
      return;
    }

    if (!topChanged) {
      this.#showSnackbar(get(i18n).t('cardList.refresh.upToDate'));
    }
  }

  #applyCurrentRefresh(
    snapshot: FeedSnapshotView,
    topChanged: boolean,
    operation: Readonly<ContentOperation>,
  ): void {
    const addedArticleIds = this.#addedArticleIds(snapshot);

    if (topChanged) {
      this.#setViewState(this.#scrollTop, snapshot.articles[0]?.articleId);
    }

    this.#applySnapshot(snapshot, addedArticleIds);
    this.#persistView(operation);
  }

  #addedArticleIds(snapshot: FeedSnapshotView): readonly string[] {
    const existingIds = new Set(this.articles.map((article) => article.articleId));

    return snapshot.articles
      .map((article) => article.articleId)
      .filter((articleId) => !existingIds.has(articleId));
  }

  #setNewArticles(articleIds: readonly string[]): void {
    this.#clearNewArticles();
    this.newArticleIds = articleIds;

    if (articleIds.length === 0) {
      return;
    }

    this.#newArticleTimer = setTimeout(() => {
      this.#newArticleTimer = undefined;
      this.newArticleIds = [];
    }, NEW_ARTICLE_ENTRY_MS);
  }

  #clearNewArticles(): void {
    if (this.#newArticleTimer !== undefined) {
      clearTimeout(this.#newArticleTimer);
      this.#newArticleTimer = undefined;
    }

    this.newArticleIds = [];
  }

  #shouldDeferRefresh(topChanged: boolean): boolean {
    return this.articles.length > 0 && topChanged && this.#scrollTop > SCROLL_TOP_THRESHOLD;
  }

  async #appendNextPage(operation: Readonly<ContentOperation>): Promise<void> {
    const page = await this.#feed.getArticles({
      ...(this.nextCursor === undefined ? {} : { cursor: this.nextCursor }),
      limit: PAGE_SIZE,
      showRead: this.#showRead.get(),
    });

    if (!this.#isCurrentOperation(operation)) {
      return;
    }

    this.articles = uniqueArticles([...this.articles, ...page.items]);
    this.nextCursor = page.nextCursor;
    this.loadMoreError = false;
    this.#persistView(operation);
  }
}

export { FeedFlow };

export type { FeedFlowOptions, FeedSnapshotView, ShowReadAccess };
