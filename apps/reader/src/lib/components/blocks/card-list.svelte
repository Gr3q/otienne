<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import BottomNav from './bottom-nav.svelte';
  import Card from './card.svelte';
  import VirtualCardList from './virtual-card-list.svelte';
  import {
    CONTEXT_TITLE_KEYS,
    EMPTY_KIND_BY_CONTEXT,
    EMPTY_STATES,
    SKELETON_CARDS,
  } from './card-list-state';
  import TopBar from './top-bar.svelte';
  import type {
    CardListBanner,
    CardListContext,
    CardListEmptyAction,
    CardListEmptyKind,
    CardListSnackbar,
    CardListStatus,
    ArticleCardData,
    NavDestination,
  } from './types';
  import Banner from '../ui/banner.svelte';
  import Button from '../ui/button.svelte';
  import Icon from '../ui/icon.svelte';
  import NewArticlesPill from '../ui/new-articles-pill.svelte';
  import Snackbar from '../ui/snackbar.svelte';
  import { i18n } from '../../i18n';
  import { cn } from '../../utils/cn';

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, 'children' | 'class' | 'title'> {
    context: CardListContext;
    activeTab: NavDestination;
    cards?: readonly ArticleCardData[];
    status?: CardListStatus;
    emptyKind?: CardListEmptyKind | undefined;
    title?: string;
    showRead?: boolean;
    onShowReadChange?: (showRead: boolean) => void;
    onback?: () => void;
    onrefresh?: () => void;
    refreshing?: boolean;
    oncontrols?: () => void;
    controlsLabel?: string;
    accountInitial?: string | undefined;
    onaccount?: () => void;
    onnavigate?: (destination: NavDestination) => void;
    banner?: CardListBanner | undefined;
    showNewArticles?: boolean;
    onshownewarticles?: () => void;
    snackbar?: CardListSnackbar | undefined;
    onemptyaction?: (action: CardListEmptyAction) => void;
    onretry?: () => void;
    onopen?: (card: ArticleCardData) => void;
    onsource?: (card: ArticleCardData) => void;
    ontoggleStar?: (card: ArticleCardData) => void;
    ontoggleReadLater?: (card: ArticleCardData) => void;
    onmarkRead?: (card: ArticleCardData) => void;
    onmarkUnread?: (card: ArticleCardData) => void;
    ondismiss?: (card: ArticleCardData) => void;
    onrestore?: (card: ArticleCardData) => void;
    readOnly?: boolean;
    allowFeedControls?: boolean;
    chrome?: boolean;
    virtualized?: boolean;
    hasMore?: boolean;
    loadingMore?: boolean;
    loadMoreError?: boolean;
    initialAnchorArticleId?: string | undefined;
    initialScrollTop?: number;
    scrollToTopToken?: number;
    onloadmore?: () => void;
    onretryloadmore?: () => void;
    onviewscroll?: (scrollTop: number, anchorArticleId: string | undefined) => void;
    class?: string;
  }

  const getDefaultEmptyKind = (
    listContext: CardListContext,
    showReadEnabled: boolean,
  ): CardListEmptyKind => {
    if (listContext !== 'feed') {
      return EMPTY_KIND_BY_CONTEXT[listContext];
    }

    return showReadEnabled ? 'feed-no-articles' : 'feed-caught-up';
  };

  let {
    context,
    activeTab,
    cards = [],
    status = 'ready',
    emptyKind,
    title,
    showRead = false,
    onShowReadChange,
    onback,
    onrefresh,
    refreshing = false,
    oncontrols,
    controlsLabel,
    accountInitial,
    onaccount,
    onnavigate,
    banner,
    showNewArticles = false,
    onshownewarticles,
    snackbar,
    onemptyaction,
    onretry,
    onopen,
    onsource,
    ontoggleStar,
    ontoggleReadLater,
    onmarkRead,
    onmarkUnread,
    ondismiss,
    onrestore,
    readOnly = false,
    allowFeedControls = true,
    chrome = true,
    virtualized = false,
    hasMore = false,
    loadingMore = false,
    loadMoreError = false,
    initialAnchorArticleId,
    initialScrollTop = 0,
    scrollToTopToken = 0,
    onloadmore,
    onretryloadmore,
    onviewscroll,
    class: className,
    ...rest
  }: Props = $props();

  const defaultEmptyKind = $derived<CardListEmptyKind>(getDefaultEmptyKind(context, showRead));
  const resolvedEmptyKind = $derived(emptyKind ?? defaultEmptyKind);
  const emptyState = $derived(EMPTY_STATES[resolvedEmptyKind]);
  const listTitle = $derived(title ?? $i18n.t(CONTEXT_TITLE_KEYS[context]));

  const defaultEmptyHeading = $derived(
    'headingKey' in emptyState ? $i18n.t(emptyState.headingKey) : undefined,
  );

  const emptyHeading = $derived(
    resolvedEmptyKind === 'source-empty' ? listTitle : defaultEmptyHeading,
  );

  const emptyCopy = $derived('copyKey' in emptyState ? $i18n.t(emptyState.copyKey) : undefined);

  const emptyMessage = $derived(
    [emptyHeading, emptyCopy].filter((part) => part !== undefined).join(' '),
  );

  const baseEmptyActions = $derived(
    resolvedEmptyKind === 'source-empty' && showRead
      ? emptyState.actions.filter((action) => action.action !== 'show-read')
      : emptyState.actions,
  );

  const emptyActions = $derived(
    baseEmptyActions.filter((action) => action.action !== 'feed-controls' || allowFeedControls),
  );

  const readLaterCards = $derived(cards.filter((card) => card.readLater));

  const inProgressCards = $derived(
    cards.filter((card) => !card.readLater && card.readingState === 'in-progress'),
  );

  const hasLaterSections = $derived(
    context === 'later' && (readLaterCards.length > 0 || inProgressCards.length > 0),
  );

  const useVirtualizer = $derived(
    virtualized && typeof ResizeObserver !== 'undefined' && !hasLaterSections,
  );
