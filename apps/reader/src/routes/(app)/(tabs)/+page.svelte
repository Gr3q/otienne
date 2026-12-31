<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import { identityInitial } from '../../../lib/auth/display';
  import CardList from '../../../lib/components/blocks/card-list.svelte';
  import type { ArticleCardData } from '../../../lib/components/blocks/types';
  import { toArticleCardData } from '../../../lib/feed/feed-cards';
  import { FeedFlow } from '../../../lib/feed/feed-flow.svelte';
  import { i18n } from '../../../lib/i18n';
  import { openOverlay } from '../../../lib/platform/app-navigation';
  import { createTauriLocalState } from '../../../lib/platform/tauri-local-state';
  import { createTauriFeedPlatform } from '../../../lib/platform/tauri-feed';

  const flow = useAuthFlow();

  const feed = new FeedFlow(createTauriFeedPlatform(), createTauriLocalState(), {
    get: () => flow.showReadByTab.feed,
    set: (next) => {
      flow.setShowRead('feed', next);
    },
  });

  let loadedAccount = '';

  const activeSession = $derived(flow.snapshot.activeSession);

  const accountKey = $derived(
    activeSession === undefined
      ? ''
      : `${activeSession.connectionId}:${activeSession.identity.userId}`,
  );

  const showRead = $derived(flow.showReadByTab.feed);

  const cards: ArticleCardData[] = $derived(
    feed.articles.map((article) => toArticleCardData(article, feed.sources, feed.now)),
  );

  const accountInitial = $derived(
    activeSession === undefined
      ? undefined
      : identityInitial(activeSession.identity, $i18n.t('topBar.accountInitialFallback')),
  );

  $effect(() => {
    const key = accountKey;

    if (key === '') {
      loadedAccount = '';
      feed.clear();
      return;
    }

    if (key !== loadedAccount) {
      loadedAccount = key;
      feed.clear();
      void feed.open();
    }
  });

  onDestroy(() => {
    feed.dispose();
  });
</script>

{#if activeSession !== undefined}
  {#key accountKey}
    <CardList
      {accountInitial}
      activeTab="feed"
      allowFeedControls={false}
      banner={feed.banner}
      {cards}
      context="feed"
      emptyKind={feed.emptyKind}
      hasMore={feed.nextCursor !== undefined && !feed.loadMoreError}
      initialAnchorArticleId={feed.initialAnchorArticleId}
      initialScrollTop={feed.initialScrollTop}
      loadMoreError={feed.loadMoreError}
      loadingMore={feed.loadingMore}
      onaccount={() => {
        void openOverlay('account-menu');
      }}
      onemptyaction={(action) => {
        feed.handleEmptyAction(action);
      }}
      onloadmore={() => void feed.loadMore()}
      onrefresh={() => void feed.refresh()}
      onretry={() => {
        feed.retryFeed();
      }}
      onretryloadmore={() => {
        feed.retryLoadMore();
      }}
      onShowReadChange={(next) => {
        feed.changeShowRead(next);
      }}
      onshownewarticles={() => {
        feed.showPendingRefresh();
      }}
      onviewscroll={(nextTop, anchorArticleId) => {
        feed.handleScroll(nextTop, anchorArticleId);
      }}
      readOnly={true}
      refreshing={feed.refreshing}
      scrollToTopToken={feed.scrollToTopToken}
      showNewArticles={feed.showNewArticles}
      {showRead}
      snackbar={feed.snackbar}
      status={feed.status}
      virtualized={true}
    />
  {/key}
{/if}
