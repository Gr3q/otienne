<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useAuthFlow } from '../../../lib/auth/auth-flow-context';
  import CardListContent from '../../../lib/components/blocks/card-list-content.svelte';
  import type { ArticleCardData } from '../../../lib/components/blocks/types';
  import { toArticleCardData } from '../../../lib/feed/feed-cards';
  import { FeedFlow } from '../../../lib/feed/feed-flow.svelte';
  import { useTabToolbar } from '../../../lib/navigation/tab-toolbar.svelte';
  import { createTauriLocalState } from '../../../lib/platform/tauri-local-state';
  import { createTauriFeedPlatform } from '../../../lib/platform/tauri-feed';

  const flow = useAuthFlow();
  const toolbar = useTabToolbar();

  const feed = new FeedFlow(createTauriFeedPlatform(), createTauriLocalState(), {
    onSessionExpired: () => {
      flow.handleSessionExpired();
    },
    showRead: {
      get: () => flow.showReadByTab.feed,
      set: (next) => {
        flow.setShowRead('feed', next);
      },
    },
  });

  let loadedAccount = '';
  let seenReauthToken = flow.reauthCompletedToken;
  let sawExpiredSession = flow.expiredSession !== undefined;

  const activeSession = $derived(flow.snapshot.activeSession);

  const accountKey = $derived(
    activeSession === undefined
      ? ''
      : `${activeSession.connectionId}:${activeSession.identity.userId}`,
  );

  const showRead = $derived(flow.showReadByTab.feed);

  const cards: ArticleCardData[] = $derived(
    feed.articles.map((article) => toArticleCardData(article, feed.sources)),
  );

  $effect(() => {
    const busy = feed.status === 'loading' || feed.status === 'restoring';

    toolbar.setControls({
      onShowReadChange: (next) => {
        feed.changeShowRead(next);
      },
      onrefresh: () => {
        void feed.refresh();
      },
      refreshDisabled: busy,
      refreshing: feed.refreshing,
      showReadDisabled: busy || feed.status === 'error',
    });

    return () => {
      toolbar.setControls(undefined);
    };
  });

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

  $effect(() => {
    const token = flow.reauthCompletedToken;
    const expired = flow.expiredSession !== undefined;

    if (token !== seenReauthToken) {
      seenReauthToken = token;

      if (accountKey === loadedAccount) {
        feed.resumeAfterReauth();
      }
    } else if (!expired && sawExpiredSession) {
      feed.discardPendingReauthResume();
    }

    sawExpiredSession = expired;
  });

  onDestroy(() => {
    feed.dispose();
  });
</script>

{#if activeSession !== undefined}
  {#key accountKey}
    <CardListContent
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
      newArticleIds={feed.newArticleIds}
      onemptyaction={(action) => {
        feed.handleEmptyAction(action);
      }}
      onloadmore={() => void feed.loadMore()}
      onrefresh={() => {
        void feed.refresh();
      }}
      onretry={() => {
        feed.retryFeed();
      }}
      onretryloadmore={() => {
        feed.retryLoadMore();
      }}
      onshownewarticles={() => {
        feed.showPendingRefresh();
      }}
      onviewscroll={(nextTop, anchorArticleId) => {
        feed.handleScroll(nextTop, anchorArticleId);
      }}
      refreshing={feed.refreshing}
      restoreToken={feed.restoreToken}
      scrollToTopToken={feed.scrollToTopToken}
      showNewArticles={feed.showNewArticles}
      {showRead}
      snackbar={feed.snackbar}
      status={feed.status}
      virtualized={true}
    />
  {/key}
{/if}
