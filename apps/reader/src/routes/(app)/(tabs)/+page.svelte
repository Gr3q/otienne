<script lang="ts">
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import { identityInitial } from '../../../lib/auth/display';
  import CardList from '../../../lib/components/blocks/card-list.svelte';
  import type {
    ArticleCardData,
    CardListBanner,
    CardListEmptyAction,
    CardListEmptyKind,
    CardListStatus,
  } from '../../../lib/components/blocks/types';
  import { toArticleCardData } from '../../../lib/feed/feed-cards';
  import type { FeedArticleSummary, FeedSource } from '../../../lib/feed/feed-types';
  import { i18n } from '../../../lib/i18n';
  import { openOverlay } from '../../../lib/platform/app-navigation';
  import { createTauriFeedPlatform } from '../../../lib/platform/tauri-feed';

  const PAGE_SIZE = 50;

  const feed = createTauriFeedPlatform();
  const flow = useAuthFlow();

  let sources = $state<readonly FeedSource[]>([]);
  let articles = $state<readonly FeedArticleSummary[]>([]);
  let status = $state<CardListStatus>('loading');
  let emptyKind = $state<CardListEmptyKind>();
  let refreshing = $state(false);
  let loadingMore = $state(false);
  let nextCursor = $state<string>();
  let banner = $state<CardListBanner>();
  let now = $state(Date.now());
  let loadedAccount = '';

  const activeSession = $derived(flow.snapshot.activeSession);

  const showRead = $derived(flow.showReadByTab.feed);

  const cards: ArticleCardData[] = $derived(
    articles.map((article) => toArticleCardData(article, sources, now)),
  );

  const accountInitial = $derived(
    activeSession === undefined
      ? undefined
      : identityInitial(activeSession.identity, $i18n.t('topBar.accountInitialFallback')),
  );

  const resolveEmptyKind = async (
    loadedSources: readonly FeedSource[],
    loadedArticles: readonly FeedArticleSummary[],
    currentShowRead: boolean,
  ): Promise<CardListEmptyKind | undefined> => {
    if (loadedArticles.length > 0) {
      return undefined;
    }

    if (loadedSources.length === 0) {
      return 'feed-no-sources';
    }

    if (currentShowRead) {
      return 'feed-no-articles';
    }

    const anyArticles = await feed.getArticles({ limit: 1, showRead: true });

    return anyArticles.items.length > 0 ? 'feed-caught-up' : 'feed-waiting';
  };

  const currentShowRead = (): boolean => {
    const { feed: feedTabShowRead } = flow.showReadByTab;
    return feedTabShowRead;
  };

  const clearFeed = (): void => {
    sources = [];
    articles = [];
    emptyKind = undefined;
    nextCursor = undefined;
  };

  const loadFirstPage = async (): Promise<void> => {
    const showReadNow = currentShowRead();

    const [loadedSources, page] = await Promise.all([
      feed.getSources(),
      feed.getArticles({ limit: PAGE_SIZE, showRead: showReadNow }),
    ]);

    const resolvedEmptyKind = await resolveEmptyKind(loadedSources, page.items, showReadNow);

    sources = loadedSources;
    articles = page.items;
    ({ nextCursor } = page);
    emptyKind = resolvedEmptyKind;
    now = Date.now();
  };

  const loadFeed = async (): Promise<void> => {
    status = 'loading';
    banner = undefined;

    try {
      await loadFirstPage();
      status = 'ready';
    } catch {
      status = 'error';
    }
  };

  const reloadVisibleFeed = async (): Promise<void> => {
    try {
      await loadFirstPage();
      status = 'ready';
      banner = undefined;
    } catch {
      banner = { onretry: () => void reloadVisibleFeed(), variant: 'refresh-error' };
    }
  };

  const handleRefreshFailure = (): void => {
    if (articles.length === 0) {
      status = 'error';
      return;
    }

    banner = { onretry: () => void refresh(), variant: 'refresh-error' };
  };

  const refresh = async (): Promise<void> => {
    if (refreshing) {
      return;
    }

    refreshing = true;

    banner = undefined;

    try {
      await feed.refresh();
      await loadFirstPage();
      status = 'ready';
    } catch {
      handleRefreshFailure();
    } finally {
      refreshing = false;
    }
  };

  const handleLoadMoreFailure = (): void => {
    banner = { onretry: () => void loadMore(), variant: 'refresh-error' };
  };

  const appendNextPage = async (): Promise<void> => {
    const page = await feed.getArticles({
      ...(nextCursor === undefined ? {} : { cursor: nextCursor }),
      limit: PAGE_SIZE,
      showRead: currentShowRead(),
    });

    articles = [...articles, ...page.items];

    ({ nextCursor } = page);
    now = Date.now();
  };

  const loadMore = async (): Promise<void> => {
    if (loadingMore || nextCursor === undefined) {
      return;
    }

    loadingMore = true;

    try {
      await appendNextPage();
    } catch {
      handleLoadMoreFailure();
    } finally {
      loadingMore = false;
    }
  };

  const changeShowRead = (next: boolean): void => {
    flow.setShowRead('feed', next);
    void reloadVisibleFeed();
  };

  const handleEmptyAction = (action: CardListEmptyAction): void => {
    if (action === 'refresh') {
      void refresh();
      return;
    }

    if (action === 'show-read') {
      changeShowRead(true);
    }
  };

  $effect(() => {
    const session = activeSession;

    if (session === undefined) {
      loadedAccount = '';
      clearFeed();
      return;
    }

    const key = `${session.connectionId}:${session.identity.userId}`;

    if (key !== loadedAccount) {
      loadedAccount = key;
      void loadFeed();
    }
  });
</script>

{#if activeSession !== undefined}
  <CardList
    {accountInitial}
    activeTab="feed"
    allowFeedControls={false}
    {banner}
    {cards}
    context="feed"
    {emptyKind}
    hasMore={nextCursor !== undefined}
    {loadingMore}
    onaccount={() => {
      void openOverlay('account-menu');
    }}
    onemptyaction={handleEmptyAction}
    onloadmore={() => void loadMore()}
    onrefresh={() => void refresh()}
    onShowReadChange={changeShowRead}
    readOnly={true}
    {refreshing}
    {showRead}
    {status}
    virtualized={true}
  />
{/if}