</script>

<div
  {...rest}
  class={cn(
    'relative flex min-h-0 flex-1 flex-col bg-background-screen font-ui text-text-primary',
    className,
  )}
>
  {#if chrome}
    <TopBar
      title={listTitle}
      {onback}
      {showRead}
      {onShowReadChange}
      {onrefresh}
      {refreshing}
      {oncontrols}
      {controlsLabel}
      {accountInitial}
      {onaccount}
    />
  {/if}

  <p class="sr-only" aria-atomic="true" aria-live="polite">
    {#if status === 'error'}
      {$i18n.t('cardList.error.heading')} {$i18n.t('cardList.error.copy')}
    {:else if loadMoreError}
      {$i18n.t('cardList.loadMore.error')}
    {:else if showNewArticles}
      {$i18n.t('newArticlesPill.label')}
    {:else if status === 'ready' && cards.length === 0 && emptyMessage.length > 0}
      {emptyMessage}
    {/if}
  </p>

  {#if banner}
    <div class="px-3.5 pb-2">
      {#if banner.variant === 'offline'}
        <Banner message={$i18n.t('cardList.banner.offline')} variant="offline" />
      {:else if banner.variant === 'refresh-error'}
        <Banner
          actionLabel={$i18n.t('common.tryAgain')}
          message={$i18n.t('cardList.banner.refreshError')}
          variant="error"
          {...banner.onretry !== undefined ? { onaction: banner.onretry } : {}}
        />
      {:else}
        <Banner
          message={banner.message}
          variant="info"
          {...banner.actionLabel !== undefined ? { actionLabel: banner.actionLabel } : {}}
          {...banner.onaction !== undefined ? { onaction: banner.onaction } : {}}
        />
      {/if}
    </div>
  {/if}

  {#if showNewArticles}
    <div class="flex justify-center px-3.5 pb-2">
      <NewArticlesPill onclick={() => onshownewarticles?.()} />
    </div>
  {/if}

  {#if status === 'loading'}
    <div class="flex flex-1 flex-col gap-2.5 overflow-hidden px-3.5 pt-1 pb-3" aria-busy="true">
      {#each SKELETON_CARDS as card (card)}
        <div
          class="skeleton-card flex flex-col gap-2 rounded-card border border-border-default bg-background-surface px-3.5 pt-3 pb-3.25 shadow-card"
          aria-hidden="true"
        >
          <div class="flex items-center gap-1.5">
            <span class="skeleton-pulse size-4 rounded-[5px] bg-border-default"></span>
            <span class="skeleton-pulse h-2.5 w-20 rounded-pill bg-border-default"></span>
            <span
              class="skeleton-pulse ml-auto size-7 rounded-small border border-border-default bg-background-soft"
            ></span>
          </div>
          <span class="skeleton-pulse h-3.25 w-[88%] rounded-pill bg-border-default"></span>
          <span class="skeleton-pulse h-3.25 w-[62%] rounded-pill bg-border-default"></span>
          <span class="skeleton-pulse h-2.5 w-[96%] rounded-pill bg-border-default"></span>
          <span class="skeleton-pulse h-2.5 w-[70%] rounded-pill bg-border-default"></span>
        </div>
      {/each}
    </div>
  {:else if status === 'restoring'}
    <div class="flex flex-1" aria-busy="true"></div>
  {:else if status === 'error'}
    <div class="flex flex-1 flex-col items-center justify-center gap-3 px-7 py-5 text-center">
      <span
        class="inline-grid size-18.5 place-items-center rounded-full bg-background-soft text-text-primary"
        aria-hidden="true"
      >
        <Icon name="offline" class="text-8" />
      </span>
      <h2 class="font-reading text-title-screen text-text-primary">
        {$i18n.t('cardList.error.heading')}
      </h2>
      <p class="max-w-67.5 font-ui text-body-ui text-text-muted">
        {$i18n.t('cardList.error.copy')}
      </p>
      <div class="mt-2 flex w-55 flex-col gap-2">
        <Button fullWidth onclick={() => onretry?.()}>{$i18n.t('common.tryAgain')}</Button>
      </div>
    </div>
  {:else if cards.length === 0}
    <div class="flex flex-1 flex-col items-center justify-center gap-3 px-7 py-5 text-center">
      <span
        class="inline-grid size-18.5 place-items-center rounded-full bg-background-soft text-text-primary"
        aria-hidden="true"
      >
        <Icon name={emptyState.icon} class="text-8" />
      </span>
      {#if emptyHeading !== undefined}
        <h2 class="font-reading text-title-screen text-text-primary">{emptyHeading}</h2>
      {/if}
      {#if emptyCopy !== undefined}
        <p class="max-w-67.5 font-ui text-body-ui text-text-muted">
          {emptyCopy}
        </p>
      {/if}
      <div class="mt-2 flex w-55 flex-col gap-2">
        {#each emptyActions as action (action.action)}
          <Button fullWidth variant={action.variant} onclick={() => onemptyaction?.(action.action)}>
            {$i18n.t(action.labelKey)}
          </Button>
        {/each}
      </div>
    </div>
  {:else if hasLaterSections}
    <div class="flex flex-1 flex-col gap-2.5 overflow-y-auto px-3.5 pt-1 pb-3">
      {#if readLaterCards.length > 0}
        <h2
          class="mx-0.5 mt-2 text-[10.5px] font-extrabold tracking-[0.1em] text-text-muted uppercase"
        >
          {$i18n.t('cardList.sections.readLater')}
        </h2>
      {/if}
      {#each readLaterCards as card (card.id)}
        <Card
          {card}
          onopen={() => onopen?.(card)}
          onsource={() => onsource?.(card)}
          ontoggleStar={() => ontoggleStar?.(card)}
          ontoggleReadLater={() => ontoggleReadLater?.(card)}
          onmarkRead={() => onmarkRead?.(card)}
          onmarkUnread={() => onmarkUnread?.(card)}
          ondismiss={() => ondismiss?.(card)}
          onrestore={() => onrestore?.(card)}
        />
      {/each}
      {#if inProgressCards.length > 0}
        <h2
          class="mx-0.5 mt-2 text-[10.5px] font-extrabold tracking-[0.1em] text-text-muted uppercase"
        >
          {$i18n.t('card.inProgress')}
        </h2>
      {/if}
      {#each inProgressCards as card (card.id)}
        <Card
          {card}
          onopen={() => onopen?.(card)}
          onsource={() => onsource?.(card)}
          ontoggleStar={() => ontoggleStar?.(card)}
          ontoggleReadLater={() => ontoggleReadLater?.(card)}
          onmarkRead={() => onmarkRead?.(card)}
          onmarkUnread={() => onmarkUnread?.(card)}
          ondismiss={() => ondismiss?.(card)}
          onrestore={() => onrestore?.(card)}
        />
      {/each}
    </div>
  {:else if useVirtualizer}
    <VirtualCardList
      {cards}
      {readOnly}
      {hasMore}
      {loadingMore}
      {loadMoreError}
      {initialAnchorArticleId}
      {initialScrollTop}
      {scrollToTopToken}
      {onloadmore}
      {onretryloadmore}
      {onviewscroll}
      {onopen}
      {onsource}
      {ontoggleStar}
      {ontoggleReadLater}
      {onmarkRead}
      {onmarkUnread}
      {ondismiss}
      {onrestore}
    />
  {:else}
    <div class="flex flex-1 flex-col gap-2.5 overflow-y-auto px-3.5 pt-1 pb-3">
      {#each cards as card (card.id)}
        <Card
          card={context === 'dismissed' ? { ...card, dismissed: true } : card}
          {readOnly}
          onopen={() => onopen?.(card)}
          onsource={() => onsource?.(card)}
          ontoggleStar={() => ontoggleStar?.(card)}
          ontoggleReadLater={() => ontoggleReadLater?.(card)}
          onmarkRead={() => onmarkRead?.(card)}
          onmarkUnread={() => onmarkUnread?.(card)}
          ondismiss={() => ondismiss?.(card)}
          onrestore={() => onrestore?.(card)}
        />
      {/each}
      {#if loadMoreError}
        <div class="flex flex-col items-center gap-2 px-3 py-4 text-center">
          <p class="font-ui text-body-ui text-text-muted">{$i18n.t('cardList.loadMore.error')}</p>
          <Button variant="secondary" onclick={() => onretryloadmore?.()}>
            {$i18n.t('common.tryAgain')}
          </Button>
        </div>
      {/if}
    </div>
  {/if}

  {#if chrome}
    <BottomNav active={activeTab} {onnavigate} />
  {/if}

  {#if snackbar && snackbar.message.length > 0}
    <Snackbar
      class={cn(
        'absolute right-3.5 left-3.5 w-auto max-w-none translate-x-0',
        chrome ? 'bottom-18' : 'bottom-3.5',
      )}
      message={snackbar.message}
      {...snackbar.actionLabel !== undefined ? { actionLabel: snackbar.actionLabel } : {}}
      {...snackbar.icon !== undefined ? { icon: snackbar.icon } : {}}
      {...snackbar.onaction !== undefined ? { onaction: snackbar.onaction } : {}}
      {...snackbar.ondismiss !== undefined ? { ondismiss: snackbar.ondismiss } : {}}
    />
  {/if}
</div>
